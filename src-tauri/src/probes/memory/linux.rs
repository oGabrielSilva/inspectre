//! Memória no Linux. O total vem do `sysinfo`; os módulos vêm do SPD exposto
//! pelos drivers `ee1004` (DDR4) e `spd5118` (DDR5) em
//! `/sys/bus/i2c/drivers/<driver>/<barramento>-<endereço>/eeprom`.
//!
//! Os dois drivers criam o `eeprom` como 0444, então não exigem root quando
//! estão carregados e o dispositivo foi instanciado. Se o arquivo existir e
//! negar leitura, o status vira `NeedsRoot`.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

use std::fs;
use std::path::{Path, PathBuf};

use super::spd::parse_spd;
use super::types::{ChannelConfig, ChannelInfo, MemoryInfo, MemoryModule, SpdStatus};
use crate::probes::sysfs::{join, read_bytes, Access};

pub const SPD_DRIVERS: [&str; 2] = ["ee1004", "spd5118"];

pub fn read_memory(root: &Path, total_bytes: u64) -> MemoryInfo {
    let (modules, status) = read_spd_modules(root);
    let slots = modules.len() as u16;
    let ecc_supported = modules
        .iter()
        .any(|m| matches!((m.data_width, m.total_width), (Some(d), Some(t)) if t > d));

    MemoryInfo {
        total_bytes,
        max_supported_bytes: None,
        // Sem a SMBIOS (0400, só root) não dá para saber os slots vazios.
        slots_total: None,
        slots_populated: slots,
        ecc_supported,
        // O SPD dá a taxa máxima do módulo, não a configurada pelo firmware.
        dram_frequency_mhz: None,
        channels: ChannelInfo {
            configuration: ChannelConfig::Unknown,
            detected: 0,
        },
        modules,
        spd_status: Some(status),
    }
}

/// Dispositivo I2C do SPD: `<barramento>-<endereço de 4 dígitos hex>`, como `1-0051`.
fn spd_address(name: &str) -> Option<(u32, u16)> {
    let (bus, addr) = name.split_once('-')?;
    if addr.len() != 4 {
        return None;
    }
    Some((bus.parse().ok()?, u16::from_str_radix(addr, 16).ok()?))
}

fn read_spd_modules(root: &Path) -> (Vec<MemoryModule>, SpdStatus) {
    let mut drivers_loaded = false;
    let mut devices: Vec<(u32, u16, PathBuf)> = Vec::new();
    for driver in SPD_DRIVERS {
        let dir = join(root, &format!("sys/bus/i2c/drivers/{driver}"));
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        drivers_loaded = true;
        devices.extend(entries.filter_map(Result::ok).filter_map(|entry| {
            let (bus, addr) = spd_address(entry.file_name().to_str()?)?;
            Some((bus, addr, entry.path()))
        }));
    }
    devices.sort_by_key(|(bus, addr, _)| (*bus, *addr));

    let multiple_buses = devices.windows(2).any(|pair| pair[0].0 != pair[1].0);
    let mut modules = Vec::new();
    let mut denied = 0;
    for (bus, addr, dir) in &devices {
        match read_bytes(&dir.join("eeprom")) {
            Access::Ok(bytes) => match parse_spd(&bytes) {
                Some(spd) => modules.push(MemoryModule {
                    slot: slot_label(*bus, *addr, multiple_buses),
                    bank: Some(format!("I2C {bus}-{addr:04x}")),
                    size_bytes: spd.size_bytes,
                    memory_type: Some(spd.memory_type.to_string()),
                    form_factor: spd.form_factor.map(String::from),
                    speed_mhz: spd.speed_mts,
                    configured_speed_mhz: None,
                    manufacturer: spd.manufacturer,
                    part_number: spd.part_number,
                    serial: spd.serial,
                    data_width: spd.data_width,
                    total_width: spd.total_width,
                    voltage_v: spd.voltage_v,
                    rank: None,
                    min_voltage_v: None,
                    max_voltage_v: None,
                }),
                None => tracing::debug!(?dir, "SPD com tipo de memória não suportado"),
            },
            Access::Denied => denied += 1,
            Access::Missing => tracing::debug!(?dir, "dispositivo SPD sem eeprom"),
        }
    }

    let status = spd_status(drivers_loaded, modules.len(), denied);
    (modules, status)
}

/// SPDs ficam de 0x50 a 0x57, um por slot. Com mais de um segmento SMBus o
/// mesmo endereço se repete, então o barramento entra no rótulo.
fn slot_label(bus: u32, addr: u16, multiple_buses: bool) -> String {
    let slot = addr.saturating_sub(0x50) + 1;
    if multiple_buses {
        format!("Slot #{slot} (I2C {bus})")
    } else {
        format!("Slot #{slot}")
    }
}

/// Status a partir do que foi encontrado. Ler um EEPROM basta para `Read`.
fn spd_status(drivers_loaded: bool, read: usize, denied: usize) -> SpdStatus {
    if read > 0 {
        SpdStatus::Read
    } else if denied > 0 {
        SpdStatus::NeedsRoot
    } else if !drivers_loaded {
        SpdStatus::ModuleMissing
    } else {
        SpdStatus::NoDevices
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::*;
    use crate::probes::memory::spd::tests::{ddr4_udimm_corsair, ddr5_udimm_kingston};
    use crate::probes::sysfs::fixture;

    const GIB: u64 = 1024 * 1024 * 1024;

    /// Raiz temporária com dispositivos SPD. O EEPROM é binário, por isso é
    /// gerado no teste em vez de ficar na fixture.
    fn temp_root(name: &str, devices: &[(&str, &str, Vec<u8>)]) -> PathBuf {
        let root = std::env::temp_dir().join(format!("inspectre-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for driver in SPD_DRIVERS {
            fs::create_dir_all(root.join("sys/bus/i2c/drivers").join(driver)).unwrap();
        }
        for (driver, device, eeprom) in devices {
            let dir = root.join("sys/bus/i2c/drivers").join(driver).join(device);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("eeprom"), eeprom).unwrap();
        }
        root
    }

    #[test]
    fn dois_pentes_ddr5_lidos_pelo_spd5118() {
        let root = temp_root(
            "spd-ddr5",
            &[
                ("spd5118", "1-0051", ddr5_udimm_kingston()),
                ("spd5118", "1-0053", ddr5_udimm_kingston()),
            ],
        );
        let info = read_memory(&root, 31 * GIB);
        fs::remove_dir_all(&root).ok();

        assert_eq!(info.spd_status, Some(SpdStatus::Read));
        assert_eq!(info.total_bytes, 31 * GIB);
        assert_eq!(info.slots_populated, 2);
        assert_eq!(
            info.slots_total, None,
            "sem SMBIOS os slots vazios são desconhecidos"
        );
        assert!(!info.ecc_supported);
        assert_eq!(info.modules.len(), 2);
        let first = &info.modules[0];
        assert_eq!(first.slot, "Slot #2");
        assert_eq!(first.bank.as_deref(), Some("I2C 1-0051"));
        assert_eq!(first.memory_type.as_deref(), Some("DDR5"));
        assert_eq!(first.size_bytes, 16 * GIB);
        assert_eq!(first.speed_mhz, Some(4800));
        assert_eq!(first.configured_speed_mhz, None);
        assert_eq!(first.manufacturer.as_deref(), Some("Kingston"));
        assert_eq!(info.modules[1].slot, "Slot #4");
    }

    #[test]
    fn ddr4_pelo_ee1004_ignora_arquivos_do_driver() {
        let root = temp_root("spd-ddr4", &[("ee1004", "0-0050", ddr4_udimm_corsair())]);
        fs::write(root.join("sys/bus/i2c/drivers/ee1004/bind"), b"").unwrap();
        let info = read_memory(&root, 8 * GIB);
        fs::remove_dir_all(&root).ok();

        assert_eq!(info.spd_status, Some(SpdStatus::Read));
        assert_eq!(info.modules.len(), 1);
        assert_eq!(info.modules[0].slot, "Slot #1");
        assert_eq!(
            info.modules[0].part_number.as_deref(),
            Some("CMK16GX4M2B3200C16")
        );
    }

    #[test]
    fn varios_barramentos_entram_no_rotulo() {
        let root = temp_root(
            "spd-multibus",
            &[
                ("spd5118", "0-0050", ddr5_udimm_kingston()),
                ("spd5118", "1-0050", ddr5_udimm_kingston()),
            ],
        );
        let info = read_memory(&root, 31 * GIB);
        fs::remove_dir_all(&root).ok();
        let slots: Vec<&str> = info.modules.iter().map(|m| m.slot.as_str()).collect();
        assert_eq!(slots, ["Slot #1 (I2C 0)", "Slot #1 (I2C 1)"]);
    }

    #[test]
    fn driver_carregado_sem_dispositivos() {
        let info = read_memory(&fixture("amd-desktop"), 32 * GIB);
        assert_eq!(info.spd_status, Some(SpdStatus::NoDevices));
        assert!(info.modules.is_empty());
        assert_eq!(info.total_bytes, 32 * GIB);
    }

    #[test]
    fn sem_drivers_de_spd() {
        let info = read_memory(&fixture("wsl2-ryzen-8700g"), 16 * GIB);
        assert_eq!(info.spd_status, Some(SpdStatus::ModuleMissing));
    }

    #[test]
    fn status_pelo_que_foi_encontrado() {
        assert_eq!(spd_status(false, 0, 0), SpdStatus::ModuleMissing);
        assert_eq!(spd_status(true, 0, 0), SpdStatus::NoDevices);
        assert_eq!(spd_status(true, 0, 2), SpdStatus::NeedsRoot);
        assert_eq!(spd_status(true, 1, 1), SpdStatus::Read);
    }
}
