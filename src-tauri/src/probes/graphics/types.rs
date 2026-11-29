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
    /// Link PCIe atual e máximo: SetupAPI no Windows, sysfs no Linux. No
    /// Windows fica `None` em GPU integrada, cujo "link" é a malha interna.
    pub pcie_link: Option<PcieLink>,
    /// Temperatura da GPU: hwmon no Linux, NVML no Windows (só NVIDIA).
    pub temperature_c: Option<f32>,
    /// Clocks, uso e consumo pela NVML. Só em GPU NVIDIA com driver.
    pub nvidia: Option<NvidiaDetails>,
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

#[derive(Debug, Clone, Serialize, TS, PartialEq, Default)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct NvidiaDetails {
    pub gpu_clock_mhz: Option<u32>,
    pub memory_clock_mhz: Option<u32>,
    pub max_gpu_clock_mhz: Option<u32>,
    pub max_memory_clock_mhz: Option<u32>,
    pub temperature_c: Option<u32>,
    pub gpu_utilization_pct: Option<u32>,
    pub memory_utilization_pct: Option<u32>,
    pub power_w: Option<f32>,
    pub memory_total_bytes: Option<u64>,
    pub memory_used_bytes: Option<u64>,
    pub vbios_version: Option<String>,
    pub cuda_cores: Option<u32>,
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
