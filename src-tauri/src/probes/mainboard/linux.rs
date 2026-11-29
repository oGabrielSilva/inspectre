//! Placa-mãe, BIOS e segurança no Linux, sem root.
//!
//! `/sys/class/dmi/id` expõe a SMBIOS já decodificada. Os seriais
//! (`board_serial`, `product_serial`) e a tabela crua são 0400 (só root): sem
//! root o serial fica `None`, sem erro.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

use std::path::Path;

use super::types::{BiosInfo, FirmwareType, MainboardInfo, SecurityInfo};
use crate::probes::pci::ChipsetInfo;
use crate::probes::sysfs::{join, read_bytes, read_trimmed, Access};

/// Variável EFI `SecureBoot` (GUID do EFI_GLOBAL_VARIABLE). O efivarfs a
/// expõe como 0644: quatro bytes de atributos e um byte com o valor.
const SECURE_BOOT_VAR: &str =
    "sys/firmware/efi/efivars/SecureBoot-8be4df61-93ca-11d2-aa0d-00e098032b8c";

pub fn read_mainboard(root: &Path) -> MainboardInfo {
    let dmi = join(root, "sys/class/dmi/id");
    let field = |name: &str| read_trimmed(&dmi.join(name));

    let smbios_version = match read_bytes(&join(root, "sys/firmware/dmi/tables/smbios_entry_point"))
    {
        Access::Ok(bytes) => smbios_version(&bytes),
        Access::Denied | Access::Missing => None,
    };

    MainboardInfo {
        manufacturer: field("board_vendor"),
        product: field("board_name"),
        version: field("board_version"),
        serial: field("board_serial"),
        chassis_manufacturer: field("sys_vendor"),
        chassis_model: field("product_name"),
        // A ponte norte/sul pelo sysfs fica para depois; no Linux sai vazia.
        chipset: ChipsetInfo::default(),
        bios: BiosInfo {
            vendor: field("bios_vendor"),
            version: field("bios_version"),
            smbios_version,
            release_date: field("bios_date").as_deref().and_then(format_dmi_date),
            firmware_type: firmware_type(root, dmi.is_dir()),
        },
        security: read_security(root),
    }
}

/// Com `/sys/firmware/efi` o kernel subiu por UEFI. Sem ele, mas com DMI, a
/// máquina subiu por BIOS legado (ou CSM). Sem nenhum dos dois (WSL,
/// contêiner) não dá para afirmar.
fn firmware_type(root: &Path, has_dmi: bool) -> FirmwareType {
    if join(root, "sys/firmware/efi").is_dir() {
        FirmwareType::Uefi
    } else if has_dmi {
        FirmwareType::Bios
    } else {
        FirmwareType::Unknown
    }
}

fn read_security(root: &Path) -> SecurityInfo {
    let secure_boot = match read_bytes(&join(root, SECURE_BOOT_VAR)) {
        Access::Ok(bytes) => bytes.get(4).map(|value| *value == 1),
        Access::Denied | Access::Missing => None,
    };

    let tpm = join(root, "sys/class/tpm/tpm0");
    let tpm_present = tpm.is_dir();
    let tpm_spec_version =
        read_trimmed(&tpm.join("tpm_version_major")).and_then(|major| match major.as_str() {
            "1" => Some("1.2".to_string()),
            "2" => Some("2.0".to_string()),
            _ => None,
        });

    SecurityInfo {
        secure_boot,
        tpm_present,
        tpm_enabled: None,
        tpm_spec_version,
    }
}

/// `bios_date` vem como `MM/DD/YYYY`; a UI usa `YYYY-MM-DD` como no Windows.
fn format_dmi_date(raw: &str) -> Option<String> {
    let mut parts = raw.trim().split('/');
    let month: u8 = parts.next()?.parse().ok()?;
    let day: u8 = parts.next()?.parse().ok()?;
    let year_raw = parts.next()?;
    let mut year: u16 = year_raw.parse().ok()?;
    // Firmware antigo grava o ano com dois dígitos ("01/02/99").
    if year_raw.len() == 2 {
        year += if year >= 80 { 1900 } else { 2000 };
    }
    if parts.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    Some(format!("{year:04}-{month:02}-{day:02}"))
}

/// Versão da SMBIOS pelo entry point (`_SM3_` de 64 bits ou `_SM_` de 32).
/// O arquivo é 0400; só responde quando o app roda como root.
fn smbios_version(entry_point: &[u8]) -> Option<String> {
    let (major, minor) = if entry_point.starts_with(b"_SM3_") {
        (entry_point.get(7)?, entry_point.get(8)?)
    } else if entry_point.starts_with(b"_SM_") {
        (entry_point.get(6)?, entry_point.get(7)?)
    } else {
        return None;
    };
    Some(format!("{major}.{minor}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probes::sysfs::fixture;

    #[test]
    fn placa_bios_uefi_secure_boot_e_tpm_da_amd() {
        let info = read_mainboard(&fixture("amd-desktop"));
        assert_eq!(info.manufacturer.as_deref(), Some("ASRock"));
        assert_eq!(info.product.as_deref(), Some("B650M Pro RS WiFi"));
        assert_eq!(info.version.as_deref(), Some("Default string"));
        assert_eq!(info.serial, None, "board_serial exige root");
        assert_eq!(info.chassis_manufacturer.as_deref(), Some("ASRock"));
        assert_eq!(info.chassis_model.as_deref(), Some("B650M Pro RS WiFi"));
        assert_eq!(
            info.bios.vendor.as_deref(),
            Some("American Megatrends International, LLC.")
        );
        assert_eq!(info.bios.version.as_deref(), Some("3.10"));
        assert_eq!(info.bios.release_date.as_deref(), Some("2024-09-12"));
        assert_eq!(info.bios.smbios_version, None);
        assert_eq!(info.bios.firmware_type, FirmwareType::Uefi);
        assert_eq!(info.security.secure_boot, Some(true));
        assert!(info.security.tpm_present);
        assert_eq!(info.security.tpm_spec_version.as_deref(), Some("2.0"));
        assert_eq!(info.security.tpm_enabled, None);
    }

    #[test]
    fn bios_legado_sem_efi_nem_tpm() {
        let info = read_mainboard(&fixture("intel-desktop"));
        assert_eq!(info.manufacturer.as_deref(), Some("ASUSTeK COMPUTER INC."));
        assert_eq!(info.product.as_deref(), Some("PRIME Z790-P WIFI"));
        assert_eq!(info.bios.release_date.as_deref(), Some("2024-05-16"));
        assert_eq!(info.bios.firmware_type, FirmwareType::Bios);
        assert_eq!(info.security.secure_boot, None);
        assert!(!info.security.tpm_present);
        assert_eq!(info.security.tpm_spec_version, None);
    }

    #[test]
    fn sem_dmi_tudo_desconhecido() {
        // O WSL2 não expõe /sys/class/dmi.
        let info = read_mainboard(&fixture("wsl2-ryzen-8700g"));
        assert_eq!(info.manufacturer, None);
        assert_eq!(info.bios.firmware_type, FirmwareType::Unknown);
    }

    #[test]
    fn data_do_dmi() {
        assert_eq!(format_dmi_date("09/12/2024").as_deref(), Some("2024-09-12"));
        assert_eq!(format_dmi_date("1/2/2020").as_deref(), Some("2020-01-02"));
        assert_eq!(format_dmi_date("01/02/99").as_deref(), Some("1999-01-02"));
        assert_eq!(format_dmi_date("12/31/05").as_deref(), Some("2005-12-31"));
        assert_eq!(format_dmi_date("2024-09-12"), None);
        assert_eq!(format_dmi_date(""), None);
    }

    #[test]
    fn versao_da_smbios_pelo_entry_point() {
        let mut sm3 = b"_SM3_".to_vec();
        sm3.extend_from_slice(&[0x00, 0x18, 3, 5, 0, 1, 0]);
        assert_eq!(smbios_version(&sm3).as_deref(), Some("3.5"));

        let mut sm2 = b"_SM_".to_vec();
        sm2.extend_from_slice(&[0x00, 0x1F, 2, 8]);
        assert_eq!(smbios_version(&sm2).as_deref(), Some("2.8"));

        assert_eq!(smbios_version(b"lixo"), None);
    }
}
