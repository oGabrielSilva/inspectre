mod clock;
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
mod codenames;
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
mod hybrid;
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
mod instructions;
mod linux;
mod types;

pub use types::{CacheInfo, CacheLevel, CpuInfo, CpuLiveTick};

use std::time::Instant;

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
use raw_cpuid::{native_cpuid::CpuIdReaderNative, CacheType, CpuId};
#[cfg(windows)]
use serde::Deserialize;
use sysinfo::{System, MINIMUM_CPU_UPDATE_INTERVAL};
#[cfg(windows)]
use wmi::WMIConnection;

use crate::error::InspectreError;

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
type NativeCpuId = CpuId<CpuIdReaderNative>;

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
pub fn read_snapshot() -> Result<CpuInfo, InspectreError> {
    let mut sys = System::new_all();
    sys.refresh_cpu_all();
    let threads = sys.cpus().len() as u16;
    let cores = System::physical_core_count()
        .map(|c| c as u16)
        .unwrap_or(threads);
    let name = sys
        .cpus()
        .first()
        .map(|c| c.brand().trim().to_string())
        .unwrap_or_else(|| "Desconhecido".to_string());
    let vendor = sys
        .cpus()
        .first()
        .map(|c| c.vendor_id().trim().to_string())
        .unwrap_or_else(|| "Desconhecido".to_string());

    #[allow(unused_mut)]
    let mut info = CpuInfo {
        name,
        vendor,
        codename: None,
        socket: None,
        process_nm: None,
        revision: None,
        family: 0,
        model: 0,
        stepping: 0,
        ext_family: 0,
        ext_model: 0,
        cores,
        threads,
        hybrid: None,
        hyperthreading: cores > 0 && cores < threads,
        virtualization_supported: false,
        base_clock_mhz: None,
        max_clock_mhz: None,
        bus_clock_mhz: None,
        current_clock_mhz: average_current_mhz(&sys),
        cache: CacheInfo {
            l1_data: None,
            l1_inst: None,
            l2: None,
            l3: None,
        },
        instruction_sets: Vec::new(),
        tdp_w: None,
        boot_time_sec: System::boot_time() as u32,
    };

    #[cfg(target_os = "linux")]
    {
        let root = std::path::Path::new(crate::probes::sysfs::SYSTEM_ROOT);
        let proc_cpu = std::fs::read_to_string(root.join("proc/cpuinfo"))
            .map(|text| linux::parse_cpuinfo(&text))
            .unwrap_or_default();
        if let Some(model_name) = proc_cpu.model_name {
            info.name = model_name;
        }
        if let Some(vendor) = proc_cpu.vendor {
            info.vendor = vendor;
        }
        info.instruction_sets = linux::instruction_sets_from_flags(&proc_cpu.flags);
        info.cache = linux::read_cache(root);
        apply_linux_clocks(&mut info, root);
    }

    Ok(info)
}

/// Clock base, máximo e atual pelo cpufreq. O atual é a média dos núcleos,
/// como no caminho do `sysinfo`.
#[cfg(target_os = "linux")]
fn apply_linux_clocks(info: &mut CpuInfo, root: &std::path::Path) {
    let (base, max) = linux::clock_limits(root);
    info.base_clock_mhz = base.or(info.base_clock_mhz);
    info.max_clock_mhz = max.or(info.max_clock_mhz);
    let per_core = linux::per_core_mhz(root);
    if !per_core.is_empty() {
        let total: u64 = per_core.iter().map(|m| *m as u64).sum();
        info.current_clock_mhz = Some((total / per_core.len() as u64) as u32);
    }
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub fn read_snapshot() -> Result<CpuInfo, InspectreError> {
    let cpuid: NativeCpuId = CpuId::new();

    let name = cpuid
        .get_processor_brand_string()
        .map(|b| b.as_str().trim().to_string())
        .unwrap_or_else(|| "Desconhecido".to_string());

    let vendor = cpuid
        .get_vendor_info()
        .map(|v| v.as_str().to_string())
        .unwrap_or_else(|| "Desconhecido".to_string());

    let (family, model, stepping, ext_family, ext_model) = cpuid
        .get_feature_info()
        .map(|f| {
            let display_family = if f.family_id() == 0x0F {
                f.family_id() + f.extended_family_id()
            } else {
                f.family_id()
            };
            let display_model = if f.family_id() == 0x06 || f.family_id() == 0x0F {
                (f.extended_model_id() << 4) | f.model_id()
            } else {
                f.model_id()
            };
            (
                display_family,
                display_model,
                f.stepping_id(),
                f.extended_family_id(),
                f.extended_model_id(),
            )
        })
        .unwrap_or((0, 0, 0, 0, 0));

    let virtualization_supported = cpuid
        .get_feature_info()
        .map(|f| f.has_vmx())
        .unwrap_or(false)
        || cpuid
            .get_extended_processor_and_feature_identifiers()
            .map(|e| e.has_svm())
            .unwrap_or(false);

    let codename_info = codenames::lookup(&vendor, family, model, stepping);
    let codename = codename_info.map(|c| c.name.to_string());
    let process_nm = codename_info.and_then(|c| c.process_nm);
    let revision = build_revision(family, model, stepping);

    let instruction_sets = instructions::collect(&cpuid);
    let cache = read_cache_info(&cpuid);

    let mut sys = System::new_all();
    sys.refresh_cpu_all();
    let threads = sys.cpus().len() as u16;
    let cores = System::physical_core_count()
        .map(|c| c as u16)
        .unwrap_or(threads);
    let hyperthreading = cores > 0 && cores < threads;
    let hybrid = hybrid::read(threads, cores);
    let boot_time_sec = System::boot_time() as u32;

    #[cfg(windows)]
    let (base_clock_mhz, max_clock_mhz, bus_clock_mhz, socket) = read_processor_via_wmi()
        .unwrap_or_else(|err| {
            tracing::warn!(?err, "Win32_Processor indisponível");
            None
        })
        .map(|p| {
            (
                p.current_clock_speed,
                p.max_clock_speed,
                p.ext_clock,
                p.socket_designation,
            )
        })
        .unwrap_or((None, None, None, None));
    #[cfg(not(windows))]
    let (base_clock_mhz, max_clock_mhz, bus_clock_mhz, socket): (
        Option<u32>,
        Option<u32>,
        Option<u32>,
        Option<String>,
    ) = (None, None, None, None);

    let current_clock_mhz = average_current_mhz(&sys);

    #[allow(unused_mut)]
    let mut info = CpuInfo {
        name,
        vendor,
        codename,
        socket,
        process_nm,
        revision,
        family,
        model,
        stepping,
        ext_family,
        ext_model,
        cores,
        threads,
        hybrid,
        hyperthreading,
        virtualization_supported,
        base_clock_mhz,
        max_clock_mhz,
        bus_clock_mhz,
        current_clock_mhz,
        cache,
        instruction_sets,
        tdp_w: None,
        boot_time_sec,
    };

    #[cfg(target_os = "linux")]
    apply_linux_clocks(
        &mut info,
        std::path::Path::new(crate::probes::sysfs::SYSTEM_ROOT),
    );

    Ok(info)
}

/// Ticks sem consultar a temperatura depois de uma falha. O sensor ACPI quase
/// nunca existe em desktop; consultar o WMI a cada segundo só gasta CPU.
#[cfg(windows)]
const TEMPERATURE_RETRY_TICKS: u32 = 30;

/// Amostrador da telemetria de CPU. Mantém o `System` entre ticks (o uso por
/// núcleo é a diferença entre duas leituras) e, no Windows, uma conexão WMI
/// para a temperatura. Vive numa única thread, por isso a conexão COM pode
/// ser reaproveitada.
pub struct CpuSampler {
    sys: System,
    last_refresh: Instant,
    bus_mhz: Option<u32>,
    #[cfg(windows)]
    performance: Option<clock::ProcessorPerformance>,
    #[cfg(windows)]
    thermal: Option<WMIConnection>,
    #[cfg(windows)]
    temperature_backoff: u32,
    /// `tempN_input` do hwmon da CPU, achado uma vez na criação.
    #[cfg(target_os = "linux")]
    temperature_input: Option<std::path::PathBuf>,
}

impl Default for CpuSampler {
    fn default() -> Self {
        Self::new()
    }
}

impl CpuSampler {
    pub fn new() -> Self {
        let mut sys = System::new();
        sys.refresh_cpu_all();
        Self {
            sys,
            last_refresh: Instant::now(),
            bus_mhz: read_bus_mhz(),
            #[cfg(windows)]
            performance: clock::ProcessorPerformance::open(),
            #[cfg(windows)]
            thermal: None,
            #[cfg(windows)]
            temperature_backoff: 0,
            #[cfg(target_os = "linux")]
            temperature_input: linux::find_temperature_input(std::path::Path::new(
                crate::probes::sysfs::SYSTEM_ROOT,
            )),
        }
    }

    pub fn tick(&mut self) -> CpuLiveTick {
        let since = self.last_refresh.elapsed();
        if since < MINIMUM_CPU_UPDATE_INTERVAL {
            std::thread::sleep(MINIMUM_CPU_UPDATE_INTERVAL - since);
        }
        self.sys.refresh_cpu_all();
        self.last_refresh = Instant::now();

        let effective = self.effective_per_core();
        let cpus = self.sys.cpus();
        let usage_per_core: Vec<f32> = cpus.iter().map(|c| c.cpu_usage()).collect();
        let sysinfo_mhz: Vec<u32> = cpus.iter().map(|c| c.frequency() as u32).collect();
        // Windows: PDH (efetivo, com turbo). Linux: cpufreq por núcleo.
        // Nos dois casos, só vale se cobrir todos os processadores lógicos.
        let (mhz_per_core, effective_clock) = match effective {
            Some(per_core) if per_core.len() == cpus.len() => (per_core, true),
            _ => (cpufreq_or(sysinfo_mhz), false),
        };

        let mhz_avg = clock::average_mhz(&mhz_per_core);
        let multiplier = clock::derive_multiplier(mhz_per_core.iter().max().copied(), self.bus_mhz);
        let usage_avg = if usage_per_core.is_empty() {
            0.0
        } else {
            usage_per_core.iter().sum::<f32>() / usage_per_core.len() as f32
        };

        CpuLiveTick {
            mhz_avg,
            mhz_per_core,
            usage_avg,
            usage_per_core,
            temperature_c: self.temperature(),
            multiplier,
            effective_clock,
        }
    }

    #[cfg(windows)]
    fn effective_per_core(&mut self) -> Option<Vec<u32>> {
        self.performance.as_mut()?.sample()
    }

    #[cfg(not(windows))]
    fn effective_per_core(&mut self) -> Option<Vec<u32>> {
        None
    }

    #[cfg(windows)]
    fn temperature(&mut self) -> Option<f32> {
        if self.temperature_backoff > 0 {
            self.temperature_backoff -= 1;
            return None;
        }
        if self.thermal.is_none() {
            self.thermal = WMIConnection::with_namespace_path(r"root\WMI")
                .map_err(|err| tracing::debug!(?err, r"namespace root\WMI indisponível"))
                .ok();
        }
        let result = match self.thermal.as_ref() {
            Some(con) => read_temperature_via_wmi(con),
            None => Err(InspectreError::SensorUnavailable {
                sensor: r"root\WMI".into(),
            }),
        };
        match result {
            Ok(t) => Some(t),
            Err(err) => {
                tracing::debug!(?err, "temperatura ACPI indisponível");
                self.temperature_backoff = TEMPERATURE_RETRY_TICKS;
                None
            }
        }
    }

    #[cfg(target_os = "linux")]
    fn temperature(&mut self) -> Option<f32> {
        self.temperature_input
            .as_deref()
            .and_then(linux::read_temperature)
    }

    #[cfg(not(any(windows, target_os = "linux")))]
    fn temperature(&mut self) -> Option<f32> {
        None
    }
}

/// cpufreq por núcleo no Linux, quando cobre todos os processadores lógicos
/// (CPUs offline ficam fora do sysinfo); senão, o valor do sysinfo.
#[cfg(target_os = "linux")]
fn cpufreq_or(fallback: Vec<u32>) -> Vec<u32> {
    let cpufreq = linux::per_core_mhz(std::path::Path::new(crate::probes::sysfs::SYSTEM_ROOT));
    if !cpufreq.is_empty() && cpufreq.len() == fallback.len() {
        cpufreq
    } else {
        fallback
    }
}

#[cfg(not(target_os = "linux"))]
fn cpufreq_or(fallback: Vec<u32>) -> Vec<u32> {
    fallback
}

fn average_current_mhz(sys: &System) -> Option<u32> {
    let per_core: Vec<u32> = sys.cpus().iter().map(|c| c.frequency() as u32).collect();
    clock::average_mhz(&per_core)
}

/// BCLK informado pelo WMI (`ExtClock`). O multiplicador cai para 100 MHz
/// quando não há leitura.
#[cfg(all(windows, any(target_arch = "x86", target_arch = "x86_64")))]
fn read_bus_mhz() -> Option<u32> {
    read_processor_via_wmi()
        .map_err(|err| tracing::debug!(?err, "ExtClock indisponível"))
        .ok()
        .flatten()
        .and_then(|p| p.ext_clock)
}

#[cfg(not(all(windows, any(target_arch = "x86", target_arch = "x86_64"))))]
fn read_bus_mhz() -> Option<u32> {
    None
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn build_revision(family: u8, model: u8, stepping: u8) -> Option<String> {
    if family == 0 && model == 0 && stepping == 0 {
        return None;
    }
    Some(format!(
        "Family {family:X}h, Model {model:X}h, Stepping {stepping:X}h"
    ))
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn read_cache_info(cpuid: &NativeCpuId) -> CacheInfo {
    let mut info = CacheInfo {
        l1_data: None,
        l1_inst: None,
        l2: None,
        l3: None,
    };

    if let Some(params) = cpuid.get_cache_parameters() {
        for param in params {
            let ways = param.associativity() as u32;
            let line_size = param.coherency_line_size() as u32;
            let sets = param.sets() as u32;
            let partitions = param.physical_line_partitions() as u32;
            let size_bytes =
                (ways as u64) * (partitions as u64) * (line_size as u64) * (sets as u64);
            let level = CacheLevel {
                size_kb: (size_bytes / 1024) as u32,
                ways,
                line_size,
                sets,
            };

            match (param.level(), param.cache_type()) {
                (1, CacheType::Data) => info.l1_data = Some(level),
                (1, CacheType::Instruction) => info.l1_inst = Some(level),
                (2, _) => info.l2 = Some(level),
                (3, _) => info.l3 = Some(level),
                _ => {}
            }
        }
    }

    info
}

#[cfg(all(windows, any(target_arch = "x86", target_arch = "x86_64")))]
#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Win32Processor {
    current_clock_speed: Option<u32>,
    max_clock_speed: Option<u32>,
    ext_clock: Option<u32>,
    socket_designation: Option<String>,
}

#[cfg(all(windows, any(target_arch = "x86", target_arch = "x86_64")))]
fn read_processor_via_wmi() -> Result<Option<Win32Processor>, InspectreError> {
    let con = WMIConnection::new()?;
    let rows: Vec<Win32Processor> = con.raw_query(
        "SELECT CurrentClockSpeed, MaxClockSpeed, ExtClock, SocketDesignation FROM Win32_Processor",
    )?;
    Ok(rows.into_iter().next())
}

#[cfg(windows)]
#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct ThermalZoneTemperature {
    current_temperature: u32,
}

#[cfg(windows)]
fn read_temperature_via_wmi(con: &WMIConnection) -> Result<f32, InspectreError> {
    let rows: Vec<ThermalZoneTemperature> =
        con.raw_query("SELECT CurrentTemperature FROM MSAcpi_ThermalZoneTemperature")?;
    rows.into_iter()
        .next()
        .map(|r| (r.current_temperature as f32 - 2731.5) / 10.0)
        .ok_or_else(|| InspectreError::SensorUnavailable {
            sensor: "MSAcpi_ThermalZoneTemperature".into(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sampler_reaproveitado_gera_ticks_coerentes() {
        let mut sampler = CpuSampler::new();
        for _ in 0..2 {
            let tick = sampler.tick();
            assert!(!tick.usage_per_core.is_empty());
            assert_eq!(tick.usage_per_core.len(), tick.mhz_per_core.len());
            assert!((0.0..=100.0).contains(&tick.usage_avg));
        }
    }

    #[cfg(windows)]
    #[test]
    fn sampler_no_windows_usa_clock_efetivo_e_deriva_multiplicador() {
        let mut sampler = CpuSampler::new();
        let tick = sampler.tick();
        assert!(tick.effective_clock, "PDH deveria responder sem admin");
        // Multiplicador do núcleo mais rápido: num híbrido a média misturaria
        // núcleos P e E e não corresponderia a nenhum deles.
        let mhz = *tick.mhz_per_core.iter().max().expect("clock por núcleo") as f32;
        let multiplier = tick.multiplier.expect("multiplicador");
        let bus = sampler.bus_mhz.unwrap_or(clock::DEFAULT_BUS_MHZ) as f32;
        assert!((multiplier * bus - mhz).abs() <= bus * 0.05 + 0.01);
    }

    #[test]
    #[ignore = "lê o hardware da máquina; rode com --ignored --nocapture"]
    fn snapshot_do_hardware_real() {
        let info = read_snapshot().expect("snapshot");
        println!("{info:#?}");
        let mut sampler = CpuSampler::new();
        println!("{:#?}", sampler.tick());
    }
}
