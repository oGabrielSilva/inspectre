//! Tensão, temperatura e BCLK da CPU pelo PawnIO.

use super::driver::{DriverError, ModuleId, PawnRuntime, ReadOnlyModule};
use super::types::{AdvancedCpu, IssueCode, SectionIssue};
use super::{amd, bclk, intel, Blobs};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CpuVendor {
    Intel,
    Amd,
    Other,
}

/// O mínimo da CPUID que o modo avançado precisa para escolher o módulo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CpuIdentity {
    pub vendor: CpuVendor,
    pub family: u32,
    pub model: u32,
    pub brand: String,
}

impl CpuIdentity {
    pub fn is_zen(&self) -> bool {
        self.vendor == CpuVendor::Amd && matches!(self.family, 0x17 | 0x19 | 0x1A)
    }
}

pub fn issue_from(err: &DriverError) -> SectionIssue {
    let code = match err {
        DriverError::AccessDenied => IssueCode::AccessDenied,
        DriverError::ModuleMissing { .. } => IssueCode::ModuleMissing,
        DriverError::Load { .. } => IssueCode::ModuleLoad,
        DriverError::LibraryLoad { .. } | DriverError::Open { .. } => IssueCode::Library,
        DriverError::Execute { .. }
        | DriverError::Forbidden { .. }
        | DriverError::Rejected { .. }
        | DriverError::ShortOutput { .. } => IssueCode::ReadFailed,
    };
    SectionIssue {
        code,
        detail: err.to_string(),
    }
}

pub fn unsupported(detail: impl Into<String>) -> SectionIssue {
    SectionIssue {
        code: IssueCode::Unsupported,
        detail: detail.into(),
    }
}

/// Registra a falha de uma leitura isolada e segue: uma leitura ruim não
/// derruba as outras.
fn soft<T>(label: &str, result: Result<T, DriverError>) -> Option<T> {
    result
        .map_err(|err| tracing::debug!(%err, label, "leitura avançada falhou"))
        .ok()
}

pub fn read_cpu(
    runtime: &dyn PawnRuntime,
    blobs: &dyn Blobs,
    cpu: &CpuIdentity,
    tsc_mhz: f64,
) -> AdvancedCpu {
    let module_id = match cpu.vendor {
        CpuVendor::Intel => ModuleId::IntelMSR,
        _ if cpu.is_zen() => ModuleId::AMDFamily17,
        _ => {
            return AdvancedCpu {
                issue: Some(unsupported(format!(
                    "CPU sem suporte: {} família {:X}h",
                    cpu.brand, cpu.family
                ))),
                ..AdvancedCpu::default()
            }
        }
    };
    let mut module = match ReadOnlyModule::open(runtime, module_id, blobs.get(module_id)) {
        Ok(m) => m,
        Err(err) => {
            return AdvancedCpu {
                issue: Some(issue_from(&err)),
                ..AdvancedCpu::default()
            }
        }
    };

    let mut out = if cpu.vendor == CpuVendor::Intel {
        read_intel(&mut module, tsc_mhz)
    } else {
        read_amd(runtime, &mut module, cpu, tsc_mhz)
    };
    let nothing = out.package_temperature_c.is_none()
        && out.core_voltage_v.is_none()
        && out.bclk_mhz.is_none();
    if nothing {
        out.issue = Some(SectionIssue {
            code: IssueCode::ReadFailed,
            detail: format!("{module_id} não devolveu leituras"),
        });
    }
    out
}

fn read_intel(module: &mut ReadOnlyModule, tsc_mhz: f64) -> AdvancedCpu {
    let tj_max =
        soft("tjmax", module.read_msr(intel::MSR_TEMPERATURE_TARGET)).and_then(intel::tj_max);
    let package_temperature_c = tj_max.and_then(|tj| {
        soft(
            "package therm",
            module.read_msr(intel::IA32_PACKAGE_THERM_STATUS),
        )
        .and_then(|raw| intel::temperature(raw, tj))
    });
    let core_voltage_v =
        soft("perf status", module.read_msr(intel::IA32_PERF_STATUS)).and_then(intel::core_voltage);
    let ratio = soft("platform info", module.read_msr(intel::MSR_PLATFORM_INFO))
        .and_then(intel::max_non_turbo_ratio);
    let bclk_mhz = ratio
        .and_then(|r| bclk::intel_bclk(tsc_mhz, r))
        .map(|v| v as f32);
    AdvancedCpu {
        package_temperature_c,
        tj_max_c: tj_max,
        core_voltage_v,
        bclk_mhz,
        base_multiplier: ratio.map(|r| r as f32),
        issue: None,
    }
}

fn read_amd(
    runtime: &dyn PawnRuntime,
    module: &mut ReadOnlyModule,
    cpu: &CpuIdentity,
    tsc_mhz: f64,
) -> AdvancedCpu {
    let package_temperature_c = soft("pci lock", runtime.lock_pci())
        .and_then(|_lock| soft("tctl", module.read_smn(amd::SMN_THM_TCON_CUR_TMP)))
        .map(|raw| amd::tctl(raw) - amd::tctl_offset(&cpu.brand));
    let core_voltage_v = soft("hw pstate", module.read_msr(amd::MSR_HW_PSTATE_STATUS))
        .and_then(|raw| amd::core_vid(cpu.family, cpu.model, raw));
    let p0 = soft("pstate0", module.read_msr(amd::MSR_PSTATE_0))
        .and_then(|raw| amd::pstate_mhz(cpu.family, raw));
    let bclk_mhz = p0
        .and_then(|p0| bclk::amd_bclk(tsc_mhz, p0 as f64))
        .map(|v| v as f32);
    AdvancedCpu {
        package_temperature_c,
        tj_max_c: None,
        core_voltage_v,
        bclk_mhz,
        base_multiplier: p0.map(|mhz| mhz / 100.0),
        issue: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probes::advanced::driver::{FN_READ_MSR, FN_READ_SMN};
    use crate::probes::advanced::fake::{FakeRuntime, LockKind, Reply};
    use crate::probes::advanced::tests_support::AllBlobs;

    fn intel() -> CpuIdentity {
        CpuIdentity {
            vendor: CpuVendor::Intel,
            family: 6,
            model: 0x97,
            brand: "12th Gen Intel(R) Core(TM) i5-12600K".into(),
        }
    }

    fn zen4() -> CpuIdentity {
        CpuIdentity {
            vendor: CpuVendor::Amd,
            family: 0x19,
            model: 0x75,
            brand: "AMD Ryzen 7 8700G w/ Radeon 780M Graphics".into(),
        }
    }

    #[test]
    fn intel_le_temperatura_tensao_e_bclk() {
        let runtime = FakeRuntime::new();
        runtime.reply(FN_READ_MSR, &[0x1A2], Reply::Ok(vec![0x0064_0000]));
        runtime.reply(
            FN_READ_MSR,
            &[0x1B1],
            Reply::Ok(vec![(1 << 31) | (0x28 << 16)]),
        );
        runtime.reply(FN_READ_MSR, &[0x198], Reply::Ok(vec![0x2333 << 32]));
        runtime.reply(FN_READ_MSR, &[0xCE], Reply::Ok(vec![0x2400]));

        let cpu = read_cpu(&runtime, &AllBlobs, &intel(), 3600.0);

        assert_eq!(cpu.package_temperature_c, Some(60.0));
        assert_eq!(cpu.tj_max_c, Some(100.0));
        assert!((cpu.core_voltage_v.unwrap() - 1.1).abs() < 0.001);
        assert_eq!(cpu.bclk_mhz, Some(100.0));
        assert_eq!(cpu.base_multiplier, Some(36.0));
        assert_eq!(cpu.issue, None);
        assert!(runtime.calls().iter().all(|(f, _)| f == FN_READ_MSR));
    }

    #[test]
    fn zen_le_tctl_pelo_smn_e_vid_pelo_msr() {
        let runtime = FakeRuntime::new();
        runtime.reply(FN_READ_SMN, &[0x59800], Reply::Ok(vec![0x1E0 << 21]));
        runtime.reply(FN_READ_MSR, &[0xC001_0293], Reply::Ok(vec![0xAA << 14]));
        runtime.reply(
            FN_READ_MSR,
            &[0xC001_0064],
            Reply::Ok(vec![(1 << 63) | (0x08 << 8) | 0x90]),
        );

        let cpu = read_cpu(&runtime, &AllBlobs, &zen4(), 3600.0);

        assert_eq!(cpu.package_temperature_c, Some(60.0));
        // Zen 4 é SVI3: sem tensão pelo MSR.
        assert_eq!(cpu.core_voltage_v, None);
        assert_eq!(cpu.bclk_mhz, Some(100.0));
        assert_eq!(cpu.base_multiplier, Some(36.0));
        assert_eq!(cpu.issue, None);
    }

    #[test]
    fn smn_do_tctl_e_lido_com_o_lock_do_pci() {
        let runtime = FakeRuntime::new();
        runtime.reply(FN_READ_SMN, &[0x59800], Reply::Ok(vec![0x1E0 << 21]));

        read_cpu(&runtime, &AllBlobs, &zen4(), 3600.0);

        assert_eq!(runtime.lock_count(LockKind::Pci), 1);
        let smn: Vec<_> = runtime
            .calls_with_locks()
            .into_iter()
            .filter(|c| c.function == FN_READ_SMN)
            .collect();
        assert_eq!(smn.len(), 1);
        assert!(smn[0].pci_held);
    }

    #[test]
    fn uma_leitura_falhando_nao_apaga_as_outras() {
        let runtime = FakeRuntime::new();
        runtime.reply(FN_READ_SMN, &[0x59800], Reply::Ok(vec![0x1E0 << 21]));
        // MSRs sem resposta: o fake devolve erro.
        let cpu = read_cpu(&runtime, &AllBlobs, &zen4(), 3600.0);
        assert_eq!(cpu.package_temperature_c, Some(60.0));
        assert_eq!(cpu.core_voltage_v, None);
        assert_eq!(cpu.issue, None);
    }

    #[test]
    fn sem_nenhuma_leitura_vira_issue() {
        let runtime = FakeRuntime::new();
        let cpu = read_cpu(&runtime, &AllBlobs, &intel(), 3600.0);
        assert_eq!(cpu.issue.unwrap().code, IssueCode::ReadFailed);
    }

    #[test]
    fn sem_elevacao_vira_access_denied() {
        let runtime = FakeRuntime::new();
        runtime.fail_open(ModuleId::IntelMSR, DriverError::AccessDenied);
        let cpu = read_cpu(&runtime, &AllBlobs, &intel(), 3600.0);
        assert_eq!(cpu.issue.unwrap().code, IssueCode::AccessDenied);
        assert!(runtime.calls().is_empty());
    }

    #[test]
    fn cpu_desconhecida_nem_abre_o_driver() {
        let runtime = FakeRuntime::new();
        let cpu = CpuIdentity {
            vendor: CpuVendor::Other,
            family: 6,
            model: 0,
            brand: "VIA".into(),
        };
        let out = read_cpu(&runtime, &AllBlobs, &cpu, 0.0);
        assert_eq!(out.issue.unwrap().code, IssueCode::Unsupported);
        assert_eq!(runtime.opened(), 0);
    }
}
