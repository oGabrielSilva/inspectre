//! Timings em uso pelo controlador de memória.
//!
//! AMD Zen: registradores do UMC lidos pelo SMN (`AMDFamily17`). O mapa de
//! bits é o publicado pelo ZenTimings/ZenStates-Core; só leitura.
//!
//! Intel: o módulo `IntelMCHBAR` existe e só lê, mas a posição dos timings
//! dentro do MCHBAR muda a cada geração e não achamos fonte confiável para
//! ela. Em vez de chutar, a seção fica marcada como sem suporte.

use super::amd;
use super::driver::{DriverError, ModuleId, PawnRuntime, ReadOnlyModule};
use super::sensors::{issue_from, unsupported, CpuIdentity, CpuVendor};
use super::types::{AdvancedMemory, IssueCode, MemoryTimings, SectionIssue};
use super::Blobs;

/// Registradores do UMC do canal 0; o canal `i` soma `i << 20`.
/// Canal desabilitado quando o bit 19 deste registrador está ligado.
const UMC_CHANNEL_STATUS: u32 = 0x0005_0DF0;
const UMC_RATIO: u32 = 0x0005_0200;
const UMC_TIMING_CL_RAS_RCD: u32 = 0x0005_0204;
const UMC_TIMING_RC_RP: u32 = 0x0005_0208;
/// Canais varridos atrás do primeiro ativo.
const UMC_MAX_CHANNELS: u32 = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UmcKind {
    Ddr4,
    Ddr5,
}

/// Zen 4 e Zen 5 usam DDR5 (e LPDDR5, com outro divisor); Zen 1 a 3 usam
/// DDR4.
pub fn umc_kind(cpu: &CpuIdentity) -> UmcKind {
    if amd::uses_svi3(cpu.family, cpu.model) {
        UmcKind::Ddr5
    } else {
        UmcKind::Ddr4
    }
}

fn bits(value: u32, hi: u32, lo: u32) -> u32 {
    (value >> lo) & ((1u32 << (hi - lo + 1)) - 1)
}

/// Decodifica os registradores do UMC. BCLK de referência de 100 MHz: o
/// clock da DRAM (MEMCLK) é `razão x 100`.
pub fn decode_umc(kind: UmcKind, ratio: u32, cl_ras_rcd: u32, rc_rp: u32) -> MemoryTimings {
    let (memclk, cmd2t, wck_mode) = match kind {
        UmcKind::Ddr4 => (
            bits(ratio, 6, 0) as f32 / 3.0 * 100.0,
            bits(ratio, 10, 10),
            0,
        ),
        UmcKind::Ddr5 => (
            bits(ratio, 15, 0) as f32,
            bits(ratio, 17, 17),
            bits(ratio, 27, 26),
        ),
    };
    MemoryTimings {
        // LPDDR5 (WckRatioMode != 0) usa outro divisor: não arriscamos.
        dram_clock_mhz: (memclk > 0.0 && wck_mode == 0).then_some(memclk),
        cl: Some(bits(cl_ras_rcd, 5, 0)),
        tras: Some(bits(cl_ras_rcd, 14, 8)),
        trcd_rd: Some(bits(cl_ras_rcd, 21, 16)),
        trcd_wr: Some(bits(cl_ras_rcd, 29, 24)),
        trc: Some(bits(rc_rp, 7, 0)),
        trp: Some(bits(rc_rp, 21, 16)),
        command_rate: Some(if cmd2t == 1 { 2 } else { 1 }),
    }
}

pub fn read_memory(
    runtime: &dyn PawnRuntime,
    blobs: &dyn Blobs,
    cpu: &CpuIdentity,
) -> AdvancedMemory {
    if cpu.vendor == CpuVendor::Intel {
        return AdvancedMemory {
            timings: None,
            issue: Some(unsupported(
                "timings Intel (MCHBAR) ainda sem mapa confirmado por geração",
            )),
        };
    }
    if !cpu.is_zen() {
        return AdvancedMemory {
            timings: None,
            issue: Some(unsupported("CPU sem suporte")),
        };
    }
    let issue_of = |err: DriverError| AdvancedMemory {
        timings: None,
        issue: Some(issue_from(&err)),
    };
    let mut module = match ReadOnlyModule::open(
        runtime,
        ModuleId::AMDFamily17,
        blobs.get(ModuleId::AMDFamily17),
    ) {
        Ok(m) => m,
        Err(err) => return issue_of(err),
    };
    let _lock = match runtime.lock_pci() {
        Ok(lock) => lock,
        Err(err) => return issue_of(err),
    };
    match read_first_channel(&mut module, umc_kind(cpu)) {
        Ok(Some(timings)) => AdvancedMemory {
            timings: Some(timings),
            issue: None,
        },
        Ok(None) => AdvancedMemory {
            timings: None,
            issue: Some(SectionIssue {
                code: IssueCode::ReadFailed,
                detail: "nenhum canal de memória ativo no UMC".into(),
            }),
        },
        Err(err) => issue_of(err),
    }
}

fn read_first_channel(
    module: &mut ReadOnlyModule,
    kind: UmcKind,
) -> Result<Option<MemoryTimings>, DriverError> {
    for channel in 0..UMC_MAX_CHANNELS {
        let offset = channel << 20;
        let status = module.read_smn(offset | UMC_CHANNEL_STATUS)?;
        if status & (1 << 19) != 0 {
            continue;
        }
        let ratio = module.read_smn(offset | UMC_RATIO)?;
        if ratio == 0 || ratio == u32::MAX {
            continue;
        }
        let cl = module.read_smn(offset | UMC_TIMING_CL_RAS_RCD)?;
        let rc = module.read_smn(offset | UMC_TIMING_RC_RP)?;
        return Ok(Some(decode_umc(kind, ratio, cl, rc)));
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probes::advanced::driver::FN_READ_SMN;
    use crate::probes::advanced::fake::{FakeRuntime, LockKind, Reply};
    use crate::probes::advanced::tests_support::AllBlobs;

    fn zen(family: u32, model: u32) -> CpuIdentity {
        CpuIdentity {
            vendor: CpuVendor::Amd,
            family,
            model,
            brand: "AMD Ryzen".into(),
        }
    }

    /// CL 40, tRAS 77, tRCD 39/39 no registro 0x50204.
    const CL_RAS_RCD: u32 = (39 << 24) | (39 << 16) | (77 << 8) | 40;
    /// tRC 116, tRP 39 no registro 0x50208.
    const RC_RP: u32 = (39 << 16) | 116;

    #[test]
    fn ddr5_decodifica_razao_e_timings() {
        // 2400 MHz de MEMCLK = DDR5-4800; Cmd2T (bit 17) ligado.
        let t = decode_umc(UmcKind::Ddr5, (1 << 17) | 2400, CL_RAS_RCD, RC_RP);
        assert_eq!(t.dram_clock_mhz, Some(2400.0));
        assert_eq!(t.cl, Some(40));
        assert_eq!(t.tras, Some(77));
        assert_eq!(t.trcd_rd, Some(39));
        assert_eq!(t.trcd_wr, Some(39));
        assert_eq!(t.trp, Some(39));
        assert_eq!(t.trc, Some(116));
        assert_eq!(t.command_rate, Some(2));
    }

    #[test]
    fn ddr4_razao_em_terços() {
        // razão 48/3 = 16 -> 1600 MHz = DDR4-3200, 1T
        let t = decode_umc(UmcKind::Ddr4, 48, CL_RAS_RCD, RC_RP);
        assert_eq!(t.dram_clock_mhz, Some(1600.0));
        assert_eq!(t.command_rate, Some(1));
    }

    #[test]
    fn lpddr5_nao_chuta_o_clock() {
        let t = decode_umc(UmcKind::Ddr5, (1 << 26) | 800, CL_RAS_RCD, RC_RP);
        assert_eq!(t.dram_clock_mhz, None);
        assert_eq!(t.cl, Some(40));
    }

    #[test]
    fn tipo_do_umc_pela_geracao() {
        assert_eq!(umc_kind(&zen(0x19, 0x75)), UmcKind::Ddr5);
        assert_eq!(umc_kind(&zen(0x19, 0x21)), UmcKind::Ddr4);
        assert_eq!(umc_kind(&zen(0x17, 0x71)), UmcKind::Ddr4);
    }

    #[test]
    fn pula_canal_desabilitado_e_le_o_seguinte() {
        let runtime = FakeRuntime::new();
        runtime.reply(FN_READ_SMN, &[0x50DF0], Reply::Ok(vec![1 << 19]));
        runtime.reply(FN_READ_SMN, &[0x150DF0], Reply::Ok(vec![0]));
        runtime.reply(FN_READ_SMN, &[0x150200], Reply::Ok(vec![2400]));
        runtime.reply(FN_READ_SMN, &[0x150204], Reply::Ok(vec![CL_RAS_RCD as u64]));
        runtime.reply(FN_READ_SMN, &[0x150208], Reply::Ok(vec![RC_RP as u64]));

        let mem = read_memory(&runtime, &AllBlobs, &zen(0x19, 0x75));

        assert_eq!(mem.issue, None);
        assert_eq!(mem.timings.unwrap().cl, Some(40));
        assert_eq!(runtime.lock_count(LockKind::Pci), 1);
        assert!(runtime.calls_with_locks().iter().all(|c| c.pci_held));
        assert!(runtime.calls().iter().all(|(f, _)| f == FN_READ_SMN));
    }

    #[test]
    fn intel_fica_sem_suporte_sem_abrir_o_driver() {
        let runtime = FakeRuntime::new();
        let cpu = CpuIdentity {
            vendor: CpuVendor::Intel,
            family: 6,
            model: 0x97,
            brand: "Intel".into(),
        };
        let mem = read_memory(&runtime, &AllBlobs, &cpu);
        assert_eq!(mem.issue.unwrap().code, IssueCode::Unsupported);
        assert_eq!(runtime.opened(), 0);
    }

    #[test]
    fn falha_de_leitura_vira_issue() {
        let runtime = FakeRuntime::new();
        let mem = read_memory(&runtime, &AllBlobs, &zen(0x19, 0x75));
        assert_eq!(mem.issue.unwrap().code, IssueCode::ReadFailed);
    }
}
