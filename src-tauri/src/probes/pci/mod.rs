//! Enumeração PCI sem driver: SetupAPI no Windows e sysfs no Linux para os
//! dispositivos e o link PCIe, `pci.ids` para os nomes.

// As funções do SetupAPI só têm uso no código Windows.
#![cfg_attr(not(windows), allow(dead_code))]

mod ids;
mod linux;
#[cfg(windows)]
mod setupapi;
mod types;

#[allow(unused_imports)]
pub use linux::{find_pci_ids, lookup_names, read_link, PciNames};
#[allow(unused_imports)]
pub use types::{ChipsetDevice, ChipsetInfo, PciDevice};

use crate::probes::graphics::PcieLink;

/// Dispositivos PCI presentes, com classe e localização para o chipset. Fora
/// do Windows fica vazio por enquanto: a aba Gráficos do Linux lê o link pelo
/// sysfs (`linux::read_link`), e a ponte norte/sul ainda não tem leitura lá.
#[cfg(windows)]
pub fn enumerate() -> Vec<PciDevice> {
    setupapi::enumerate()
}

#[cfg(not(windows))]
pub fn enumerate() -> Vec<PciDevice> {
    Vec::new()
}

/// `PCI\VEN_1002&DEV_15BF&SUBSYS_88771043&REV_06\4&3C52951&0&0041` →
/// (vendor, device, subsystem, revisão).
pub fn parse_instance_id(instance_id: &str) -> Option<(u16, u16, u32, u8)> {
    let upper = instance_id.to_ascii_uppercase();
    let hardware = upper.strip_prefix("PCI\\")?.split('\\').next()?;
    let field = |prefix: &str| {
        hardware
            .split('&')
            .find_map(|part| part.strip_prefix(prefix))
            .and_then(|hex| u32::from_str_radix(hex, 16).ok())
    };
    Some((
        u16::try_from(field("VEN_")?).ok()?,
        u16::try_from(field("DEV_")?).ok()?,
        field("SUBSYS_").unwrap_or(0),
        field("REV_")
            .and_then(|r| u8::try_from(r).ok())
            .unwrap_or(0),
    ))
}

/// Classe e subclasse pelo `CC_bbss[pp]` dos Compatible IDs, para os
/// dispositivos sem `DEVPKEY_PciDevice_BaseClass` (a host bridge, em geral).
pub fn class_from_compatible_ids<'a>(ids: impl IntoIterator<Item = &'a str>) -> Option<(u8, u8)> {
    ids.into_iter().find_map(|id| {
        let upper = id.to_ascii_uppercase();
        let code = upper
            .split(['\\', '&'])
            .find_map(|part| part.strip_prefix("CC_"))?;
        let base = u8::from_str_radix(code.get(0..2)?, 16).ok()?;
        let sub = u8::from_str_radix(code.get(2..4)?, 16).ok()?;
        Some((base, sub))
    })
}

/// `PCI bus 0, device 31, function 0` → (0, 31, 0).
/// O texto é traduzido pelo Windows; só os três números importam.
pub fn parse_location(location: &str) -> Option<(u32, u32, u32)> {
    let mut numbers = location
        .split(|c: char| !c.is_ascii_digit())
        .filter(|part| !part.is_empty())
        .map(|part| part.parse::<u32>().ok());
    let location = (numbers.next()??, numbers.next()??, numbers.next()??);
    numbers.next().is_none().then_some(location)
}

/// Códigos de `DEVPKEY_PciDevice_*LinkSpeed` seguem o campo Link Speed do
/// PCIe: 1 = 2,5 GT/s (1.x) até 6 = 64 GT/s (6.0). Cada par é
/// (velocidade, largura); código fora da faixa vira `None`, e sem nenhum
/// campo conhecido não há link.
pub fn link_from_codes(
    current: (Option<u32>, Option<u32>),
    max: (Option<u32>, Option<u32>),
) -> Option<PcieLink> {
    const RATES_GTS: [f32; 6] = [2.5, 5.0, 8.0, 16.0, 32.0, 64.0];
    let generation = |code: Option<u32>| u8::try_from(code?).ok().filter(|g| (1..=6).contains(g));
    let width = |lanes: Option<u32>| u8::try_from(lanes?).ok().filter(|w| (1..=32).contains(w));
    let speed = |g: Option<u8>| g.map(|g| RATES_GTS[usize::from(g) - 1]);

    let current_generation = generation(current.0);
    let max_generation = generation(max.0);
    let link = PcieLink {
        current_speed_gts: speed(current_generation),
        current_width: width(current.1),
        current_generation,
        max_speed_gts: speed(max_generation),
        max_width: width(max.1),
        max_generation,
    };
    let known = link.current_generation.is_some()
        || link.current_width.is_some()
        || link.max_generation.is_some()
        || link.max_width.is_some();
    known.then_some(link)
}

const CLASS_BRIDGE: u8 = 0x06;
const SUBCLASS_HOST: u8 = 0x00;
const SUBCLASS_ISA: u8 = 0x01;

/// Ponte norte: host bridge de menor endereço no barramento 0. Ponte sul:
/// ISA bridge (LPC/eSPI na Intel, FCH na AMD) no barramento 0.
pub fn pick_chipset(devices: &[PciDevice]) -> ChipsetInfo {
    let bridge = |sub_class: u8| {
        devices
            .iter()
            .filter(|d| d.base_class == Some(CLASS_BRIDGE) && d.sub_class == Some(sub_class))
            .filter(|d| d.location.is_some_and(|(bus, _, _)| bus == 0))
            .min_by_key(|d| d.location)
            .map(describe)
    };
    ChipsetInfo {
        northbridge: bridge(SUBCLASS_HOST),
        southbridge: bridge(SUBCLASS_ISA),
    }
}

fn describe(device: &PciDevice) -> ChipsetDevice {
    let db = ids::database();
    ChipsetDevice {
        vendor: db.vendor(device.vendor_id).map(String::from),
        name: db
            .device(device.vendor_id, device.device_id)
            .map(String::from),
        vendor_id: device.vendor_id,
        device_id: device.device_id,
        revision: device.revision,
    }
}

/// Acha o dispositivo de um adapter (vendor, device, subsystem), pulando os
/// já usados: duas GPUs iguais não podem herdar o mesmo link.
pub fn find_device(
    devices: &[PciDevice],
    used: &mut [bool],
    vendor_id: u32,
    device_id: u32,
    subsys_id: u32,
) -> Option<usize> {
    let index = devices.iter().enumerate().position(|(i, d)| {
        !used[i]
            && u32::from(d.vendor_id) == vendor_id
            && u32::from(d.device_id) == device_id
            && (subsys_id == 0 || d.subsys_id == subsys_id)
    })?;
    used[index] = true;
    Some(index)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(
        vendor_id: u16,
        device_id: u16,
        class: (u8, u8),
        location: (u32, u32, u32),
    ) -> PciDevice {
        PciDevice {
            vendor_id,
            device_id,
            base_class: Some(class.0),
            sub_class: Some(class.1),
            location: Some(location),
            ..PciDevice::default()
        }
    }

    #[test]
    fn instance_id_do_setupapi() {
        assert_eq!(
            parse_instance_id(r"PCI\VEN_1002&DEV_15BF&SUBSYS_88771043&REV_06\4&3C52951&0&0041"),
            Some((0x1002, 0x15BF, 0x8877_1043, 0x06))
        );
        assert_eq!(
            parse_instance_id(r"pci\ven_8086&dev_7a04&subsys_00000000&rev_11\3&11583659&0&f8"),
            Some((0x8086, 0x7A04, 0, 0x11))
        );
        assert_eq!(parse_instance_id(r"USB\VID_046D&PID_C52B\5&1"), None);
        assert_eq!(parse_instance_id(r"PCI\VEN_ZZZZ&DEV_0001"), None);
    }

    #[test]
    fn classe_pelos_compatible_ids() {
        let ids = [
            r"PCI\VEN_1022&DEV_14E8&REV_00",
            r"PCI\VEN_1022&DEV_14E8",
            r"PCI\VEN_1022&CC_060000",
            r"PCI\VEN_1022&CC_0600",
            r"PCI\CC_060000",
        ];
        assert_eq!(class_from_compatible_ids(ids), Some((0x06, 0x00)));
        assert_eq!(
            class_from_compatible_ids([r"PCI\VEN_8086&CC_0601"]),
            Some((0x06, 0x01))
        );
        assert_eq!(class_from_compatible_ids([r"PCI\VEN_8086&DEV_1234"]), None);
    }

    #[test]
    fn localizacao_em_ingles_e_portugues() {
        assert_eq!(
            parse_location("PCI bus 0, device 31, function 0"),
            Some((0, 31, 0))
        );
        assert_eq!(
            parse_location("Barramento PCI 3, dispositivo 0, função 1"),
            Some((3, 0, 1))
        );
        assert_eq!(parse_location("Internal"), None);
    }

    #[test]
    fn link_pelos_codigos_do_setupapi() {
        let link = link_from_codes((Some(3), Some(8)), (Some(4), Some(16))).unwrap();
        assert_eq!(link.current_generation, Some(3));
        assert_eq!(link.current_speed_gts, Some(8.0));
        assert_eq!(link.current_width, Some(8));
        assert_eq!(link.max_generation, Some(4));
        assert_eq!(link.max_speed_gts, Some(16.0));
        assert_eq!(link.max_width, Some(16));

        let gen1 = link_from_codes((Some(1), Some(1)), (Some(5), Some(4))).unwrap();
        assert_eq!(gen1.current_speed_gts, Some(2.5));
        assert_eq!(gen1.max_speed_gts, Some(32.0));
    }

    #[test]
    fn codigo_fora_da_faixa_vira_none() {
        let link = link_from_codes((Some(0), Some(0)), (Some(9), Some(16))).unwrap();
        assert_eq!(link.current_generation, None);
        assert_eq!(link.current_width, None);
        assert_eq!(link.max_generation, None);
        assert_eq!(link.max_width, Some(16));
        assert_eq!(link_from_codes((None, None), (None, None)), None);
        assert_eq!(link_from_codes((Some(0), Some(0)), (None, Some(64))), None);
    }

    #[test]
    fn chipset_amd_host_bridge_e_fch() {
        let devices = [
            device(0x1022, 0x14ea, (0x06, 0x00), (0, 1, 0)),
            device(0x1022, 0x14e8, (0x06, 0x00), (0, 0, 0)),
            device(0x1002, 0x15bf, (0x03, 0x00), (0xc5, 0, 0)),
            device(0x1022, 0x790e, (0x06, 0x01), (0, 0x14, 3)),
        ];
        let chipset = pick_chipset(&devices);
        let north = chipset.northbridge.unwrap();
        assert_eq!(north.device_id, 0x14e8);
        assert_eq!(north.name.as_deref(), Some("Phoenix/Phoenix2 Root Complex"));
        assert_eq!(
            north.vendor.as_deref(),
            Some("Advanced Micro Devices, Inc. [AMD]")
        );
        let south = chipset.southbridge.unwrap();
        assert_eq!(south.name.as_deref(), Some("FCH LPC Bridge"));
    }

    #[test]
    fn ponte_fora_do_barramento_0_nao_e_chipset() {
        let devices = [device(0x8086, 0x1234, (0x06, 0x01), (2, 0, 0))];
        assert_eq!(pick_chipset(&devices), ChipsetInfo::default());
    }

    #[test]
    fn gpus_iguais_pegam_dispositivos_diferentes() {
        let mut gpu = device(0x10de, 0x2504, (0x03, 0x00), (1, 0, 0));
        gpu.subsys_id = 0x1234_1462;
        let mut second = gpu.clone();
        second.location = Some((2, 0, 0));
        let devices = [gpu, second];
        let mut used = vec![false; devices.len()];
        assert_eq!(
            find_device(&devices, &mut used, 0x10de, 0x2504, 0x1234_1462),
            Some(0)
        );
        assert_eq!(
            find_device(&devices, &mut used, 0x10de, 0x2504, 0x1234_1462),
            Some(1)
        );
        assert_eq!(
            find_device(&devices, &mut used, 0x10de, 0x2504, 0x1234_1462),
            None
        );
    }

    #[test]
    fn subsystem_zerado_casa_so_por_vendor_e_device() {
        let devices = [device(0x1002, 0x15bf, (0x03, 0x00), (0xc5, 0, 0))];
        let mut used = vec![false; 1];
        assert_eq!(find_device(&devices, &mut used, 0x1002, 0x15bf, 0), Some(0));
    }
}
