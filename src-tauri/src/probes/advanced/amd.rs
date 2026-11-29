//! Decodificação dos registradores AMD Zen (famílias 17h, 19h e 1Ah) lidos
//! pelos módulos `AMDFamily17`/`RyzenSMU`. Só funções puras.

/// THM_TCON_CUR_TMP no espaço SMN: temperatura de controle (Tctl).
pub const SMN_THM_TCON_CUR_TMP: u32 = 0x0005_9800;
/// P-state 0 (FID/DID), usado para estimar o BCLK pelo TSC.
pub const MSR_PSTATE_0: u32 = 0xC001_0064;
/// Status do P-state de hardware, com o VID atual.
pub const MSR_HW_PSTATE_STATUS: u32 = 0xC001_0293;

/// Tctl em °C. Bits 31:21 em passos de 0,125 °C; com o bit 19
/// (`CUR_TEMP_RANGE_SEL`) ligado, ou com os bits 17:16 (`TJ_SEL`) em 11b,
/// a escala começa em -49 °C.
pub fn tctl(raw: u32) -> f32 {
    let mut value = ((raw >> 21) & 0x7FF) as f32 / 8.0;
    if raw & (1 << 19) != 0 || raw & 0x30000 == 0x30000 {
        value -= 49.0;
    }
    value
}

/// Deslocamento de fábrica entre Tctl e Tdie em alguns Ryzen 1000/2000 e
/// Threadripper (documentado pela AMD na época do lançamento).
pub fn tctl_offset(brand: &str) -> f32 {
    const OFFSETS: &[(&str, f32)] = &[
        ("Ryzen 5 1600X", 20.0),
        ("Ryzen 7 1700X", 20.0),
        ("Ryzen 7 1800X", 20.0),
        ("Ryzen 7 2700X", 10.0),
        ("Threadripper 19", 27.0),
        ("Threadripper 29", 27.0),
    ];
    OFFSETS
        .iter()
        .find(|(name, _)| brand.contains(name))
        .map(|(_, offset)| *offset)
        .unwrap_or(0.0)
}

/// Frequência nominal do P-state em MHz, supondo referência de 100 MHz.
/// Famílias 17h/19h: `FID * 200 / DID`; família 1Ah: `FID * 5`.
pub fn pstate_mhz(family: u32, raw: u64) -> Option<f32> {
    if raw & (1 << 63) == 0 {
        return None;
    }
    match family {
        0x17 | 0x19 => {
            let fid = (raw & 0xFF) as f32;
            let did = ((raw >> 8) & 0x3F) as f32;
            (did > 0.0 && fid > 0.0).then(|| fid * 200.0 / did)
        }
        0x1A => {
            let fid = (raw & 0xFFF) as f32;
            (fid > 0.0).then_some(fid * 5.0)
        }
        _ => None,
    }
}

/// VID atual do núcleo, em volts, para Zen 1 a 3 (SVI2:
/// `1,55 - VID * 0,00625`). É a tensão pedida pelo núcleo, não a medida no
/// VRM. Zen 4 e Zen 5 usam SVI3, cuja telemetria só sai da tabela de energia
/// da SMU (`RyzenSMU`), que esta versão não lê: devolve `None`.
pub fn core_vid(family: u32, model: u32, raw: u64) -> Option<f32> {
    if uses_svi3(family, model) {
        return None;
    }
    let vid = ((raw >> 14) & 0xFF) as f32;
    if vid == 0.0 {
        return None;
    }
    let volts = 1.55 - vid * 0.00625;
    (volts > 0.0).then_some(volts)
}

/// Zen 4 (família 19h: Raphael 10h-1Fh, Phoenix e seguintes 60h-AFh) e
/// Zen 5 (família 1Ah) usam SVI3 e DDR5.
pub fn uses_svi3(family: u32, model: u32) -> bool {
    match family {
        0x1A => true,
        0x19 => matches!(model, 0x10..=0x1F | 0x60..=0xAF),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tctl_em_passos_de_0_125() {
        // 0x1E0 * 0,125 = 60 °C
        assert_eq!(tctl(0x1E0 << 21), 60.0);
    }

    #[test]
    fn tctl_com_range_sel_subtrai_49() {
        assert_eq!(tctl((0x1E0 << 21) | (1 << 19)), 11.0);
    }

    #[test]
    fn tctl_com_tj_sel_tambem_subtrai_49() {
        assert_eq!(tctl((0x1E0 << 21) | 0x30000), 11.0);
        assert_eq!(tctl((0x1E0 << 21) | 0x10000), 60.0);
    }

    #[test]
    fn offset_so_nos_modelos_conhecidos() {
        assert_eq!(tctl_offset("AMD Ryzen 7 1800X Eight-Core Processor"), 20.0);
        assert_eq!(
            tctl_offset("AMD Ryzen 7 8700G w/ Radeon 780M Graphics"),
            0.0
        );
    }

    #[test]
    fn pstate_zen_usa_fid_e_did() {
        // FID 0x90 (144), DID 0x08 -> 144 * 200 / 8 = 3600 MHz
        let raw = (1u64 << 63) | (0x08 << 8) | 0x90;
        assert_eq!(pstate_mhz(0x19, raw), Some(3600.0));
    }

    #[test]
    fn pstate_zen5_usa_fid_vezes_5() {
        let raw = (1u64 << 63) | 860; // 4300 MHz
        assert_eq!(pstate_mhz(0x1A, raw), Some(4300.0));
    }

    #[test]
    fn pstate_desabilitado_ou_familia_desconhecida() {
        assert_eq!(pstate_mhz(0x19, 0x0890), None);
        assert_eq!(pstate_mhz(0x15, (1u64 << 63) | 0x0890), None);
    }

    #[test]
    fn vid_svi2_em_zen3() {
        // VID 0x48 (72): 1,55 - 72 * 0,00625 = 1,10 V
        let raw = 0x48u64 << 14;
        let v = core_vid(0x19, 0x21, raw).unwrap();
        assert!((v - 1.10).abs() < 0.0001, "{v}");
    }

    #[test]
    fn zen4_nao_inventa_tensao_pelo_msr() {
        // SVI3: a fórmula SVI2 daria um valor errado, então não há leitura.
        assert_eq!(core_vid(0x19, 0x75, 0xAAu64 << 14), None);
        assert_eq!(core_vid(0x1A, 0x44, 0xAAu64 << 14), None);
    }

    #[test]
    fn vid_zero_nao_e_leitura() {
        assert_eq!(core_vid(0x19, 0x21, 0), None);
    }
}
