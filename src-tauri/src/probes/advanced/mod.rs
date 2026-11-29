//! Modo avançado: leituras de kernel via PawnIO, opcional e desligado por
//! padrão. Só leitura: nunca escreve em MSR nem no SMBus.
//!
//! Camadas:
//! - `driver`: traits do runtime/módulo e o `ReadOnlyModule`, único caminho
//!   até o driver, que só monta chamadas de leitura;
//! - `windows`: implementação real sobre o `PawnIOLib.dll` do usuário;
//! - `sensors`, `timings`, `spd_bus`: o que ler em cada plataforma;
//! - `intel`, `amd`, `spd`, `bclk`: decodificação pura dos valores crus.
//!
//! Cada seção abre o próprio módulo e devolve um `SectionIssue` quando falha.
//! Nenhuma falha do driver vira pânico ou erro do app inteiro.

// Fora do Windows x86/x64 só `status`/`read_snapshot` (que respondem
// "plataforma sem suporte") e os tipos são usados; o resto do módulo só é
// exercitado pelos testes, que rodam em todas as plataformas.
#![cfg_attr(
    not(all(windows, any(target_arch = "x86", target_arch = "x86_64"))),
    allow(dead_code)
)]

mod amd;
mod bclk;
mod blobs;
mod driver;
#[cfg(test)]
mod fake;
mod intel;
mod sensors;
pub mod settings;
mod spd;
mod spd_bus;
mod timings;
mod types;
#[cfg(windows)]
mod windows;

pub use types::{AdvancedAvailability, AdvancedSnapshot, AdvancedStatus};

use driver::{ModuleId, PawnRuntime};
use sensors::{CpuIdentity, CpuVendor};

use crate::error::InspectreError;

/// Fonte dos blobs assinados dos módulos.
pub trait Blobs {
    fn get(&self, module: ModuleId) -> Option<&[u8]>;
}

/// Lê as três seções com o runtime dado. Cada seção falha sozinha.
fn snapshot_with(
    runtime: &dyn PawnRuntime,
    blobs: &dyn Blobs,
    cpu: &CpuIdentity,
    tsc_mhz: f64,
) -> AdvancedSnapshot {
    AdvancedSnapshot {
        cpu: sensors::read_cpu(runtime, blobs, cpu, tsc_mhz),
        memory: timings::read_memory(runtime, blobs, cpu),
        spd: spd_bus::read_spd(runtime, blobs, cpu),
    }
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn cpu_identity() -> CpuIdentity {
    use raw_cpuid::CpuId;
    let cpuid = CpuId::new();
    let vendor = match cpuid.get_vendor_info().as_ref().map(|v| v.as_str()) {
        Some("GenuineIntel") => CpuVendor::Intel,
        Some("AuthenticAMD") => CpuVendor::Amd,
        _ => CpuVendor::Other,
    };
    let (family, model) = cpuid
        .get_feature_info()
        .map(|f| {
            let family = if f.family_id() == 0x0F {
                f.family_id() + f.extended_family_id()
            } else {
                f.family_id()
            };
            let model = if f.family_id() == 0x06 || f.family_id() == 0x0F {
                (f.extended_model_id() << 4) | f.model_id()
            } else {
                f.model_id()
            };
            (family as u32, model as u32)
        })
        .unwrap_or((0, 0));
    let brand = cpuid
        .get_processor_brand_string()
        .map(|b| b.as_str().trim().to_string())
        .unwrap_or_default();
    CpuIdentity {
        vendor,
        family,
        model,
        brand,
    }
}

/// Estado do modo avançado. Só consulta o registro; não abre o driver.
pub fn status(enabled: bool) -> AdvancedStatus {
    #[cfg(all(windows, any(target_arch = "x86", target_arch = "x86_64")))]
    {
        use driver::Installation;
        match windows::detect_installation() {
            Installation::NotInstalled => AdvancedStatus {
                enabled,
                availability: AdvancedAvailability::NotInstalled,
                driver_version: None,
                install_location: None,
                detail: None,
            },
            Installation::Broken { reason } => AdvancedStatus {
                enabled,
                availability: AdvancedAvailability::Broken,
                driver_version: None,
                install_location: None,
                detail: Some(reason),
            },
            Installation::Installed { version, location } => AdvancedStatus {
                enabled,
                availability: AdvancedAvailability::Installed,
                driver_version: version,
                install_location: Some(location),
                detail: None,
            },
        }
    }
    #[cfg(not(all(windows, any(target_arch = "x86", target_arch = "x86_64"))))]
    {
        AdvancedStatus {
            enabled,
            availability: AdvancedAvailability::UnsupportedPlatform,
            driver_version: None,
            install_location: None,
            detail: None,
        }
    }
}

/// Lê tudo pelo PawnIO instalado. Erro só quando o driver nem existe; falhas
/// de módulo ficam dentro de cada seção.
pub fn read_snapshot() -> Result<AdvancedSnapshot, InspectreError> {
    #[cfg(all(windows, any(target_arch = "x86", target_arch = "x86_64")))]
    {
        use driver::Installation;
        let location = match windows::detect_installation() {
            Installation::Installed { location, .. } => location,
            Installation::NotInstalled => {
                return Err(InspectreError::DriverUnavailable {
                    reason: "not_installed".into(),
                })
            }
            Installation::Broken { reason } => {
                return Err(InspectreError::DriverUnavailable { reason })
            }
        };
        let runtime = windows::WindowsRuntime::new(&location).map_err(|err| {
            InspectreError::DriverUnavailable {
                reason: err.to_string(),
            }
        })?;
        let cpu = cpu_identity();
        // As leituras de MSR valem para o núcleo em que a thread roda.
        let _pin = windows::PinnedThread::to_cpu(0);
        let tsc_mhz = bclk::measure_tsc_mhz(std::time::Duration::from_millis(200));
        Ok(snapshot_with(&runtime, &blobs::Embedded, &cpu, tsc_mhz))
    }
    #[cfg(not(all(windows, any(target_arch = "x86", target_arch = "x86_64"))))]
    {
        Err(InspectreError::DriverUnavailable {
            reason: "unsupported_platform".into(),
        })
    }
}

#[cfg(test)]
pub(crate) mod tests_support {
    use super::{Blobs, ModuleId};

    /// Todos os módulos "presentes" com um blob qualquer: o fake não o lê.
    pub struct AllBlobs;

    impl Blobs for AllBlobs {
        fn get(&self, _module: ModuleId) -> Option<&[u8]> {
            Some(b"blob")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::driver::DriverError;
    use super::fake::FakeRuntime;
    use super::tests_support::AllBlobs;
    use super::types::IssueCode;
    use super::*;

    fn zen4() -> CpuIdentity {
        CpuIdentity {
            vendor: CpuVendor::Amd,
            family: 0x19,
            model: 0x75,
            brand: "AMD Ryzen 7 8700G".into(),
        }
    }

    #[test]
    fn sem_elevacao_todas_as_secoes_explicam_e_nada_quebra() {
        let runtime = FakeRuntime::new();
        for module in [ModuleId::AMDFamily17, ModuleId::SmbusPIIX4] {
            runtime.fail_open(module, DriverError::AccessDenied);
        }
        let snap = snapshot_with(&runtime, &AllBlobs, &zen4(), 4200.0);
        assert_eq!(snap.cpu.issue.unwrap().code, IssueCode::AccessDenied);
        assert_eq!(snap.memory.issue.unwrap().code, IssueCode::AccessDenied);
        assert_eq!(snap.spd.issue.unwrap().code, IssueCode::AccessDenied);
    }

    #[test]
    fn modulo_ausente_numa_secao_nao_afeta_as_outras() {
        struct NoSmbus;
        impl Blobs for NoSmbus {
            fn get(&self, module: ModuleId) -> Option<&[u8]> {
                (module != ModuleId::SmbusPIIX4).then_some(b"blob".as_slice())
            }
        }
        let runtime = FakeRuntime::new();
        let snap = snapshot_with(&runtime, &NoSmbus, &zen4(), 4200.0);
        assert_eq!(snap.spd.issue.unwrap().code, IssueCode::ModuleMissing);
        // CPU abriu o módulo (e falhou só nas leituras, que o fake não tem).
        assert_eq!(snap.cpu.issue.unwrap().code, IssueCode::ReadFailed);
    }

    /// Lê o hardware real pelo PawnIO instalado. Rode num terminal elevado:
    /// `cargo test hardware_avancado -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn hardware_avancado_imprime_snapshot() {
        println!("{:#?}", status(true));
        match read_snapshot() {
            Ok(snap) => println!("{snap:#?}"),
            Err(err) => println!("sem snapshot: {err}"),
        }
    }

    #[test]
    fn status_fora_do_windows_ou_sem_driver_nao_e_erro() {
        let st = status(false);
        assert!(!st.enabled);
    }
}
