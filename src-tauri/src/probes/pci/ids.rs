//! Nomes de vendor e device pelo recorte do `pci.ids` embutido no binário
//! (`src-tauri/data/pci.ids`, BSD-3-Clause; ver `scripts/update-pci-ids.mjs`).

use std::collections::HashMap;
use std::sync::OnceLock;

const PCI_IDS: &str = include_str!("../../../data/pci.ids");

pub struct PciIds {
    vendors: HashMap<u16, Vendor>,
}

struct Vendor {
    name: String,
    devices: HashMap<u16, String>,
}

impl PciIds {
    /// Formato: `vvvv  nome` para vendor, `\tdddd  nome` para device. Linhas
    /// com dois tabs (subsistemas) e a seção de classes (`C xx`) são ignoradas.
    pub fn parse(source: &str) -> Self {
        let mut vendors: HashMap<u16, Vendor> = HashMap::new();
        let mut current: Option<u16> = None;
        for line in source.lines() {
            if line.starts_with("C ") {
                break;
            }
            if line.starts_with('#') || line.starts_with("\t\t") {
                continue;
            }
            if let Some(rest) = line.strip_prefix('\t') {
                let device = current.and_then(|vendor| Some((vendor, split_entry(rest)?)));
                if let Some((vendor, (id, name))) = device {
                    if let Some(v) = vendors.get_mut(&vendor) {
                        v.devices.insert(id, name.to_string());
                    }
                }
                continue;
            }
            current = split_entry(line).map(|(id, name)| {
                vendors.insert(
                    id,
                    Vendor {
                        name: name.to_string(),
                        devices: HashMap::new(),
                    },
                );
                id
            });
        }
        Self { vendors }
    }

    pub fn vendor(&self, vendor_id: u16) -> Option<&str> {
        self.vendors.get(&vendor_id).map(|v| v.name.as_str())
    }

    pub fn device(&self, vendor_id: u16, device_id: u16) -> Option<&str> {
        self.vendors
            .get(&vendor_id)?
            .devices
            .get(&device_id)
            .map(String::as_str)
    }
}

fn split_entry(line: &str) -> Option<(u16, &str)> {
    let (id, name) = line.split_once("  ")?;
    let id = u16::from_str_radix(id, 16).ok()?;
    Some((id, name.trim()))
}

/// Banco embutido, montado na primeira consulta.
pub fn database() -> &'static PciIds {
    static DB: OnceLock<PciIds> = OnceLock::new();
    DB.get_or_init(|| PciIds::parse(PCI_IDS))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
# comentario
1022  Advanced Micro Devices, Inc. [AMD]
\t14e8  Phoenix/Phoenix2 Root Complex
\t790e  FCH LPC Bridge
\t\t1043 8877  subsistema ignorado
8086  Intel Corporation
\t7a04  Z790 Chipset LPC/eSPI Controller
# devices sem vendor valido sao descartados
\tzzzz  lixo
C 00  Unclassified device
\t00  Non-VGA unclassified device
";

    #[test]
    fn le_vendors_e_devices_e_ignora_subsistemas_e_classes() {
        let ids = PciIds::parse(SAMPLE);
        assert_eq!(
            ids.vendor(0x1022),
            Some("Advanced Micro Devices, Inc. [AMD]")
        );
        assert_eq!(ids.device(0x1022, 0x790e), Some("FCH LPC Bridge"));
        assert_eq!(
            ids.device(0x8086, 0x7a04),
            Some("Z790 Chipset LPC/eSPI Controller")
        );
        assert_eq!(ids.device(0x1022, 0x1043), None);
        assert_eq!(ids.vendor(0x0000), None);
    }

    #[test]
    fn banco_embutido_conhece_chipsets_e_gpus() {
        let db = database();
        assert_eq!(db.vendor(0x10de), Some("NVIDIA Corporation"));
        assert_eq!(db.device(0x1022, 0x790e), Some("FCH LPC Bridge"));
        assert!(db
            .device(0x1002, 0x15bf)
            .is_some_and(|n| n.contains("780M")));
        // Vendor fora do recorte de devices ainda tem nome.
        assert!(db.vendor(0x14e4).is_some_and(|n| n.contains("Broadcom")));
    }
}
