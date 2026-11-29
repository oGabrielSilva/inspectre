//! CPU no Linux, sem root: `/proc/cpuinfo`, caches e cpufreq em
//! `/sys/devices/system/cpu` e temperatura pelo hwmon (`k10temp`, `zenpower`,
//! `coretemp`; `cpu_thermal` em ARM).
//!
//! No x86 a identificação, as instruções e os caches vêm do CPUID; os
//! parsers do `/proc/cpuinfo` e dos caches em sysfs servem às outras
//! arquiteturas (ARM64).
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use super::types::{CacheInfo, CacheLevel};
use crate::probes::sysfs::{join, numbered_entries, read_trimmed, read_u64};

/// O que o `/proc/cpuinfo` diz da CPU.
#[cfg_attr(any(target_arch = "x86", target_arch = "x86_64"), allow(dead_code))]
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ProcCpu {
    pub vendor: Option<String>,
    pub model_name: Option<String>,
    pub family: Option<u8>,
    pub model: Option<u8>,
    pub stepping: Option<u8>,
    pub flags: Vec<String>,
    pub logical: u16,
    pub physical_cores: Option<u16>,
}

/// Lê o primeiro bloco para identificação e todos para contar processadores
/// lógicos e núcleos físicos (`cpu cores` x pacotes distintos). Em ARM não há
/// `vendor_id`; o fabricante vem do `CPU implementer`.
#[cfg_attr(any(target_arch = "x86", target_arch = "x86_64"), allow(dead_code))]
pub fn parse_cpuinfo(text: &str) -> ProcCpu {
    let mut cpu = ProcCpu::default();
    let mut packages = HashSet::new();
    let mut cores_per_package: Option<u16> = None;

    for block in text.split("\n\n").filter(|b| b.contains("processor")) {
        cpu.logical += 1;
        let first = cpu.logical == 1;
        for line in block.lines() {
            let Some((key, value)) = line.split_once(':') else {
                continue;
            };
            let (key, value) = (key.trim(), value.trim());
            match key {
                "physical id" => {
                    packages.insert(value.to_string());
                }
                "cpu cores" => cores_per_package = value.parse().ok(),
                _ if !first => {}
                "vendor_id" => cpu.vendor = Some(value.to_string()),
                "CPU implementer" if cpu.vendor.is_none() => {
                    cpu.vendor = arm_implementer(value).map(String::from);
                }
                "model name" => cpu.model_name = Some(value.to_string()).filter(|v| !v.is_empty()),
                "cpu family" => cpu.family = value.parse().ok(),
                "model" => cpu.model = value.parse().ok(),
                "stepping" => cpu.stepping = value.parse().ok(),
                "flags" | "Features" => {
                    cpu.flags = value.split_whitespace().map(String::from).collect();
                }
                _ => {}
            }
        }
    }

    cpu.physical_cores = cores_per_package.map(|c| c * packages.len().max(1) as u16);
    cpu
}

#[cfg_attr(any(target_arch = "x86", target_arch = "x86_64"), allow(dead_code))]
fn arm_implementer(code: &str) -> Option<&'static str> {
    let code = crate::probes::sysfs::parse_hex(code)?;
    Some(match code {
        0x41 => "ARM",
        0x42 => "Broadcom",
        0x43 => "Cavium",
        0x48 => "HiSilicon",
        0x4E => "NVIDIA",
        0x51 => "Qualcomm",
        0x53 => "Samsung",
        0x61 => "Apple",
        0x6D => "Microsoft",
        0xC0 => "Ampere",
        _ => return None,
    })
}

/// Mesma lista e ordem que o caminho por CPUID usa no x86, mais as extensões
/// de ARM64 do `Features`.
#[cfg_attr(any(target_arch = "x86", target_arch = "x86_64"), allow(dead_code))]
pub fn instruction_sets_from_flags(flags: &[String]) -> Vec<String> {
    const MAP: [(&str, &str); 25] = [
        ("mmx", "MMX"),
        ("sse", "SSE"),
        ("sse2", "SSE2"),
        ("pni", "SSE3"),
        ("ssse3", "SSSE3"),
        ("sse4_1", "SSE4.1"),
        ("sse4_2", "SSE4.2"),
        ("avx", "AVX"),
        ("aes", "AES-NI"),
        ("fma", "FMA3"),
        ("avx2", "AVX2"),
        ("avx512f", "AVX-512F"),
        ("bmi1", "BMI1"),
        ("bmi2", "BMI2"),
        ("sha_ni", "SHA"),
        ("lm", "x86-64"),
        ("asimd", "NEON"),
        ("pmull", "PMULL"),
        ("sha1", "SHA1"),
        ("sha2", "SHA2"),
        ("crc32", "CRC32"),
        ("atomics", "LSE"),
        ("sve", "SVE"),
        ("sve2", "SVE2"),
        ("sme", "SME"),
    ];
    let present: HashSet<&str> = flags.iter().map(String::as_str).collect();
    let is_arm = present.contains("asimd") || present.contains("fp");

    MAP.iter()
        .filter(|(flag, _)| present.contains(flag))
        .map(|(flag, label)| {
            // `aes` é AES-NI no x86 e a extensão AES em ARM.
            if *flag == "aes" && is_arm {
                "AES".to_string()
            } else {
                label.to_string()
            }
        })
        .collect()
}

/// Caches do `cpu0` em `/sys/devices/system/cpu/cpu0/cache/index*`.
#[cfg_attr(any(target_arch = "x86", target_arch = "x86_64"), allow(dead_code))]
pub fn read_cache(root: &Path) -> CacheInfo {
    let mut info = CacheInfo {
        l1_data: None,
        l1_inst: None,
        l2: None,
        l3: None,
    };
    let dir = join(root, "sys/devices/system/cpu/cpu0/cache");
    for (_, index) in numbered_entries(&dir, "index") {
        let Some(level) = read_u64(&index.join("level")) else {
            continue;
        };
        let kind = read_trimmed(&index.join("type")).unwrap_or_default();
        let Some(size_kb) = read_trimmed(&index.join("size")).and_then(|s| parse_size_kb(&s))
        else {
            continue;
        };
        let entry = CacheLevel {
            size_kb,
            ways: read_u64(&index.join("ways_of_associativity")).unwrap_or(0) as u32,
            line_size: read_u64(&index.join("coherency_line_size")).unwrap_or(0) as u32,
            sets: read_u64(&index.join("number_of_sets")).unwrap_or(0) as u32,
        };
        match (level, kind.as_str()) {
            (1, "Data") => info.l1_data = Some(entry),
            (1, "Instruction") => info.l1_inst = Some(entry),
            (2, _) => info.l2 = Some(entry),
            (3, _) => info.l3 = Some(entry),
            _ => {}
        }
    }
    info
}

/// `32K`, `1024K`, `16M`.
#[cfg_attr(any(target_arch = "x86", target_arch = "x86_64"), allow(dead_code))]
fn parse_size_kb(raw: &str) -> Option<u32> {
    let raw = raw.trim();
    if let Some(kb) = raw.strip_suffix('K') {
        kb.parse().ok()
    } else if let Some(mb) = raw.strip_suffix('M') {
        mb.parse::<u32>().ok().map(|m| m * 1024)
    } else {
        raw.parse::<u32>().ok().map(|b| b / 1024)
    }
}

fn cpu_dirs(root: &Path) -> Vec<(u32, PathBuf)> {
    numbered_entries(&join(root, "sys/devices/system/cpu"), "cpu")
}

/// Clock atual de cada processador lógico pelo `scaling_cur_freq` (kHz), na
/// ordem do id. Vazio quando o kernel não tem cpufreq (VMs, WSL).
pub fn per_core_mhz(root: &Path) -> Vec<u32> {
    cpu_dirs(root)
        .iter()
        .filter_map(|(_, dir)| read_u64(&dir.join("cpufreq/scaling_cur_freq")))
        .map(|khz| (khz / 1000) as u32)
        .collect()
}

/// Clock base (`base_frequency`, só no `intel_pstate`) e máximo
/// (`cpuinfo_max_freq`, já com o boost), em MHz. Pega o maior entre todas as
/// CPUs: nos híbridos da Intel e com o `amd-pstate`, os núcleos preferidos
/// sobem mais que o `cpu0`.
pub fn clock_limits(root: &Path) -> (Option<u32>, Option<u32>) {
    let cpus = cpu_dirs(root);
    let max_of = |name: &str| {
        cpus.iter()
            .filter_map(|(_, dir)| read_u64(&dir.join("cpufreq").join(name)))
            .max()
            .map(|khz| (khz / 1000) as u32)
    };
    (max_of("base_frequency"), max_of("cpuinfo_max_freq"))
}

/// Chips do hwmon que medem a CPU, em ordem de preferência, com o rótulo do
/// sensor preferido (`None` = `temp1`).
const CPU_CHIPS: [(&str, &[&str]); 5] = [
    // O k10temp só expõe o Tdie quando o Tctl tem offset (Zen1/Zen+ X e
    // Threadripper, de +10 a +27 °C); nesse caso o Tdie é a temperatura real.
    ("k10temp", &["Tdie", "Tctl"]),
    ("zenpower", &["Tdie", "Tctl"]),
    ("coretemp", &["Package id 0"]),
    ("cpu_thermal", &[]),
    ("soc_thermal", &[]),
];

/// Arquivo `tempN_input` do sensor de CPU. O sampler guarda o caminho e lê só
/// esse arquivo a cada tick.
pub fn find_temperature_input(root: &Path) -> Option<PathBuf> {
    let chips: Vec<(String, PathBuf)> = numbered_entries(&join(root, "sys/class/hwmon"), "hwmon")
        .into_iter()
        .filter_map(|(_, dir)| Some((read_trimmed(&dir.join("name"))?, dir)))
        .collect();

    CPU_CHIPS.iter().find_map(|(chip, labels)| {
        let (_, dir) = chips.iter().find(|(name, _)| name == chip)?;
        labels
            .iter()
            .find_map(|label| input_with_label(dir, label))
            .or_else(|| Some(dir.join("temp1_input")).filter(|p| p.is_file()))
    })
}

fn input_with_label(dir: &Path, label: &str) -> Option<PathBuf> {
    fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("temp") && n.ends_with("_label"))
        })
        .find(|p| read_trimmed(p).as_deref() == Some(label))
        .and_then(|p| {
            let name = p.file_name()?.to_str()?.replace("_label", "_input");
            Some(p.with_file_name(name)).filter(|i| i.is_file())
        })
}

/// hwmon escreve milésimos de grau Celsius.
pub fn read_temperature(input: &Path) -> Option<f32> {
    read_trimmed(input)?
        .parse::<i64>()
        .ok()
        .map(|milli| milli as f32 / 1000.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probes::sysfs::{fixture, join};

    fn wsl_cpuinfo() -> String {
        std::fs::read_to_string(join(&fixture("wsl2-ryzen-8700g"), "proc/cpuinfo"))
            .expect("fixture")
    }

    #[test]
    fn cpuinfo_real_do_ryzen_no_wsl2() {
        let cpu = parse_cpuinfo(&wsl_cpuinfo());
        assert_eq!(cpu.vendor.as_deref(), Some("AuthenticAMD"));
        assert_eq!(
            cpu.model_name.as_deref(),
            Some("AMD Ryzen 7 8700G w/ Radeon 780M Graphics")
        );
        assert_eq!(cpu.family, Some(25));
        assert_eq!(cpu.model, Some(117));
        assert_eq!(cpu.stepping, Some(2));
        assert_eq!(cpu.logical, 2, "a fixture guarda dois processadores");
        assert_eq!(cpu.physical_cores, Some(8));
        assert!(cpu.flags.iter().any(|f| f == "avx512f"));
    }

    #[test]
    fn instrucoes_x86_pelos_flags() {
        let cpu = parse_cpuinfo(&wsl_cpuinfo());
        assert_eq!(
            instruction_sets_from_flags(&cpu.flags),
            [
                "MMX", "SSE", "SSE2", "SSE3", "SSSE3", "SSE4.1", "SSE4.2", "AVX", "AES-NI", "FMA3",
                "AVX2", "AVX-512F", "BMI1", "BMI2", "SHA", "x86-64",
            ]
        );
    }

    #[test]
    fn cpuinfo_de_arm64() {
        let text = "processor\t: 0\nBogoMIPS\t: 108.00\n\
                    Features\t: fp asimd evtstrm aes pmull sha1 sha2 crc32 atomics sve sve2\n\
                    CPU implementer\t: 0x41\nCPU architecture: 8\nCPU variant\t: 0x0\n\
                    CPU part\t: 0xd40\nCPU revision\t: 1\n\n\
                    processor\t: 1\nFeatures\t: fp asimd\nCPU implementer\t: 0x41\n\n";
        let cpu = parse_cpuinfo(text);
        assert_eq!(cpu.logical, 2);
        assert_eq!(cpu.vendor.as_deref(), Some("ARM"));
        assert_eq!(cpu.model_name, None);
        assert_eq!(cpu.physical_cores, None);
        assert_eq!(
            instruction_sets_from_flags(&cpu.flags),
            ["AES", "NEON", "PMULL", "SHA1", "SHA2", "CRC32", "LSE", "SVE", "SVE2"]
        );
    }

    #[test]
    fn caches_reais_do_wsl2() {
        let cache = read_cache(&fixture("wsl2-ryzen-8700g"));
        let l1d = cache.l1_data.expect("L1d");
        assert_eq!(
            (l1d.size_kb, l1d.ways, l1d.line_size, l1d.sets),
            (32, 8, 64, 64)
        );
        let l1i = cache.l1_inst.expect("L1i");
        assert_eq!(l1i.size_kb, 32);
        let l2 = cache.l2.expect("L2");
        assert_eq!((l2.size_kb, l2.ways, l2.sets), (1024, 8, 2048));
        let l3 = cache.l3.expect("L3");
        assert_eq!((l3.size_kb, l3.ways, l3.sets), (16384, 16, 16384));
    }

    #[test]
    fn clock_por_nucleo_pelo_cpufreq() {
        assert_eq!(
            per_core_mhz(&fixture("amd-desktop")),
            vec![4198, 3600, 1745, 5099, 400]
        );
        assert!(per_core_mhz(&fixture("wsl2-ryzen-8700g")).is_empty());
    }

    #[test]
    fn clock_base_e_maximo() {
        assert_eq!(
            clock_limits(&fixture("intel-desktop")),
            (Some(3500), Some(5800)),
            "o núcleo preferido (cpu2) tem o maior clock máximo"
        );
        assert_eq!(clock_limits(&fixture("amd-desktop")), (None, Some(5180)));
        assert_eq!(clock_limits(&fixture("wsl2-ryzen-8700g")), (None, None));
    }

    #[test]
    fn temperatura_tctl_do_k10temp() {
        let input = find_temperature_input(&fixture("amd-desktop")).expect("k10temp");
        assert!(input.ends_with("hwmon1/temp1_input"));
        assert_eq!(read_temperature(&input), Some(47.75));
    }

    #[test]
    fn temperatura_do_pacote_no_coretemp() {
        let input = find_temperature_input(&fixture("intel-desktop")).expect("coretemp");
        assert_eq!(read_temperature(&input), Some(52.0));
    }

    #[test]
    fn tdie_antes_do_tctl_com_offset() {
        // Zen1/Zen+ X e Threadripper: Tctl = Tdie + offset, e só aí o kernel expõe o Tdie.
        let input = find_temperature_input(&fixture("amd-zen1-x")).expect("k10temp");
        assert_eq!(read_temperature(&input), Some(57.125));
    }

    #[test]
    fn sem_hwmon_sem_temperatura() {
        assert_eq!(find_temperature_input(&fixture("wsl2-ryzen-8700g")), None);
    }
}
