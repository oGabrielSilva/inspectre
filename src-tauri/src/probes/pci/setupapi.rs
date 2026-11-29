//! Enumeração PCI pelo SetupAPI. Tudo aqui responde para usuário comum.

use windows::core::{w, GUID};
use windows::Win32::Devices::DeviceAndDriverInstallation::{
    SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInfo, SetupDiGetClassDevsW,
    SetupDiGetDeviceInstanceIdW, SetupDiGetDevicePropertyW, DIGCF_ALLCLASSES, DIGCF_PRESENT,
    HDEVINFO, SP_DEVINFO_DATA,
};
use windows::Win32::Devices::Properties::{
    DEVPKEY_Device_CompatibleIds, DEVPKEY_Device_LocationInfo, DEVPROPTYPE, DEVPROP_TYPE_BYTE,
    DEVPROP_TYPE_STRING, DEVPROP_TYPE_STRING_LIST, DEVPROP_TYPE_UINT32,
};
use windows::Win32::Foundation::DEVPROPKEY;

use super::{
    class_from_compatible_ids, link_from_codes, parse_instance_id, parse_location, PciDevice,
};

/// `DEVPKEY_PciDevice_*` (pciprop.h). O crate `windows` não traz essas
/// chaves, então elas são declaradas aqui com o GUID e o pid do SDK.
const PCI_DEVICE_PROPERTIES: GUID = GUID::from_u128(0x3ab22e31_8264_4b4e_9af5_a8d2d8e33e62);

const fn pci_key(pid: u32) -> DEVPROPKEY {
    DEVPROPKEY {
        fmtid: PCI_DEVICE_PROPERTIES,
        pid,
    }
}

const BASE_CLASS: DEVPROPKEY = pci_key(3);
const SUB_CLASS: DEVPROPKEY = pci_key(4);
const CURRENT_LINK_SPEED: DEVPROPKEY = pci_key(9);
const CURRENT_LINK_WIDTH: DEVPROPKEY = pci_key(10);
const MAX_LINK_SPEED: DEVPROPKEY = pci_key(11);
const MAX_LINK_WIDTH: DEVPROPKEY = pci_key(12);

struct DeviceSet(HDEVINFO);

impl Drop for DeviceSet {
    fn drop(&mut self) {
        let _ = unsafe { SetupDiDestroyDeviceInfoList(self.0) };
    }
}

pub fn enumerate() -> Vec<PciDevice> {
    let set = match unsafe {
        SetupDiGetClassDevsW(None, w!("PCI"), None, DIGCF_PRESENT | DIGCF_ALLCLASSES)
    } {
        Ok(handle) => DeviceSet(handle),
        Err(err) => {
            tracing::warn!(?err, "SetupDiGetClassDevsW(PCI) falhou");
            return Vec::new();
        }
    };

    let mut devices = Vec::new();
    for index in 0.. {
        let mut data = SP_DEVINFO_DATA {
            cbSize: std::mem::size_of::<SP_DEVINFO_DATA>() as u32,
            ..Default::default()
        };
        if unsafe { SetupDiEnumDeviceInfo(set.0, index, &mut data) }.is_err() {
            break;
        }
        if let Some(device) = read_device(&set, &data) {
            devices.push(device);
        }
    }
    devices
}

fn read_device(set: &DeviceSet, data: &SP_DEVINFO_DATA) -> Option<PciDevice> {
    let mut buffer = [0u16; 512];
    unsafe { SetupDiGetDeviceInstanceIdW(set.0, data, Some(&mut buffer), None) }.ok()?;
    let instance_id = decode_utf16(&buffer);
    let (vendor_id, device_id, subsys_id, revision) = parse_instance_id(&instance_id)?;

    let u32_of = |key| property_u32(set, data, key);
    let class = match (
        property_u8(set, data, &BASE_CLASS),
        property_u8(set, data, &SUB_CLASS),
    ) {
        (Some(base), Some(sub)) => Some((base, sub)),
        _ => property_string_list(set, data, &DEVPKEY_Device_CompatibleIds)
            .and_then(|ids| class_from_compatible_ids(ids.iter().map(String::as_str))),
    };
    Some(PciDevice {
        vendor_id,
        device_id,
        subsys_id,
        revision,
        base_class: class.map(|(base, _)| base),
        sub_class: class.map(|(_, sub)| sub),
        location: property_string(set, data, &DEVPKEY_Device_LocationInfo)
            .as_deref()
            .and_then(parse_location),
        link: link_from_codes(
            (u32_of(&CURRENT_LINK_SPEED), u32_of(&CURRENT_LINK_WIDTH)),
            (u32_of(&MAX_LINK_SPEED), u32_of(&MAX_LINK_WIDTH)),
        ),
    })
}

fn property(
    set: &DeviceSet,
    data: &SP_DEVINFO_DATA,
    key: &DEVPROPKEY,
) -> Option<(DEVPROPTYPE, Vec<u8>)> {
    // Primeira chamada sem buffer: falha com ERROR_INSUFFICIENT_BUFFER e
    // devolve o tamanho. A segunda lê a propriedade inteira, de qualquer
    // tamanho (listas de IDs passam de 512 bytes em alguns dispositivos).
    let mut kind = DEVPROPTYPE::default();
    let mut size = 0u32;
    let _ =
        unsafe { SetupDiGetDevicePropertyW(set.0, data, key, &mut kind, None, Some(&mut size), 0) };
    if size == 0 {
        return None;
    }
    let mut buffer = vec![0u8; size as usize];
    unsafe {
        SetupDiGetDevicePropertyW(
            set.0,
            data,
            key,
            &mut kind,
            Some(&mut buffer),
            Some(&mut size),
            0,
        )
    }
    .ok()?;
    buffer.truncate(size as usize);
    Some((kind, buffer))
}

fn property_u32(set: &DeviceSet, data: &SP_DEVINFO_DATA, key: &DEVPROPKEY) -> Option<u32> {
    match property(set, data, key)? {
        (kind, bytes) if kind == DEVPROP_TYPE_UINT32 => {
            Some(u32::from_le_bytes(bytes.get(..4)?.try_into().ok()?))
        }
        _ => None,
    }
}

/// pciprop.h documenta a classe como byte, mas o Windows 11 entrega UInt32.
/// Aceita os dois.
fn property_u8(set: &DeviceSet, data: &SP_DEVINFO_DATA, key: &DEVPROPKEY) -> Option<u8> {
    match property(set, data, key)? {
        (kind, bytes) if kind == DEVPROP_TYPE_BYTE => bytes.first().copied(),
        (kind, bytes) if kind == DEVPROP_TYPE_UINT32 => {
            u8::try_from(u32::from_le_bytes(bytes.get(..4)?.try_into().ok()?)).ok()
        }
        _ => None,
    }
}

fn property_string(set: &DeviceSet, data: &SP_DEVINFO_DATA, key: &DEVPROPKEY) -> Option<String> {
    match property(set, data, key)? {
        (kind, bytes) if kind == DEVPROP_TYPE_STRING => Some(decode_utf16(&wide_chars(&bytes))),
        _ => None,
    }
}

/// `DEVPROP_TYPE_STRING_LIST`: strings separadas por NUL, com NUL duplo no fim.
fn property_string_list(
    set: &DeviceSet,
    data: &SP_DEVINFO_DATA,
    key: &DEVPROPKEY,
) -> Option<Vec<String>> {
    match property(set, data, key)? {
        (kind, bytes) if kind == DEVPROP_TYPE_STRING_LIST => Some(
            wide_chars(&bytes)
                .split(|&c| c == 0)
                .filter(|part| !part.is_empty())
                .map(String::from_utf16_lossy)
                .collect(),
        ),
        _ => None,
    }
}

fn wide_chars(bytes: &[u8]) -> Vec<u16> {
    let (pairs, _odd_byte) = bytes.as_chunks::<2>();
    pairs.iter().map(|pair| u16::from_le_bytes(*pair)).collect()
}

fn decode_utf16(buffer: &[u16]) -> String {
    let end = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..end])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Roda em qualquer máquina, inclusive VM Hyper-V do CI, onde o barramento
    /// PCI é virtual e pode não ter bridge nenhuma (ou nenhum dispositivo).
    #[test]
    fn enumeracao_nao_entra_em_panico_e_so_traz_ids_validos() {
        for device in enumerate() {
            assert_ne!(device.vendor_id, 0xFFFF);
        }
    }

    #[test]
    #[ignore = "exige PC físico com chipset; rode com --ignored"]
    fn pc_fisico_tem_bridge_e_localizacao() {
        let devices = enumerate();
        assert!(!devices.is_empty(), "todo PC x86 tem host bridge");
        assert!(devices.iter().any(|d| d.base_class == Some(0x06)));
        assert!(devices.iter().any(|d| d.location.is_some()));
    }

    #[test]
    #[ignore = "lê o hardware da máquina; rode com --ignored --nocapture"]
    fn lista_dispositivos_e_links() {
        for d in enumerate() {
            println!(
                "{:04x}:{:04x} sub {:08x} rev {:02x} class {:?}/{:?} at {:?} link {:?}",
                d.vendor_id,
                d.device_id,
                d.subsys_id,
                d.revision,
                d.base_class,
                d.sub_class,
                d.location,
                d.link
            );
        }
    }
}
