use serde::Serialize;
use ts_rs::TS;

use super::spd::SpdSlot;

/// Estado do modo avançado, sem tocar no driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum AdvancedAvailability {
    /// Só existe no Windows x86/x64.
    // Construído só fora do Windows; o tipo é o mesmo nas duas plataformas.
    #[cfg_attr(windows, allow(dead_code))]
    UnsupportedPlatform,
    NotInstalled,
    /// Chave no registro, mas sem o `PawnIOLib.dll`.
    Broken,
    Installed,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedStatus {
    pub enabled: bool,
    pub availability: AdvancedAvailability,
    pub driver_version: Option<String>,
    pub install_location: Option<String>,
    pub detail: Option<String>,
}

/// Por que uma seção não trouxe dados.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum IssueCode {
    /// Processo sem elevação: o PawnIO só abre como administrador.
    AccessDenied,
    /// CPU, chipset ou geração sem suporte nesta versão.
    Unsupported,
    /// O blob do módulo não veio no pacote.
    ModuleMissing,
    /// O driver recusou carregar o módulo.
    ModuleLoad,
    /// O módulo carregou, mas a leitura falhou.
    ReadFailed,
    /// A PawnIOLib não carregou.
    Library,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct SectionIssue {
    pub code: IssueCode,
    pub detail: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCpu {
    pub package_temperature_c: Option<f32>,
    pub tj_max_c: Option<f32>,
    pub core_voltage_v: Option<f32>,
    pub bclk_mhz: Option<f32>,
    pub base_multiplier: Option<f32>,
    pub issue: Option<SectionIssue>,
}

/// Timings em uso pelo controlador de memória.
#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct MemoryTimings {
    /// Frequência do clock da DRAM (metade da taxa em MT/s).
    pub dram_clock_mhz: Option<f32>,
    pub cl: Option<u32>,
    pub trcd_rd: Option<u32>,
    pub trcd_wr: Option<u32>,
    pub trp: Option<u32>,
    pub tras: Option<u32>,
    pub trc: Option<u32>,
    /// Command rate: 1 ou 2 (1T/2T).
    pub command_rate: Option<u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedMemory {
    pub timings: Option<MemoryTimings>,
    pub issue: Option<SectionIssue>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedSpd {
    pub slots: Vec<SpdSlot>,
    pub issue: Option<SectionIssue>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedSnapshot {
    pub cpu: AdvancedCpu,
    pub memory: AdvancedMemory,
    pub spd: AdvancedSpd,
}
