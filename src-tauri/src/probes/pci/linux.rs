//! Dispositivos PCI no sysfs do Linux: link PCIe e nomes do `pci.ids`.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

use crate::probes::graphics::PcieLink;
use crate::probes::sysfs::{join, read_trimmed, read_u64};

/// Onde as distros instalam o `pci.ids` (pacotes `hwdata` ou `pciutils`).
pub const PCI_IDS_CANDIDATES: [&str; 3] = [
    "usr/share/hwdata/pci.ids",
    "usr/share/misc/pci.ids",
    "usr/share/pci.ids",
];

/// Lê `current_link_*` e `max_link_*` de um dispositivo em `/sys/bus/pci`.
/// Devolve `None` quando o dispositivo não informa link (GPU integrada em
/// barramento interno costuma dizer `Unknown` e largura 0).
pub fn read_link(device: &Path) -> Option<PcieLink> {
    let current_speed_gts =
        read_trimmed(&device.join("current_link_speed")).and_then(|s| parse_link_speed(&s));
    let max_speed_gts =
        read_trimmed(&device.join("max_link_speed")).and_then(|s| parse_link_speed(&s));
    let current_width = read_width(&device.join("current_link_width"));
    let max_width = read_width(&device.join("max_link_width"));

    if current_speed_gts.is_none()
        && max_speed_gts.is_none()
        && current_width.is_none()
        && max_width.is_none()
    {
        return None;
    }

    Some(PcieLink {
        current_speed_gts,
        current_width,
        current_generation: current_speed_gts.and_then(generation),
        max_speed_gts,
        max_width,
        max_generation: max_speed_gts.and_then(generation),
    })
}

fn read_width(path: &Path) -> Option<u8> {
    read_u64(path)
        .filter(|w| *w > 0)
        .and_then(|w| u8::try_from(w).ok())
}

/// `"16.0 GT/s PCIe"` vira 16.0. Kernels antigos escrevem `"8 GT/s"` e
/// `"2.5 GT/s"`; `"Unknown"` vira `None`.
pub fn parse_link_speed(raw: &str) -> Option<f32> {
    let number = raw.split_whitespace().next()?;
    let value: f32 = number.parse().ok()?;
    (value > 0.0).then_some(value)
}

/// Geração PCIe pela taxa por pista.
pub fn generation(speed_gts: f32) -> Option<u8> {
    const TABLE: [(f32, u8); 7] = [
        (2.5, 1),
        (5.0, 2),
        (8.0, 3),
        (16.0, 4),
        (32.0, 5),
        (64.0, 6),
        (128.0, 7),
    ];
    TABLE
        .iter()
        .find(|(gts, _)| (speed_gts - gts).abs() < 0.1)
        .map(|(_, gen)| *gen)
}

/// Primeiro `pci.ids` que existe sob a raiz.
pub fn find_pci_ids(root: &Path) -> Option<PathBuf> {
    PCI_IDS_CANDIDATES
        .iter()
        .map(|rel| join(root, rel))
        .find(|path| path.is_file())
}

/// Nome do fabricante e do dispositivo no `pci.ids`, lendo o arquivo em
/// streaming (tem mais de 1 MB). Linhas de fabricante não têm recuo; as de
/// dispositivo têm um tab; as de subsistema, dois.
pub fn lookup_names(pci_ids: &Path, vendor_id: u32, device_id: u32) -> PciNames {
    let mut names = PciNames::default();
    let Ok(file) = File::open(pci_ids) else {
        return names;
    };
    let vendor_key = format!("{vendor_id:04x}");
    let device_key = format!("{device_id:04x}");
    let mut in_vendor = false;

    for line in BufReader::new(file).lines().map_while(Result::ok) {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        if !line.starts_with('\t') {
            if in_vendor || line.starts_with("C ") {
                break;
            }
            if let Some(rest) = line.strip_prefix(vendor_key.as_str()) {
                in_vendor = true;
                names.vendor = Some(rest.trim().to_string());
            }
            continue;
        }
        if !in_vendor || line.starts_with("\t\t") {
            continue;
        }
        if let Some(rest) = line[1..].strip_prefix(device_key.as_str()) {
            names.device = Some(rest.trim().to_string());
            break;
        }
    }
    names
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct PciNames {
    pub vendor: Option<String>,
    pub device: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probes::sysfs::fixture;

    #[test]
    fn velocidade_do_link_em_varios_formatos() {
        assert_eq!(parse_link_speed("16.0 GT/s PCIe"), Some(16.0));
        assert_eq!(parse_link_speed("8 GT/s"), Some(8.0));
        assert_eq!(parse_link_speed("2.5 GT/s PCIe"), Some(2.5));
        assert_eq!(parse_link_speed("Unknown"), None);
        assert_eq!(parse_link_speed(""), None);
    }

    #[test]
    fn geracao_pela_taxa() {
        assert_eq!(generation(2.5), Some(1));
        assert_eq!(generation(5.0), Some(2));
        assert_eq!(generation(8.0), Some(3));
        assert_eq!(generation(16.0), Some(4));
        assert_eq!(generation(32.0), Some(5));
        assert_eq!(generation(64.0), Some(6));
        assert_eq!(generation(3.0), None);
    }

    #[test]
    fn link_de_gpu_dedicada_em_economia() {
        let device = join(&fixture("intel-desktop"), "sys/class/drm/card1/device");
        let link = read_link(&device).expect("link");
        assert_eq!(link.current_speed_gts, Some(2.5));
        assert_eq!(link.current_generation, Some(1));
        assert_eq!(link.current_width, Some(16));
        assert_eq!(link.max_speed_gts, Some(16.0));
        assert_eq!(link.max_generation, Some(4));
        assert_eq!(link.max_width, Some(16));
    }

    #[test]
    fn integrada_sem_link_informado() {
        let device = join(&fixture("intel-desktop"), "sys/class/drm/card0/device");
        assert!(read_link(&device).is_none());
    }

    #[test]
    fn nomes_do_pci_ids() {
        let ids = find_pci_ids(&fixture("amd-desktop")).expect("pci.ids");
        let names = lookup_names(&ids, 0x1002, 0x73BF);
        assert_eq!(
            names.vendor.as_deref(),
            Some("Advanced Micro Devices, Inc. [AMD/ATI]")
        );
        assert_eq!(
            names.device.as_deref(),
            Some("Navi 21 [Radeon RX 6800/6800 XT / 6900 XT]")
        );

        let unknown_device = lookup_names(&ids, 0x10DE, 0x0001);
        assert_eq!(unknown_device.vendor.as_deref(), Some("NVIDIA Corporation"));
        assert_eq!(unknown_device.device, None);

        assert_eq!(lookup_names(&ids, 0xFFFF, 0x0001), PciNames::default());
    }

    #[test]
    fn subsistema_nao_e_confundido_com_dispositivo() {
        let ids = find_pci_ids(&fixture("amd-desktop")).expect("pci.ids");
        // "1002 0e3a" é linha de subsistema (dois tabs) dentro de 73bf.
        assert_eq!(lookup_names(&ids, 0x1002, 0x1002).device, None);
    }
}
