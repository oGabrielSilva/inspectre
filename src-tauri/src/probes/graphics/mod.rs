mod linux;
#[cfg_attr(not(windows), allow(dead_code))]
mod nvml;
mod types;

#[allow(unused_imports)]
pub use types::{
    GpuKind, GpuVendor, GraphicsAdapter, GraphicsInfo, NvidiaDetails, PcieLink, Resolution,
};

#[cfg(windows)]
use serde::Deserialize;
#[cfg(windows)]
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, IDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE,
};
#[cfg(windows)]
use wmi::WMIConnection;

use crate::error::InspectreError;
#[cfg(windows)]
use crate::probes::pci;
#[cfg(windows)]
use crate::util::format_cim_date;

#[cfg(target_os = "linux")]
pub fn read_snapshot() -> Result<GraphicsInfo, InspectreError> {
    Ok(linux::read_graphics(std::path::Path::new(
        crate::probes::sysfs::SYSTEM_ROOT,
    )))
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn read_snapshot() -> Result<GraphicsInfo, InspectreError> {
    Ok(GraphicsInfo {
        adapters: Vec::new(),
    })
}

#[cfg(windows)]
pub fn read_snapshot() -> Result<GraphicsInfo, InspectreError> {
    let dxgi_adapters = enumerate_dxgi_adapters().unwrap_or_else(|err| {
        tracing::warn!(?err, "falha ao enumerar DXGI adapters");
        Vec::new()
    });

    let wmi_controllers = read_video_controllers().unwrap_or_else(|err| {
        tracing::warn!(?err, "Win32_VideoController indisponível");
        Vec::new()
    });

    let adapter_names: Vec<&str> = dxgi_adapters.iter().map(|a| a.name.as_str()).collect();
    let controller_names: Vec<Option<&str>> =
        wmi_controllers.iter().map(|c| c.name.as_deref()).collect();
    let matches = match_controllers(&adapter_names, &controller_names);

    let pci_devices = pci::enumerate();
    let mut pci_used = vec![false; pci_devices.len()];
    let nvidia_gpus = nvml::read_all();
    let mut nvidia_used = vec![false; nvidia_gpus.len()];

    let adapters = dxgi_adapters
        .into_iter()
        .zip(matches)
        .map(|(dxgi, index)| {
            let ids = (dxgi.vendor_id, dxgi.device_id, dxgi.subsys_id);
            let pci_device = pci::find_device(&pci_devices, &mut pci_used, ids.0, ids.1, ids.2)
                .map(|i| &pci_devices[i]);
            let link = pci_device.and_then(|d| d.link);
            let bus = pci_device.and_then(|d| d.location).map(|(bus, _, _)| bus);
            let nvidia = nvml::match_gpu(&nvidia_gpus, &mut nvidia_used, ids, bus)
                .map(|i| nvidia_gpus[i].details.clone());
            let mut adapter = merge_adapter(dxgi, index.map(|i| &wmi_controllers[i]), link);
            adapter.temperature_c = nvidia
                .as_ref()
                .and_then(|n| n.temperature_c)
                .map(|c| c as f32);
            adapter.nvidia = nvidia;
            adapter
        })
        .collect();

    Ok(GraphicsInfo { adapters })
}

#[cfg(windows)]
#[derive(Debug)]
struct DxgiAdapter {
    name: String,
    vendor_id: u32,
    device_id: u32,
    subsys_id: u32,
    revision: u32,
    dedicated_memory_bytes: u64,
    shared_memory_bytes: u64,
    is_software: bool,
}

#[cfg(windows)]
fn enumerate_dxgi_adapters() -> Result<Vec<DxgiAdapter>, InspectreError> {
    let mut adapters = Vec::new();
    unsafe {
        let factory: IDXGIFactory1 =
            CreateDXGIFactory1().map_err(|e| InspectreError::Internal(e.to_string()))?;
        let mut index: u32 = 0;
        while let Ok(adapter) = factory.EnumAdapters1(index) {
            if let Ok(desc) = adapter.GetDesc1() {
                let name = decode_wide(&desc.Description);
                let is_software = (desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32) != 0;

                adapters.push(DxgiAdapter {
                    name,
                    vendor_id: desc.VendorId,
                    device_id: desc.DeviceId,
                    subsys_id: desc.SubSysId,
                    revision: desc.Revision,
                    dedicated_memory_bytes: desc.DedicatedVideoMemory as u64,
                    shared_memory_bytes: desc.SharedSystemMemory as u64,
                    is_software,
                });
            }
            index += 1;
        }
    }
    Ok(adapters)
}

#[cfg(windows)]
fn decode_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end]).trim().to_string()
}

#[cfg(windows)]
#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct VideoControllerRow {
    name: Option<String>,
    driver_version: Option<String>,
    driver_date: Option<String>,
    current_horizontal_resolution: Option<u32>,
    current_vertical_resolution: Option<u32>,
    current_refresh_rate: Option<u32>,
    video_processor: Option<String>,
}

#[cfg(windows)]
fn read_video_controllers() -> Result<Vec<VideoControllerRow>, InspectreError> {
    let con = WMIConnection::new()?;
    let rows: Vec<VideoControllerRow> = con.raw_query(
        "SELECT Name, DriverVersion, DriverDate, CurrentHorizontalResolution, \
         CurrentVerticalResolution, CurrentRefreshRate, VideoProcessor FROM Win32_VideoController",
    )?;
    Ok(rows)
}

/// Casa cada adapter DXGI com uma linha de `Win32_VideoController` pelo nome
/// (sem diferenciar caixa). Cada linha é usada uma vez só, para que duas GPUs
/// do mesmo modelo não herdem o driver e a resolução da primeira.
#[cfg(windows)]
fn match_controllers(adapters: &[&str], controllers: &[Option<&str>]) -> Vec<Option<usize>> {
    let mut used = vec![false; controllers.len()];
    adapters
        .iter()
        .map(|adapter| {
            let index = controllers.iter().enumerate().position(|(i, name)| {
                !used[i] && name.is_some_and(|n| n.eq_ignore_ascii_case(adapter))
            })?;
            used[index] = true;
            Some(index)
        })
        .collect()
}

#[cfg(windows)]
fn merge_adapter(
    dxgi: DxgiAdapter,
    matched: Option<&VideoControllerRow>,
    link: Option<PcieLink>,
) -> GraphicsAdapter {
    let current_resolution = matched.and_then(|c| {
        match (
            c.current_horizontal_resolution,
            c.current_vertical_resolution,
        ) {
            (Some(w), Some(h)) if w > 0 && h > 0 => Some(Resolution {
                width: w,
                height: h,
            }),
            _ => None,
        }
    });

    let refresh_rate_hz = matched
        .and_then(|c| c.current_refresh_rate)
        .filter(|&v| v > 0);
    let driver_version = matched.and_then(|c| c.driver_version.clone());
    let driver_date = matched
        .and_then(|c| c.driver_date.as_deref())
        .and_then(format_cim_date);
    let video_processor = matched.and_then(|c| c.video_processor.clone());

    let vendor = classify_vendor(dxgi.vendor_id);
    let kind = classify_kind(
        &dxgi.name,
        vendor,
        Some(dxgi.dedicated_memory_bytes),
        dxgi.is_software,
    );

    GraphicsAdapter {
        name: dxgi.name,
        vendor,
        vendor_id: dxgi.vendor_id,
        device_id: dxgi.device_id,
        subsys_id: dxgi.subsys_id,
        revision: dxgi.revision,
        kind,
        dedicated_memory_bytes: Some(dxgi.dedicated_memory_bytes),
        shared_memory_bytes: Some(dxgi.shared_memory_bytes),
        driver_version,
        driver_date,
        video_processor,
        current_resolution,
        refresh_rate_hz,
        pcie_link: visible_link(kind, link),
        temperature_c: None,
        nvidia: None,
    }
}

#[cfg(windows)]
fn visible_link(kind: GpuKind, link: Option<PcieLink>) -> Option<PcieLink> {
    link.filter(|_| matches!(kind, GpuKind::Dedicated | GpuKind::Unknown))
}

#[cfg_attr(not(any(windows, target_os = "linux")), allow(dead_code))]
fn classify_vendor(vendor_id: u32) -> GpuVendor {
    match vendor_id {
        0x10DE => GpuVendor::Nvidia,
        0x1002 | 0x1022 => GpuVendor::Amd,
        0x8086 => GpuVendor::Intel,
        0x1414 => GpuVendor::Microsoft,
        0x5143 | 0x4D4F4351 => GpuVendor::Qualcomm,
        _ => GpuVendor::Other,
    }
}

/// Nem o DXGI nem o sysfs dizem se a GPU é integrada. A memória "dedicada"
/// também não basta: APUs AMD reservam de 512 MB a vários GB de RAM como
/// carve-out. Por isso o nome do modelo vem antes do tamanho da memória. No
/// Linux o nome vem do `pci.ids`, que usa o codinome do chip (Phoenix1,
/// Rembrandt), daí a lista de codinomes de APU.
#[cfg_attr(not(any(windows, target_os = "linux")), allow(dead_code))]
fn classify_kind(
    raw_name: &str,
    vendor: GpuVendor,
    dedicated: Option<u64>,
    is_software: bool,
) -> GpuKind {
    const GIB: u64 = 1024 * 1024 * 1024;
    const AMD_APU_CODENAMES: [&str; 12] = [
        "RAVEN",
        "PICASSO",
        "RENOIR",
        "LUCIENNE",
        "CEZANNE",
        "BARCELO",
        "REMBRANDT",
        "MENDOCINO",
        "RAPHAEL",
        "PHOENIX",
        "HAWK POINT",
        "STRIX",
    ];

    if is_software || vendor == GpuVendor::Microsoft {
        return GpuKind::Software;
    }

    let name = raw_name.to_uppercase();
    let vram_known = dedicated;
    let dedicated = dedicated.unwrap_or(0);
    match vendor {
        GpuVendor::Nvidia => GpuKind::Dedicated,
        GpuVendor::Qualcomm => GpuKind::Integrated,
        GpuVendor::Intel => {
            let discrete_arc = ["ARC(TM) A", "ARC(TM) B", "ARC A", "ARC B", "ARC PRO"]
                .iter()
                .any(|needle| name.contains(needle));
            // No Linux só o `amdgpu` informa VRAM; sem o dado, o nome basta.
            if discrete_arc && vram_known.is_none_or(|vram| vram >= 2 * GIB) {
                GpuKind::Dedicated
            } else {
                GpuKind::Integrated
            }
        }
        GpuVendor::Amd => {
            let discrete = [" RX ", "RADEON PRO", "FIREPRO", "INSTINCT"]
                .iter()
                .any(|needle| format!(" {name} ").contains(needle));
            let integrated = name.contains("RADEON(TM) GRAPHICS")
                || name.contains("RADEON GRAPHICS")
                || name.contains("VEGA")
                || name.ends_with("M GRAPHICS")
                || AMD_APU_CODENAMES.iter().any(|c| name.contains(c));
            if discrete {
                GpuKind::Dedicated
            } else if integrated {
                GpuKind::Integrated
            } else if dedicated >= 4 * GIB {
                GpuKind::Dedicated
            } else {
                GpuKind::Unknown
            }
        }
        _ if dedicated >= GIB => GpuKind::Dedicated,
        _ => GpuKind::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIB: u64 = 1024 * 1024 * 1024;
    const MIB: u64 = 1024 * 1024;

    fn kind(name: &str, vendor_id: u32, dedicated: u64) -> GpuKind {
        classify_kind(name, classify_vendor(vendor_id), Some(dedicated), false)
    }

    #[test]
    fn arc_dedicada_sem_vram_conhecida() {
        let arc = classify_kind("Intel DG2 [Arc A770]", GpuVendor::Intel, None, false);
        assert_eq!(arc, GpuKind::Dedicated);
        let igpu = classify_kind(
            "Intel Meteor Lake-P [Intel Arc Graphics]",
            GpuVendor::Intel,
            None,
            false,
        );
        assert_eq!(igpu, GpuKind::Integrated);
    }

    #[test]
    fn apu_amd_pelo_codinome_do_pci_ids() {
        assert_eq!(kind("AMD Phoenix1", 0x1002, 512 * MIB), GpuKind::Integrated);
        assert_eq!(
            kind("AMD Rembrandt [Radeon 680M]", 0x1002, 512 * MIB),
            GpuKind::Integrated
        );
        assert_eq!(
            kind(
                "AMD Navi 21 [Radeon RX 6800/6800 XT / 6900 XT]",
                0x1002,
                16 * GIB
            ),
            GpuKind::Dedicated
        );
    }

    #[test]
    fn apu_amd_com_carve_out_grande_e_integrada() {
        assert_eq!(
            kind("AMD Radeon(TM) Graphics", 0x1002, 512 * MIB),
            GpuKind::Integrated
        );
        assert_eq!(
            kind("AMD Radeon 780M Graphics", 0x1002, 2 * GIB),
            GpuKind::Integrated
        );
        assert_eq!(
            kind("AMD Radeon(TM) Vega 8 Graphics", 0x1002, 2 * GIB),
            GpuKind::Integrated
        );
    }

    #[test]
    fn placas_dedicadas() {
        assert_eq!(
            kind("AMD Radeon RX 7800 XT", 0x1002, 16 * GIB),
            GpuKind::Dedicated
        );
        assert_eq!(
            kind("NVIDIA GeForce RTX 4070", 0x10DE, 12 * GIB),
            GpuKind::Dedicated
        );
        assert_eq!(
            kind("Intel(R) Arc(TM) B580 Graphics", 0x8086, 12 * GIB),
            GpuKind::Dedicated
        );
    }

    #[test]
    fn integradas_intel_e_qualcomm() {
        assert_eq!(
            kind("Intel(R) UHD Graphics 770", 0x8086, 128 * MIB),
            GpuKind::Integrated
        );
        assert_eq!(
            kind("Intel(R) Arc(TM) Graphics", 0x8086, 128 * MIB),
            GpuKind::Integrated
        );
        assert_eq!(
            kind("Qualcomm(R) Adreno(TM) X1-85 GPU", 0x4D4F4351, 0),
            GpuKind::Integrated
        );
    }

    #[test]
    fn render_por_software() {
        assert_eq!(
            kind("Microsoft Basic Render Driver", 0x1414, 0),
            GpuKind::Software
        );
    }

    #[cfg(windows)]
    #[test]
    fn link_so_aparece_em_gpu_que_nao_e_integrada() {
        let link = pci::link_from_codes((Some(4), Some(8)), (Some(4), Some(16)));
        assert!(link.is_some());
        assert_eq!(visible_link(GpuKind::Dedicated, link), link);
        assert_eq!(visible_link(GpuKind::Unknown, link), link);
        assert_eq!(visible_link(GpuKind::Integrated, link), None);
        assert_eq!(visible_link(GpuKind::Software, link), None);
        assert_eq!(visible_link(GpuKind::Dedicated, None), None);
    }

    #[cfg(windows)]
    #[test]
    fn gpus_iguais_pegam_controladores_diferentes() {
        let matched = match_controllers(
            &["NVIDIA GeForce RTX 3060", "NVIDIA GeForce RTX 3060"],
            &[
                Some("NVIDIA GeForce RTX 3060"),
                Some("NVIDIA GeForce RTX 3060"),
            ],
        );
        assert_eq!(matched, vec![Some(0), Some(1)]);
    }

    #[cfg(windows)]
    #[test]
    fn casamento_ignora_caixa_e_deixa_sem_par() {
        let matched = match_controllers(
            &["AMD Radeon(TM) Graphics", "Microsoft Basic Render Driver"],
            &[None, Some("amd radeon(tm) graphics")],
        );
        assert_eq!(matched, vec![Some(1), None]);
    }

    #[test]
    #[ignore = "lê o hardware da máquina; rode com --ignored --nocapture"]
    fn snapshot_do_hardware_real() {
        let info = read_snapshot().expect("snapshot");
        println!("{info:#?}");
    }
}
