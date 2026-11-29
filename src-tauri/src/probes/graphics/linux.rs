//! GPUs no Linux por `/sys/class/drm`, sem root.
//!
//! Cada `cardN` aponta para o dispositivo PCI (`cardN/device`), de onde vêm
//! os IDs, o driver (`uevent`), o link PCIe, a VRAM (só `amdgpu` informa) e a
//! temperatura pelo hwmon do próprio dispositivo. O nome sai do `pci.ids` do
//! sistema, quando o pacote `hwdata`/`pciutils` está instalado.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use super::types::{GpuKind, GpuVendor, GraphicsAdapter, GraphicsInfo};
use super::{classify_kind, classify_vendor};
use crate::probes::pci::{find_pci_ids, lookup_names, read_link};
use crate::probes::sysfs::{join, numbered_entries, read_hex, read_trimmed, read_u64};

pub fn read_graphics(root: &Path) -> GraphicsInfo {
    let pci_ids = find_pci_ids(root);
    let mut seen_slots = HashSet::new();
    let mut adapters = Vec::new();

    for (_, card) in numbered_entries(&join(root, "sys/class/drm"), "card") {
        let device = card.join("device");
        let Some(vendor_id) = read_hex(&device.join("vendor")) else {
            // vgem e outros dispositivos de plataforma não são PCI.
            continue;
        };
        let uevent = read_trimmed(&device.join("uevent")).unwrap_or_default();
        let slot = uevent_value(&uevent, "PCI_SLOT_NAME");
        if let Some(slot) = slot {
            if !seen_slots.insert(slot.to_string()) {
                continue;
            }
        }

        let device_id = read_hex(&device.join("device")).unwrap_or(0);
        let subsys_vendor = read_hex(&device.join("subsystem_vendor")).unwrap_or(0);
        let subsys_device = read_hex(&device.join("subsystem_device")).unwrap_or(0);
        let revision = read_hex(&device.join("revision")).unwrap_or(0);
        let driver = uevent_value(&uevent, "DRIVER").map(String::from);

        let vendor = classify_vendor(vendor_id);
        let names = pci_ids
            .as_deref()
            .map(|ids| lookup_names(ids, vendor_id, device_id))
            .unwrap_or_default();
        let name = adapter_name(
            vendor,
            names.vendor.as_deref(),
            names.device.as_deref(),
            vendor_id,
            device_id,
        );

        let dedicated = read_u64(&device.join("mem_info_vram_total"));
        let shared = read_u64(&device.join("mem_info_gtt_total"));
        let mut kind = classify_kind(&name, vendor, dedicated, false);
        // A GPU integrada da Intel fica sempre em 00:02.0. Uma Intel em outro
        // endereço é placa dedicada (Arc), mesmo sem nome no pci.ids.
        if vendor == GpuVendor::Intel
            && kind == GpuKind::Integrated
            && slot.is_some_and(|s| !s.ends_with(":00:02.0"))
        {
            kind = GpuKind::Dedicated;
        }

        adapters.push(GraphicsAdapter {
            name,
            vendor,
            vendor_id,
            device_id,
            // Mesmo layout do SubSysId do DXGI: dispositivo no alto, fabricante embaixo.
            subsys_id: (subsys_device << 16) | subsys_vendor,
            revision,
            kind,
            dedicated_memory_bytes: dedicated,
            shared_memory_bytes: shared,
            driver_version: driver.map(|d| driver_label(root, &d)),
            driver_date: None,
            video_processor: names.device,
            current_resolution: None,
            refresh_rate_hz: None,
            pcie_link: read_link(&device),
            temperature_c: device_temperature(&device),
            nvidia: None,
        });
    }

    GraphicsInfo { adapters }
}

/// Módulos fora da árvore (NVIDIA) têm `/sys/module/<driver>/version`; os da
/// árvore (`amdgpu`, `i915`) seguem a versão do kernel e não têm.
fn driver_label(root: &Path, driver: &str) -> String {
    match read_trimmed(&join(root, &format!("sys/module/{driver}/version"))) {
        Some(version) => format!("{driver} {version}"),
        None => driver.to_string(),
    }
}

fn uevent_value<'a>(uevent: &'a str, key: &str) -> Option<&'a str> {
    uevent
        .lines()
        .find_map(|line| line.strip_prefix(key)?.strip_prefix('='))
        .map(str::trim)
        .filter(|v| !v.is_empty())
}

fn adapter_name(
    vendor: GpuVendor,
    vendor_name: Option<&str>,
    device_name: Option<&str>,
    vendor_id: u32,
    device_id: u32,
) -> String {
    let vendor_label = match vendor {
        GpuVendor::Nvidia => Some("NVIDIA"),
        GpuVendor::Amd => Some("AMD"),
        GpuVendor::Intel => Some("Intel"),
        _ => None,
    }
    .or(vendor_name)
    .unwrap_or("GPU");
    match device_name {
        Some(device) => format!("{vendor_label} {device}"),
        None => format!("{vendor_label} {vendor_id:04X}:{device_id:04X}"),
    }
}

/// Temperatura do hwmon do próprio dispositivo (`amdgpu`, `nouveau`, `xe`).
/// O driver proprietário da NVIDIA não cria hwmon; fica `None`.
fn device_temperature(device: &Path) -> Option<f32> {
    let hwmon_dir = device.join("hwmon");
    let entries = fs::read_dir(hwmon_dir).ok()?;
    entries.filter_map(Result::ok).find_map(|entry| {
        read_u64(&entry.path().join("temp1_input")).map(|milli| milli as f32 / 1000.0)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probes::sysfs::fixture;

    #[test]
    fn apu_amd_com_link_temperatura_e_vram() {
        let info = read_graphics(&fixture("amd-desktop"));
        assert_eq!(info.adapters.len(), 1, "conectores e renderD não são GPUs");
        let gpu = &info.adapters[0];
        assert_eq!(gpu.name, "AMD Phoenix1");
        assert_eq!(gpu.vendor, GpuVendor::Amd);
        assert_eq!(gpu.vendor_id, 0x1002);
        assert_eq!(gpu.device_id, 0x15BF);
        assert_eq!(gpu.subsys_id, 0x15BF_1849);
        assert_eq!(gpu.revision, 0xC1);
        assert_eq!(gpu.kind, GpuKind::Integrated);
        assert_eq!(gpu.dedicated_memory_bytes, Some(512 * 1024 * 1024));
        assert_eq!(gpu.shared_memory_bytes, Some(16_106_127_360));
        assert_eq!(gpu.video_processor.as_deref(), Some("Phoenix1"));
        assert_eq!(gpu.driver_version.as_deref(), Some("amdgpu"));
        assert_eq!(gpu.temperature_c, Some(41.0));
        let link = gpu.pcie_link.expect("link");
        assert_eq!(link.current_generation, Some(4));
        assert_eq!(link.current_width, Some(16));
    }

    #[test]
    fn intel_integrada_e_nvidia_dedicada_sem_pci_ids() {
        let info = read_graphics(&fixture("intel-desktop"));
        assert_eq!(info.adapters.len(), 2);

        let igpu = &info.adapters[0];
        assert_eq!(igpu.name, "Intel 8086:A780");
        assert_eq!(igpu.kind, GpuKind::Integrated);
        assert_eq!(igpu.pcie_link, None);
        assert_eq!(igpu.temperature_c, None);

        let dgpu = &info.adapters[1];
        assert_eq!(dgpu.name, "NVIDIA 10DE:2786");
        assert_eq!(dgpu.kind, GpuKind::Dedicated);
        assert_eq!(
            dgpu.dedicated_memory_bytes, None,
            "o driver da NVIDIA não informa VRAM"
        );
        assert_eq!(dgpu.shared_memory_bytes, None);
        assert_eq!(dgpu.video_processor, None);
        assert_eq!(dgpu.driver_version.as_deref(), Some("nvidia 565.77"));
        assert_eq!(dgpu.subsys_id, 0x8935_1043);
        assert_eq!(
            dgpu.pcie_link.and_then(|l| l.max_generation),
            Some(4),
            "link máximo mesmo com a GPU em Gen1 no repouso"
        );
    }

    #[test]
    fn intel_arc_dedicada_sem_vram_no_sysfs() {
        let info = read_graphics(&fixture("intel-arc"));
        assert_eq!(info.adapters.len(), 3);

        let igpu = &info.adapters[0];
        assert_eq!(igpu.name, "Intel AlderLake-S GT1");
        assert_eq!(igpu.kind, GpuKind::Integrated);

        let arc = &info.adapters[1];
        assert_eq!(arc.name, "Intel DG2 [Arc A770]");
        assert_eq!(arc.kind, GpuKind::Dedicated);
        assert_eq!(arc.dedicated_memory_bytes, None);

        let battlemage = &info.adapters[2];
        assert_eq!(battlemage.name, "Intel 8086:E20B");
        assert_eq!(
            battlemage.kind,
            GpuKind::Dedicated,
            "sem nome no pci.ids, a Intel fora de 00:02.0 é dedicada"
        );
    }

    #[test]
    fn valor_do_uevent() {
        let uevent = "DRIVER=amdgpu\nPCI_SLOT_NAME=0000:0e:00.0\nEMPTY=";
        assert_eq!(uevent_value(uevent, "DRIVER"), Some("amdgpu"));
        assert_eq!(uevent_value(uevent, "PCI_SLOT_NAME"), Some("0000:0e:00.0"));
        assert_eq!(uevent_value(uevent, "EMPTY"), None);
        assert_eq!(uevent_value(uevent, "PCI_ID"), None);
    }
}
