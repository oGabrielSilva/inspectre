use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, Serialize, TS, PartialEq)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct PcieLinkState {
    /// Geração do PCIe (1 a 6).
    pub generation: u8,
    /// Número de lanes (x1, x4, x16...).
    pub width: u8,
    pub transfer_rate_gts: f32,
}

#[derive(Debug, Clone, Copy, Serialize, TS, PartialEq, Default)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct PcieLink {
    pub current: Option<PcieLinkState>,
    pub max: Option<PcieLinkState>,
}

#[derive(Debug, Clone, Serialize, TS, PartialEq)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct ChipsetDevice {
    pub vendor: Option<String>,
    pub name: Option<String>,
    pub vendor_id: u16,
    pub device_id: u16,
    pub revision: u8,
}

/// Ponte norte (host bridge) e ponte sul (ISA/LPC bridge) no barramento 0,
/// como o CPU-Z chama na aba Mainboard.
#[derive(Debug, Clone, Serialize, TS, PartialEq, Default)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct ChipsetInfo {
    pub northbridge: Option<ChipsetDevice>,
    pub southbridge: Option<ChipsetDevice>,
}

/// Dispositivo PCI lido do SetupAPI. Interno: não vai para o frontend.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PciDevice {
    pub vendor_id: u16,
    pub device_id: u16,
    pub subsys_id: u32,
    pub revision: u8,
    pub base_class: Option<u8>,
    pub sub_class: Option<u8>,
    /// (barramento, dispositivo, função).
    pub location: Option<(u32, u32, u32)>,
    pub link: PcieLink,
}
