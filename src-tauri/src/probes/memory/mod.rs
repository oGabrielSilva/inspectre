mod linux;
#[cfg_attr(not(windows), allow(dead_code))]
mod smbios;
mod spd;
mod types;

#[allow(unused_imports)]
pub use types::{ChannelConfig, ChannelInfo, MemoryInfo, MemoryLiveTick, MemoryModule, SpdStatus};

#[cfg(windows)]
use std::collections::HashSet;

#[cfg(windows)]
use serde::Deserialize;
use sysinfo::System;
#[cfg(windows)]
use wmi::WMIConnection;

use crate::error::InspectreError;

#[cfg(target_os = "linux")]
pub fn read_snapshot() -> Result<MemoryInfo, InspectreError> {
    let mut sys = System::new();
    sys.refresh_memory();
    Ok(linux::read_memory(
        std::path::Path::new(crate::probes::sysfs::SYSTEM_ROOT),
        sys.total_memory(),
    ))
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn read_snapshot() -> Result<MemoryInfo, InspectreError> {
    let mut sys = System::new();
    sys.refresh_memory();
    Ok(MemoryInfo {
        total_bytes: sys.total_memory(),
        max_supported_bytes: None,
        slots_total: None,
        slots_populated: 0,
        ecc_supported: false,
        dram_frequency_mhz: None,
        channels: ChannelInfo {
            configuration: ChannelConfig::Unknown,
            detected: 0,
        },
        modules: Vec::new(),
        spd_status: None,
    })
}

#[cfg(windows)]
pub fn read_snapshot() -> Result<MemoryInfo, InspectreError> {
    let mut modules = read_modules().unwrap_or_else(|err| {
        tracing::warn!(?err, "Win32_PhysicalMemory indisponível");
        Vec::new()
    });
    match read_raw_smbios() {
        Some(raw) => enrich_from_smbios(&mut modules, &smbios::parse_memory_devices(&raw)),
        None => tracing::debug!("tabela SMBIOS crua (RSMB) indisponível"),
    }

    let array = read_memory_array().unwrap_or_else(|err| {
        tracing::warn!(?err, "Win32_PhysicalMemoryArray indisponível");
        None
    });

    let mut sys = System::new();
    sys.refresh_memory();
    let total_bytes = sys.total_memory();

    let slots_populated = modules.len() as u16;
    let slots_total = array
        .as_ref()
        .and_then(|a| a.memory_devices)
        .unwrap_or(slots_populated);

    let max_supported_bytes = array
        .as_ref()
        .and_then(|a| {
            a.max_capacity_ex
                .or_else(|| a.max_capacity.map(|kb| kb as u64))
        })
        .map(|kb| kb * 1024);

    let ecc_supported = array
        .as_ref()
        .and_then(|a| a.memory_error_correction)
        .map(ecc_from_error_correction)
        .unwrap_or(false);

    let channels = detect_channels(&modules);

    let dram_frequency_mhz = dram_frequency_mhz(&modules);

    Ok(MemoryInfo {
        total_bytes,
        max_supported_bytes,
        slots_total: Some(slots_total),
        slots_populated,
        ecc_supported,
        dram_frequency_mhz,
        channels,
        modules,
        spd_status: None,
    })
}

/// Amostrador do uso de memória. Mantém um único `System` e só atualiza a
/// parte de memória a cada tick, sem enumerar processos.
pub struct MemorySampler {
    sys: System,
}

impl Default for MemorySampler {
    fn default() -> Self {
        Self::new()
    }
}

impl MemorySampler {
    pub fn new() -> Self {
        Self { sys: System::new() }
    }

    pub fn tick(&mut self) -> MemoryLiveTick {
        self.sys.refresh_memory();
        MemoryLiveTick {
            used_bytes: self.sys.used_memory(),
            available_bytes: self.sys.available_memory(),
            total_bytes: self.sys.total_memory(),
            swap_used_bytes: self.sys.used_swap(),
            swap_total_bytes: self.sys.total_swap(),
        }
    }
}

#[cfg(windows)]
#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct PhysicalMemoryRow {
    capacity: Option<u64>,
    memory_type: Option<u16>,
    smbiosmemory_type: Option<u32>,
    form_factor: Option<u16>,
    speed: Option<u32>,
    configured_clock_speed: Option<u32>,
    manufacturer: Option<String>,
    part_number: Option<String>,
    serial_number: Option<String>,
    bank_label: Option<String>,
    device_locator: Option<String>,
    data_width: Option<u16>,
    total_width: Option<u16>,
    configured_voltage: Option<u32>,
}

#[cfg(windows)]
fn read_modules() -> Result<Vec<MemoryModule>, InspectreError> {
    let con = WMIConnection::new()?;
    let rows: Vec<PhysicalMemoryRow> = con.raw_query(
        "SELECT Capacity, MemoryType, SMBIOSMemoryType, FormFactor, Speed, ConfiguredClockSpeed, \
         Manufacturer, PartNumber, SerialNumber, BankLabel, DeviceLocator, DataWidth, TotalWidth, \
         ConfiguredVoltage FROM Win32_PhysicalMemory",
    )?;

    Ok(rows.into_iter().map(row_to_module).collect())
}

#[cfg(windows)]
fn row_to_module(row: PhysicalMemoryRow) -> MemoryModule {
    let memory_type = row
        .smbiosmemory_type
        .and_then(map_smbios_memory_type)
        .or_else(|| row.memory_type.and_then(map_cim_memory_type))
        .map(String::from);

    let form_factor = row.form_factor.and_then(map_form_factor).map(String::from);

    let voltage_v = row
        .configured_voltage
        .filter(|v| *v > 0)
        .map(|mv| mv as f32 / 1000.0);

    let slot = row
        .device_locator
        .clone()
        .unwrap_or_else(|| "Desconhecido".to_string());

    MemoryModule {
        slot,
        bank: row.bank_label,
        size_bytes: row.capacity.unwrap_or(0),
        memory_type,
        form_factor,
        speed_mhz: row.speed,
        configured_speed_mhz: row.configured_clock_speed,
        manufacturer: row
            .manufacturer
            .map(|m| m.trim().to_string())
            .filter(|s| !s.is_empty()),
        part_number: row
            .part_number
            .map(|m| m.trim().to_string())
            .filter(|s| !s.is_empty()),
        serial: row
            .serial_number
            .map(|m| m.trim().to_string())
            .filter(|s| !s.is_empty()),
        data_width: row.data_width,
        total_width: row.total_width,
        voltage_v,
        rank: None,
        min_voltage_v: None,
        max_voltage_v: None,
    }
}

#[cfg(windows)]
#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct MemoryArrayRow {
    memory_devices: Option<u16>,
    max_capacity: Option<u32>,
    max_capacity_ex: Option<u64>,
    memory_error_correction: Option<u16>,
}

#[cfg(windows)]
fn read_memory_array() -> Result<Option<MemoryArrayRow>, InspectreError> {
    let con = WMIConnection::new()?;
    let rows: Vec<MemoryArrayRow> = con.raw_query(
        "SELECT MemoryDevices, MaxCapacity, MaxCapacityEx, MemoryErrorCorrection \
         FROM Win32_PhysicalMemoryArray",
    )?;
    Ok(rows.into_iter().next())
}

/// Completa cada módulo do WMI com a estrutura SMBIOS do mesmo slot
/// (device locator e bank locator iguais). Cada estrutura é usada uma vez.
/// Tabela SMBIOS inteira pelo provedor `RSMB`. Não exige admin.
#[cfg(windows)]
fn read_raw_smbios() -> Option<Vec<u8>> {
    use windows::Win32::System::SystemInformation::{
        GetSystemFirmwareTable, FIRMWARE_TABLE_PROVIDER,
    };

    let provider = FIRMWARE_TABLE_PROVIDER(u32::from_be_bytes(*b"RSMB"));
    let size = unsafe { GetSystemFirmwareTable(provider, 0, None) };
    if size == 0 {
        return None;
    }
    let mut buffer = vec![0u8; size as usize];
    let written = unsafe { GetSystemFirmwareTable(provider, 0, Some(&mut buffer)) };
    if written == 0 || written > size {
        return None;
    }
    buffer.truncate(written as usize);
    Some(buffer)
}

#[cfg(windows)]
fn enrich_from_smbios(modules: &mut [MemoryModule], devices: &[smbios::MemoryDevice]) {
    let millivolts_to_v = |mv: Option<u16>| mv.map(|v| f32::from(v) / 1000.0);
    let mut used = vec![false; devices.len()];
    for module in modules.iter_mut() {
        let found = devices.iter().enumerate().position(|(i, d)| {
            !used[i]
                && same_label(d.device_locator.as_deref(), Some(module.slot.as_str()))
                && same_label(d.bank_locator.as_deref(), module.bank.as_deref())
        });
        let Some(index) = found else { continue };
        used[index] = true;
        let device = &devices[index];
        module.rank = device.rank;
        module.min_voltage_v = millivolts_to_v(device.min_voltage_mv);
        module.max_voltage_v = millivolts_to_v(device.max_voltage_mv);
        module.voltage_v = module
            .voltage_v
            .or(millivolts_to_v(device.configured_voltage_mv));
        module.configured_speed_mhz = module.configured_speed_mhz.or(device.configured_speed_mts);
        module.speed_mhz = module.speed_mhz.or(device.speed_mts);
    }
}

/// Rótulos de slot vindos do WMI e da SMBIOS: sem espaços nas pontas, sem
/// diferenciar caixa, e texto vazio vale o mesmo que ausente.
#[cfg(windows)]
fn same_label(a: Option<&str>, b: Option<&str>) -> bool {
    fn normalize(s: Option<&str>) -> Option<&str> {
        s.map(str::trim).filter(|s| !s.is_empty())
    }
    match (normalize(a), normalize(b)) {
        (Some(a), Some(b)) => a.eq_ignore_ascii_case(b),
        (None, None) => true,
        _ => false,
    }
}

/// O WMI chama de "MHz" o que é taxa DDR (MT/s); a DRAM roda na metade.
#[cfg(windows)]
fn dram_frequency_mhz(modules: &[MemoryModule]) -> Option<u32> {
    modules
        .iter()
        .find_map(|m| m.configured_speed_mhz.filter(|v| *v > 0))
        .map(|mts| mts / 2)
}

#[cfg(windows)]
const CHANNEL_LETTERS: [char; 8] = ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H'];

/// Descobre a letra do canal a partir do `DeviceLocator` e do `BankLabel`.
/// Fabricantes usam um ou outro: ASUS põe "DIMM_A1" no locator, MSI põe
/// "P0 CHANNEL A" no bank label, Intel usa "ChannelA-DIMM0".
#[cfg(windows)]
fn channel_letter(slot: &str, bank: Option<&str>) -> Option<char> {
    let haystack = format!("{} {}", slot, bank.unwrap_or_default()).to_uppercase();
    CHANNEL_LETTERS.into_iter().find(|letter| {
        [
            format!("CHANNEL{letter}"),
            format!("CHANNEL {letter}"),
            format!("CHANNEL-{letter}"),
            format!("CHANNEL_{letter}"),
            format!("DIMM_{letter}"),
            format!("DIMM-{letter}"),
            format!("DIMM {letter}"),
            format!("DDR4_{letter}"),
            format!("DDR5_{letter}"),
            format!("CHA{letter}"),
        ]
        .iter()
        .any(|needle| haystack.contains(needle.as_str()))
    })
}

/// Com rótulo de canal reconhecido, conta canais distintos. Sem rótulo, só
/// afirma "single" com um pente: dois ou mais pentes podem estar no mesmo
/// canal, e quatro pentes numa placa desktop costumam ser dual channel.
#[cfg(windows)]
fn detect_channels(modules: &[MemoryModule]) -> ChannelInfo {
    let letters: HashSet<char> = modules
        .iter()
        .filter_map(|m| channel_letter(&m.slot, m.bank.as_deref()))
        .collect();

    let detected = if letters.is_empty() && modules.len() == 1 {
        1
    } else {
        letters.len() as u8
    };

    let configuration = match detected {
        1 => ChannelConfig::Single,
        2 => ChannelConfig::Dual,
        3 => ChannelConfig::Triple,
        4 => ChannelConfig::Quad,
        _ => ChannelConfig::Unknown,
    };

    ChannelInfo {
        configuration,
        detected,
    }
}

/// `MemoryErrorCorrection` de `Win32_PhysicalMemoryArray`: 5 = single-bit ECC,
/// 6 = multi-bit ECC, 7 = CRC. 4 é paridade, que detecta mas não corrige.
#[cfg(windows)]
fn ecc_from_error_correction(code: u16) -> bool {
    matches!(code, 5..=7)
}

#[cfg(windows)]
fn map_smbios_memory_type(code: u32) -> Option<&'static str> {
    match code {
        0x12 => Some("DDR"),
        0x13 => Some("DDR2"),
        0x14 => Some("DDR2 FB-DIMM"),
        0x18 => Some("DDR3"),
        0x19 => Some("FBD2"),
        0x1A => Some("DDR4"),
        0x1B => Some("LPDDR"),
        0x1C => Some("LPDDR2"),
        0x1D => Some("LPDDR3"),
        0x1E => Some("LPDDR4"),
        0x1F => Some("Logical NVDIMM"),
        0x20 => Some("HBM"),
        0x21 => Some("HBM2"),
        0x22 => Some("DDR5"),
        0x23 => Some("LPDDR5"),
        0x24 => Some("HBM3"),
        _ => None,
    }
}

#[cfg(windows)]
fn map_cim_memory_type(code: u16) -> Option<&'static str> {
    match code {
        20 => Some("DDR"),
        21 => Some("DDR2"),
        22 => Some("DDR2 FB-DIMM"),
        24 => Some("DDR3"),
        25 => Some("FBD2"),
        26 => Some("DDR4"),
        _ => None,
    }
}

#[cfg(windows)]
fn map_form_factor(code: u16) -> Option<&'static str> {
    match code {
        8 => Some("DIMM"),
        12 => Some("SODIMM"),
        11 => Some("RIMM"),
        13 => Some("SRIMM"),
        15 => Some("FB-DIMM"),
        _ => None,
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    fn module(slot: &str, bank: Option<&str>) -> MemoryModule {
        MemoryModule {
            slot: slot.to_string(),
            bank: bank.map(String::from),
            size_bytes: 16 * 1024 * 1024 * 1024,
            memory_type: None,
            form_factor: None,
            speed_mhz: None,
            configured_speed_mhz: None,
            manufacturer: None,
            part_number: None,
            serial: None,
            data_width: None,
            total_width: None,
            voltage_v: None,
            rank: None,
            min_voltage_v: None,
            max_voltage_v: None,
        }
    }

    fn dimm(locator: &str, bank: Option<&str>, rank: u8) -> smbios::MemoryDevice {
        smbios::MemoryDevice {
            device_locator: Some(locator.to_string()),
            bank_locator: bank.map(String::from),
            size_mb: Some(16384),
            speed_mts: Some(5600),
            configured_speed_mts: Some(5200),
            rank: Some(rank),
            min_voltage_mv: Some(1100),
            max_voltage_mv: Some(1350),
            configured_voltage_mv: Some(1250),
        }
    }

    #[test]
    fn smbios_cru_completa_o_wmi_pelo_slot() {
        let mut modules = vec![
            module("DIMM 1", Some("P0 CHANNEL A")),
            module("DIMM 1", Some("P0 CHANNEL B")),
        ];
        let devices = [
            dimm("DIMM 1", Some("P0 CHANNEL B"), 2),
            dimm("DIMM 1", Some("P0 CHANNEL A"), 1),
        ];
        enrich_from_smbios(&mut modules, &devices);
        assert_eq!(modules[0].rank, Some(1));
        assert_eq!(modules[1].rank, Some(2));
        assert_eq!(modules[0].min_voltage_v, Some(1.1));
        assert_eq!(modules[0].max_voltage_v, Some(1.35));
        // WMI sem tensão e sem velocidade configurada: SMBIOS preenche.
        assert_eq!(modules[0].voltage_v, Some(1.25));
        assert_eq!(modules[0].configured_speed_mhz, Some(5200));
    }

    #[test]
    fn casamento_ignora_espacos_caixa_e_banco_vazio() {
        let mut modules = vec![
            module("DIMM_A1 ", Some("  ")),
            module("ChannelB-DIMM0", Some("bank 2")),
        ];
        let devices = [
            dimm("dimm_a1", None, 2),
            dimm(" CHANNELB-DIMM0", Some("BANK 2 "), 1),
        ];
        enrich_from_smbios(&mut modules, &devices);
        assert_eq!(modules[0].rank, Some(2));
        assert_eq!(modules[1].rank, Some(1));
    }

    #[test]
    fn smbios_sem_par_nao_muda_o_modulo() {
        let mut modules = vec![module("DIMM_A1", None)];
        modules[0].configured_speed_mhz = Some(4800);
        enrich_from_smbios(&mut modules, &[dimm("DIMM_B1", None, 2)]);
        assert_eq!(modules[0].rank, None);
        assert_eq!(modules[0].configured_speed_mhz, Some(4800));
    }

    #[test]
    fn frequencia_dram_e_metade_da_taxa_ddr() {
        let mut modules = vec![module("DIMM 0", None), module("DIMM 1", None)];
        assert_eq!(dram_frequency_mhz(&modules), None);
        modules[1].configured_speed_mhz = Some(4800);
        assert_eq!(dram_frequency_mhz(&modules), Some(2400));
        modules[0].speed_mhz = Some(5600);
        assert_eq!(dram_frequency_mhz(&modules), Some(2400));
    }

    #[test]
    fn canais_pelo_bank_label_estilo_msi() {
        let modules = [
            module("DIMM 1", Some("P0 CHANNEL A")),
            module("DIMM 1", Some("P0 CHANNEL B")),
        ];
        let info = detect_channels(&modules);
        assert_eq!(info.configuration, ChannelConfig::Dual);
        assert_eq!(info.detected, 2);
    }

    #[test]
    fn canais_pelo_device_locator_estilo_asus() {
        let modules = [
            module("DIMM_A1", Some("BANK 0")),
            module("DIMM_A2", Some("BANK 1")),
            module("DIMM_B1", Some("BANK 2")),
            module("DIMM_B2", Some("BANK 3")),
        ];
        let info = detect_channels(&modules);
        assert_eq!(info.configuration, ChannelConfig::Dual);
        assert_eq!(info.detected, 2);
    }

    #[test]
    fn canais_estilo_intel_e_gigabyte() {
        let intel = [
            module("ChannelA-DIMM0", Some("BANK 0")),
            module("ChannelB-DIMM0", Some("BANK 2")),
        ];
        assert_eq!(detect_channels(&intel).configuration, ChannelConfig::Dual);

        let gigabyte = [module("DDR5_A1", None), module("DDR5_B1", None)];
        assert_eq!(
            detect_channels(&gigabyte).configuration,
            ChannelConfig::Dual
        );
    }

    #[test]
    fn quatro_pentes_sem_rotulo_nao_viram_quad() {
        let modules = [
            module("DIMM 0", Some("BANK 0")),
            module("DIMM 1", Some("BANK 1")),
            module("DIMM 2", Some("BANK 2")),
            module("DIMM 3", Some("BANK 3")),
        ];
        let info = detect_channels(&modules);
        assert_eq!(info.configuration, ChannelConfig::Unknown);
        assert_eq!(info.detected, 0);
    }

    #[test]
    fn um_pente_e_single_e_nenhum_e_desconhecido() {
        let one = [module("DIMM 0", Some("BANK 0"))];
        let info = detect_channels(&one);
        assert_eq!(info.configuration, ChannelConfig::Single);
        assert_eq!(info.detected, 1);

        let info = detect_channels(&[]);
        assert_eq!(info.configuration, ChannelConfig::Unknown);
        assert_eq!(info.detected, 0);
    }

    #[test]
    fn mapa_smbios_segue_a_especificacao() {
        assert_eq!(map_smbios_memory_type(0x12), Some("DDR"));
        assert_eq!(map_smbios_memory_type(0x13), Some("DDR2"));
        assert_eq!(map_smbios_memory_type(0x14), Some("DDR2 FB-DIMM"));
        assert_eq!(map_smbios_memory_type(0x15), None);
        assert_eq!(map_smbios_memory_type(0x18), Some("DDR3"));
        assert_eq!(map_smbios_memory_type(0x1A), Some("DDR4"));
        assert_eq!(map_smbios_memory_type(0x22), Some("DDR5"));
        assert_eq!(map_smbios_memory_type(0x23), Some("LPDDR5"));
    }

    #[test]
    fn ecc_so_para_codigos_de_correcao() {
        assert!(!ecc_from_error_correction(3)); // None
        assert!(!ecc_from_error_correction(4)); // Parity
        assert!(ecc_from_error_correction(5)); // Single-bit ECC
        assert!(ecc_from_error_correction(6)); // Multi-bit ECC
        assert!(ecc_from_error_correction(7)); // CRC
    }

    #[test]
    fn sampler_reaproveitado_reporta_memoria_coerente() {
        let mut sampler = MemorySampler::new();
        for _ in 0..3 {
            let tick = sampler.tick();
            assert!(tick.total_bytes > 0);
            assert!(tick.used_bytes > 0);
            assert!(tick.used_bytes <= tick.total_bytes);
            assert!(tick.available_bytes <= tick.total_bytes);
        }
    }
}

#[cfg(test)]
mod snapshot_tests {
    use super::*;

    #[test]
    #[ignore = "lê o hardware da máquina; rode com --ignored --nocapture"]
    fn snapshot_do_hardware_real() {
        let info = read_snapshot().expect("snapshot");
        println!("{info:#?}");
    }
}
