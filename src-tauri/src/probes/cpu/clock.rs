//! Clock efetivo e multiplicador derivado, sem driver.
//!
//! No Windows o contador PDH `Processor Information\% Processor Performance`
//! dá quanto o núcleo rodou acima ou abaixo do clock nominal (pode passar de
//! 100 com turbo). Multiplicado por `Processor Frequency` (o nominal em MHz),
//! dá o clock efetivo, o mesmo número que o Gerenciador de Tarefas mostra.

// As funções puras só têm uso no código Windows (no Linux o clock vem do cpufreq).
#![cfg_attr(not(windows), allow(dead_code))]

/// BCLK assumido quando o WMI não informa `ExtClock`. Plataformas x86 desde
/// Sandy Bridge e Zen usam 100 MHz.
pub const DEFAULT_BUS_MHZ: u32 = 100;

/// Instância PDH `"grupo,índice"` → chave de ordenação. Totais (`_Total`,
/// `0,_Total`) ficam de fora.
pub fn parse_instance(name: &str) -> Option<(u16, u16)> {
    let (group, index) = name.split_once(',')?;
    Some((group.trim().parse().ok()?, index.trim().parse().ok()?))
}

pub fn effective_mhz(nominal_mhz: f64, performance_pct: f64) -> Option<u32> {
    let mhz = nominal_mhz * performance_pct / 100.0;
    (mhz.is_finite() && mhz >= 1.0).then(|| mhz.round() as u32)
}

/// Junta as duas leituras PDH por instância e devolve o clock efetivo na
/// ordem dos processadores lógicos.
pub fn per_core_mhz(nominal: &[(String, f64)], performance: &[(String, f64)]) -> Vec<u32> {
    let mut cores: Vec<((u16, u16), u32)> = performance
        .iter()
        .filter_map(|(name, pct)| {
            let key = parse_instance(name)?;
            let (_, base) = nominal.iter().find(|(n, _)| n == name)?;
            Some((key, effective_mhz(*base, *pct)?))
        })
        .collect();
    cores.sort_by_key(|(key, _)| *key);
    cores.into_iter().map(|(_, mhz)| mhz).collect()
}

/// Multiplicador derivado: clock efetivo / BCLK, com uma casa decimal.
pub fn derive_multiplier(mhz: Option<u32>, bus_mhz: Option<u32>) -> Option<f32> {
    let mhz = mhz.filter(|m| *m > 0)?;
    let bus = bus_mhz.filter(|b| *b > 0).unwrap_or(DEFAULT_BUS_MHZ);
    Some((mhz as f32 / bus as f32 * 10.0).round() / 10.0)
}

/// Média dos núcleos com leitura; `None` sem nenhuma.
pub fn average_mhz(per_core: &[u32]) -> Option<u32> {
    let valid: Vec<u64> = per_core
        .iter()
        .filter(|m| **m > 0)
        .map(|m| *m as u64)
        .collect();
    if valid.is_empty() {
        return None;
    }
    Some((valid.iter().sum::<u64>() / valid.len() as u64) as u32)
}

/// Consulta PDH aberta com os dois contadores por processador lógico. Não é
/// `Send` (handles crus): vive na thread do stream ao vivo, como o sampler.
#[cfg(windows)]
pub struct ProcessorPerformance {
    query: windows::Win32::System::Performance::PDH_HQUERY,
    nominal: windows::Win32::System::Performance::PDH_HCOUNTER,
    performance: windows::Win32::System::Performance::PDH_HCOUNTER,
}

#[cfg(windows)]
impl ProcessorPerformance {
    /// Abre a consulta e faz a primeira coleta: contadores de taxa só têm
    /// valor a partir da segunda.
    pub fn open() -> Option<Self> {
        use windows::core::{w, PCWSTR};
        use windows::Win32::System::Performance::{
            PdhAddEnglishCounterW, PdhCollectQueryData, PdhOpenQueryW, PDH_HCOUNTER, PDH_HQUERY,
        };

        let mut query = PDH_HQUERY::default();
        if unsafe { PdhOpenQueryW(PCWSTR::null(), 0, &mut query) } != 0 {
            return None;
        }
        // Monta já com o Drop, para fechar a consulta em qualquer saída.
        let mut this = Self {
            query,
            nominal: PDH_HCOUNTER::default(),
            performance: PDH_HCOUNTER::default(),
        };
        let added = unsafe {
            PdhAddEnglishCounterW(
                query,
                w!(r"\Processor Information(*)\Processor Frequency"),
                0,
                &mut this.nominal,
            ) == 0
                && PdhAddEnglishCounterW(
                    query,
                    w!(r"\Processor Information(*)\% Processor Performance"),
                    0,
                    &mut this.performance,
                ) == 0
                && PdhCollectQueryData(query) == 0
        };
        added.then_some(this)
    }

    /// Clock efetivo por processador lógico desde a coleta anterior.
    pub fn sample(&mut self) -> Option<Vec<u32>> {
        use windows::Win32::System::Performance::PdhCollectQueryData;

        if unsafe { PdhCollectQueryData(self.query) } != 0 {
            return None;
        }
        let nominal = read_counter_array(self.nominal)?;
        let performance = read_counter_array(self.performance)?;
        let per_core = per_core_mhz(&nominal, &performance);
        (!per_core.is_empty()).then_some(per_core)
    }
}

#[cfg(windows)]
impl Drop for ProcessorPerformance {
    fn drop(&mut self) {
        unsafe {
            windows::Win32::System::Performance::PdhCloseQuery(self.query);
        }
    }
}

#[cfg(windows)]
fn read_counter_array(
    counter: windows::Win32::System::Performance::PDH_HCOUNTER,
) -> Option<Vec<(String, f64)>> {
    use windows::Win32::System::Performance::{
        PdhGetFormattedCounterArrayW, PDH_CSTATUS_NEW_DATA, PDH_CSTATUS_VALID_DATA, PDH_FMT,
        PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_MORE_DATA,
    };

    // `PDH_FMT_NOCAP100` (pdh.h) não está no crate `windows`. Sem ele o valor
    // trava em 100% e o turbo some.
    const PDH_FMT_NOCAP100: PDH_FMT = PDH_FMT(0x0000_8000);
    let format = PDH_FMT(PDH_FMT_DOUBLE.0 | PDH_FMT_NOCAP100.0);
    let mut size = 0u32;
    let mut count = 0u32;
    let status =
        unsafe { PdhGetFormattedCounterArrayW(counter, format, &mut size, &mut count, None) };
    if status != PDH_MORE_DATA || size == 0 {
        return None;
    }
    // O buffer guarda os itens e, depois deles, as strings dos nomes.
    let item_size = std::mem::size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>();
    let mut buffer: Vec<PDH_FMT_COUNTERVALUE_ITEM_W> =
        vec![PDH_FMT_COUNTERVALUE_ITEM_W::default(); (size as usize).div_ceil(item_size)];
    let status = unsafe {
        PdhGetFormattedCounterArrayW(
            counter,
            format,
            &mut size,
            &mut count,
            Some(buffer.as_mut_ptr()),
        )
    };
    if status != 0 {
        return None;
    }
    let items = buffer
        .iter()
        .take(count as usize)
        .filter(|item| {
            matches!(
                item.FmtValue.CStatus,
                PDH_CSTATUS_VALID_DATA | PDH_CSTATUS_NEW_DATA
            )
        })
        .filter_map(|item| {
            let name = unsafe { item.szName.to_string() }.ok()?;
            let value = unsafe { item.FmtValue.Anonymous.doubleValue };
            Some((name, value))
        })
        .collect();
    Some(items)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instancias_por_grupo_e_indice() {
        assert_eq!(parse_instance("0,0"), Some((0, 0)));
        assert_eq!(parse_instance("1,12"), Some((1, 12)));
        assert_eq!(parse_instance("_Total"), None);
        assert_eq!(parse_instance("0,_Total"), None);
        assert_eq!(parse_instance("abc"), None);
    }

    #[test]
    fn clock_efetivo_com_turbo() {
        assert_eq!(effective_mhz(4200.0, 120.5), Some(5061));
        assert_eq!(effective_mhz(4200.0, 25.0), Some(1050));
        assert_eq!(effective_mhz(0.0, 100.0), None);
        assert_eq!(effective_mhz(4200.0, f64::NAN), None);
    }

    #[test]
    fn ordena_pelo_indice_e_ignora_totais() {
        let nominal = vec![
            ("0,1".to_string(), 4200.0),
            ("0,_Total".to_string(), 4200.0),
            ("0,0".to_string(), 4200.0),
            ("0,10".to_string(), 4200.0),
            ("_Total".to_string(), 4200.0),
        ];
        let performance = vec![
            ("0,10".to_string(), 50.0),
            ("0,0".to_string(), 100.0),
            ("0,1".to_string(), 110.0),
            ("_Total".to_string(), 90.0),
        ];
        assert_eq!(per_core_mhz(&nominal, &performance), vec![4200, 4620, 2100]);
    }

    #[test]
    fn instancia_sem_par_fica_fora() {
        let nominal = vec![("0,0".to_string(), 3000.0)];
        let performance = vec![("0,1".to_string(), 100.0)];
        assert!(per_core_mhz(&nominal, &performance).is_empty());
    }

    #[test]
    fn media_ignora_nucleo_sem_leitura() {
        assert_eq!(average_mhz(&[4000, 0, 5000]), Some(4500));
        assert_eq!(average_mhz(&[0, 0]), None);
        assert_eq!(average_mhz(&[]), None);
    }

    #[cfg(windows)]
    #[test]
    fn pdh_real_da_um_clock_por_processador_logico() {
        let Some(mut pdh) = ProcessorPerformance::open() else {
            return; // contadores de desempenho desativados na máquina
        };
        std::thread::sleep(std::time::Duration::from_millis(300));
        let per_core = pdh.sample().expect("segunda coleta");
        let threads = std::thread::available_parallelism().unwrap().get();
        assert_eq!(per_core.len(), threads);
        assert!(per_core.iter().all(|mhz| *mhz > 0));
    }

    #[test]
    fn multiplicador_usa_bclk_ou_100() {
        assert_eq!(derive_multiplier(Some(4625), Some(100)), Some(46.3));
        assert_eq!(derive_multiplier(Some(4600), None), Some(46.0));
        assert_eq!(derive_multiplier(Some(4600), Some(0)), Some(46.0));
        assert_eq!(derive_multiplier(Some(3000), Some(133)), Some(22.6));
        assert_eq!(derive_multiplier(None, Some(100)), None);
        assert_eq!(derive_multiplier(Some(0), Some(100)), None);
    }
}
