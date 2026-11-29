use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct MemoryInfo {
    pub total_bytes: u64,
    pub max_supported_bytes: Option<u64>,
    /// `None` quando o total de slots é desconhecido (Linux sem acesso à SMBIOS).
    pub slots_total: Option<u16>,
    pub slots_populated: u16,
    pub ecc_supported: bool,
    /// Clock real da DRAM (metade da taxa DDR configurada).
    pub dram_frequency_mhz: Option<u32>,
    pub channels: ChannelInfo,
    pub modules: Vec<MemoryModule>,
    /// Estado da leitura do SPD no Linux. `None` onde o SPD não é lido.
    pub spd_status: Option<SpdStatus>,
}

/// Por que os módulos vieram (ou não) do SPD no Linux.
#[derive(Debug, Clone, Copy, Serialize, TS, PartialEq, Eq)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)]
pub enum SpdStatus {
    /// Pelo menos um EEPROM foi lido.
    Read,
    /// O EEPROM existe mas só root lê.
    NeedsRoot,
    /// Nem `ee1004` (DDR4) nem `spd5118` (DDR5) estão carregados.
    ModuleMissing,
    /// O driver está carregado, mas nenhum dispositivo SPD foi criado no barramento I2C.
    NoDevices,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct ChannelInfo {
    pub configuration: ChannelConfig,
    pub detected: u8,
}

#[derive(Debug, Clone, Copy, Serialize, TS, PartialEq, Eq)]
#[ts(export)]
#[serde(rename_all = "lowercase")]
#[allow(dead_code)]
pub enum ChannelConfig {
    Single,
    Dual,
    Triple,
    Quad,
    Unknown,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct MemoryModule {
    pub slot: String,
    pub bank: Option<String>,
    pub size_bytes: u64,
    pub memory_type: Option<String>,
    pub form_factor: Option<String>,
    pub speed_mhz: Option<u32>,
    pub configured_speed_mhz: Option<u32>,
    pub manufacturer: Option<String>,
    pub part_number: Option<String>,
    pub serial: Option<String>,
    pub data_width: Option<u16>,
    pub total_width: Option<u16>,
    pub voltage_v: Option<f32>,
    /// Rank do módulo, da SMBIOS tipo 17 crua.
    pub rank: Option<u8>,
    pub min_voltage_v: Option<f32>,
    pub max_voltage_v: Option<f32>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct MemoryLiveTick {
    pub used_bytes: u64,
    pub available_bytes: u64,
    pub total_bytes: u64,
    pub swap_used_bytes: u64,
    pub swap_total_bytes: u64,
}
