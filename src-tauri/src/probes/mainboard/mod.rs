mod linux;
mod types;

#[allow(unused_imports)]
pub use types::{BiosInfo, FirmwareType, MainboardInfo, SecurityInfo};

#[cfg(windows)]
use serde::Deserialize;
#[cfg(windows)]
use windows::Win32::System::SystemInformation;
#[cfg(windows)]
use winreg::enums::HKEY_LOCAL_MACHINE;
#[cfg(windows)]
use winreg::RegKey;
#[cfg(windows)]
use wmi::WMIConnection;

use crate::error::InspectreError;
#[cfg(not(target_os = "linux"))]
use crate::probes::pci;
#[cfg(windows)]
use crate::util::format_cim_date;

#[cfg(target_os = "linux")]
pub fn read_snapshot() -> Result<MainboardInfo, InspectreError> {
    Ok(linux::read_mainboard(std::path::Path::new(
        crate::probes::sysfs::SYSTEM_ROOT,
    )))
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn read_snapshot() -> Result<MainboardInfo, InspectreError> {
    Ok(MainboardInfo {
        manufacturer: None,
        product: None,
        version: None,
        serial: None,
        chassis_manufacturer: None,
        chassis_model: None,
        chipset: pci::pick_chipset(&pci::enumerate()),
        bios: BiosInfo {
            vendor: None,
            version: None,
            smbios_version: None,
            release_date: None,
            firmware_type: FirmwareType::Unknown,
        },
        security: SecurityInfo {
            secure_boot: None,
            tpm_present: false,
            tpm_enabled: None,
            tpm_spec_version: None,
        },
    })
}

#[cfg(windows)]
pub fn read_snapshot() -> Result<MainboardInfo, InspectreError> {
    let baseboard = read_baseboard().unwrap_or_else(|err| {
        tracing::warn!(?err, "Win32_BaseBoard indisponível");
        None
    });

    let chassis = read_chassis().unwrap_or_else(|err| {
        tracing::warn!(?err, "Win32_ComputerSystem indisponível");
        None
    });

    let bios_row = read_bios().unwrap_or_else(|err| {
        tracing::warn!(?err, "Win32_BIOS indisponível");
        None
    });

    let bios = BiosInfo {
        vendor: bios_row.as_ref().and_then(|b| b.manufacturer.clone()),
        version: bios_row
            .as_ref()
            .and_then(|b| b.smbios_bios_version.clone()),
        smbios_version: bios_row.as_ref().and_then(smbios_version_string),
        release_date: bios_row
            .as_ref()
            .and_then(|b| b.release_date.as_deref())
            .and_then(format_cim_date),
        firmware_type: read_firmware_type(),
    };

    let security = read_security();

    Ok(MainboardInfo {
        manufacturer: baseboard.as_ref().and_then(|b| b.manufacturer.clone()),
        product: baseboard.as_ref().and_then(|b| b.product.clone()),
        version: baseboard.as_ref().and_then(|b| b.version.clone()),
        serial: baseboard.as_ref().and_then(|b| b.serial_number.clone()),
        chassis_manufacturer: chassis.as_ref().and_then(|c| c.manufacturer.clone()),
        chassis_model: chassis.as_ref().and_then(|c| c.model.clone()),
        chipset: pci::pick_chipset(&pci::enumerate()),
        bios,
        security,
    })
}

#[cfg(windows)]
#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct BaseboardRow {
    manufacturer: Option<String>,
    product: Option<String>,
    version: Option<String>,
    serial_number: Option<String>,
}

#[cfg(windows)]
fn read_baseboard() -> Result<Option<BaseboardRow>, InspectreError> {
    let con = WMIConnection::new()?;
    let rows: Vec<BaseboardRow> =
        con.raw_query("SELECT Manufacturer, Product, Version, SerialNumber FROM Win32_BaseBoard")?;
    Ok(rows.into_iter().next())
}

#[cfg(windows)]
#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct ComputerSystemRow {
    manufacturer: Option<String>,
    model: Option<String>,
}

#[cfg(windows)]
fn read_chassis() -> Result<Option<ComputerSystemRow>, InspectreError> {
    let con = WMIConnection::new()?;
    let rows: Vec<ComputerSystemRow> =
        con.raw_query("SELECT Manufacturer, Model FROM Win32_ComputerSystem")?;
    Ok(rows.into_iter().next())
}

#[cfg(windows)]
#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct BiosRow {
    manufacturer: Option<String>,
    smbios_bios_version: Option<String>,
    smbios_major_version: Option<u16>,
    smbios_minor_version: Option<u16>,
    release_date: Option<String>,
}

#[cfg(windows)]
fn read_bios() -> Result<Option<BiosRow>, InspectreError> {
    let con = WMIConnection::new()?;
    let rows: Vec<BiosRow> = con.raw_query(
        "SELECT Manufacturer, SMBIOSBIOSVersion, SMBIOSMajorVersion, SMBIOSMinorVersion, ReleaseDate FROM Win32_BIOS",
    )?;
    Ok(rows.into_iter().next())
}

#[cfg(windows)]
fn smbios_version_string(b: &BiosRow) -> Option<String> {
    match (b.smbios_major_version, b.smbios_minor_version) {
        (Some(major), Some(minor)) => Some(format!("{major}.{minor}")),
        _ => None,
    }
}

#[cfg(windows)]
fn read_firmware_type() -> FirmwareType {
    let mut value = SystemInformation::FIRMWARE_TYPE(0);
    let result = unsafe { SystemInformation::GetFirmwareType(&mut value) };
    if result.is_err() {
        return FirmwareType::Unknown;
    }
    match value.0 {
        1 => FirmwareType::Bios,
        2 => FirmwareType::Uefi,
        _ => FirmwareType::Unknown,
    }
}

/// TPM: presença e versão vêm do TBS (`Tbsi_GetDeviceInfo`), que responde
/// para usuário comum. `Win32_Tpm` dá o estado de habilitação e a versão
/// detalhada, mas exige elevação; sem admin esses campos ficam como
/// desconhecidos em vez de "ausente".
#[cfg(windows)]
fn read_security() -> SecurityInfo {
    let secure_boot = read_secure_boot().unwrap_or_else(|err| {
        tracing::debug!(?err, "Secure Boot indisponível");
        None
    });

    let tbs_version = read_tpm_version_via_tbs();

    let tpm = read_tpm().unwrap_or_else(|err| {
        tracing::debug!(?err, "Win32_Tpm indisponível (exige admin)");
        None
    });

    SecurityInfo {
        secure_boot,
        tpm_present: tbs_version.is_some() || tpm.is_some(),
        tpm_enabled: tpm.as_ref().and_then(|t| t.is_enabled_initial_value),
        tpm_spec_version: tpm
            .as_ref()
            .and_then(|t| t.spec_version.clone())
            .or(tbs_version),
    }
}

#[cfg(windows)]
fn read_tpm_version_via_tbs() -> Option<String> {
    use windows::Win32::System::TpmBaseServices::{Tbsi_GetDeviceInfo, TPM_DEVICE_INFO};

    let mut info = TPM_DEVICE_INFO::default();
    let result = unsafe {
        Tbsi_GetDeviceInfo(
            std::mem::size_of::<TPM_DEVICE_INFO>() as u32,
            (&mut info as *mut TPM_DEVICE_INFO).cast(),
        )
    };
    if result != 0 {
        tracing::debug!(code = format!("{result:#x}"), "Tbsi_GetDeviceInfo falhou");
        return None;
    }
    tpm_version_label(info.tpmVersion)
}

/// `TPM_DEVICE_INFO.tpmVersion`: 1 = TPM 1.2, 2 = TPM 2.0.
#[cfg(windows)]
fn tpm_version_label(tpm_version: u32) -> Option<String> {
    match tpm_version {
        1 => Some("1.2".to_string()),
        2 => Some("2.0".to_string()),
        _ => None,
    }
}

#[cfg(windows)]
fn read_secure_boot() -> Result<Option<bool>, InspectreError> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let key = hklm
        .open_subkey(r"SYSTEM\CurrentControlSet\Control\SecureBoot\State")
        .map_err(|e| InspectreError::Internal(e.to_string()))?;
    let value: u32 = key
        .get_value("UEFISecureBootEnabled")
        .map_err(|e| InspectreError::Internal(e.to_string()))?;
    Ok(Some(value == 1))
}

#[cfg(windows)]
#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct TpmRow {
    is_enabled_initial_value: Option<bool>,
    spec_version: Option<String>,
}

#[cfg(windows)]
fn read_tpm() -> Result<Option<TpmRow>, InspectreError> {
    let con = WMIConnection::with_namespace_path("ROOT\\CIMV2\\Security\\MicrosoftTpm")?;
    let rows: Vec<TpmRow> =
        con.raw_query("SELECT IsEnabled_InitialValue, SpecVersion FROM Win32_Tpm")?;
    Ok(rows.into_iter().next())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn versao_do_tpm_pelo_tbs() {
        assert_eq!(tpm_version_label(1).as_deref(), Some("1.2"));
        assert_eq!(tpm_version_label(2).as_deref(), Some("2.0"));
        assert_eq!(tpm_version_label(0), None);
        assert_eq!(tpm_version_label(9), None);
    }

    #[test]
    #[ignore = "lê o hardware da máquina; rode com --ignored --nocapture"]
    fn snapshot_do_hardware_real() {
        let info = read_snapshot().expect("snapshot");
        println!("{info:#?}");
    }
}
