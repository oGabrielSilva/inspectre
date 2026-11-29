use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct GraphicsInfo {
    pub adapters: Vec<GraphicsAdapter>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct GraphicsAdapter {
    pub name: String,
    pub vendor: GpuVendor,
    pub vendor_id: u32,
    pub device_id: u32,
    pub subsys_id: u32,
    pub revision: u32,
    pub kind: GpuKind,
    /// `None` quando o sistema não informa (no Linux só o `amdgpu` expõe VRAM e GTT).
    pub dedicated_memory_bytes: Option<u64>,
    pub shared_memory_bytes: Option<u64>,
    pub driver_version: Option<String>,
    pub driver_date: Option<String>,
    pub video_processor: Option<String>,
    pub current_resolution: Option<Resolution>,
    pub refresh_rate_hz: Option<u32>,
    pub pcie_link: Option<PcieLink>,
    pub temperature_c: Option<f32>,
}

/// Link PCIe atual e máximo. A GPU reduz a geração em repouso para economizar
/// energia, por isso o atual pode ficar abaixo do máximo.
#[derive(Debug, Clone, Copy, Serialize, TS, PartialEq)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct PcieLink {
    pub current_speed_gts: Option<f32>,
    pub current_width: Option<u8>,
    pub current_generation: Option<u8>,
    pub max_speed_gts: Option<f32>,
    pub max_width: Option<u8>,
    pub max_generation: Option<u8>,
}

#[derive(Debug, Clone, Copy, Serialize, TS, PartialEq, Eq)]
#[ts(export)]
#[serde(rename_all = "lowercase")]
#[allow(dead_code)]
pub enum GpuVendor {
    Nvidia,
    Amd,
    Intel,
    Microsoft,
    Qualcomm,
    Other,
}

#[derive(Debug, Clone, Copy, Serialize, TS, PartialEq, Eq)]
#[ts(export)]
#[serde(rename_all = "lowercase")]
#[allow(dead_code)]
pub enum GpuKind {
    Dedicated,
    Integrated,
    Software,
    Unknown,
}

#[derive(Debug, Clone, Copy, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct Resolution {
    pub width: u32,
    pub height: u32,
}
