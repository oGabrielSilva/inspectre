//! Varredura do SPD pelo SMBus, só com leituras "read byte data".

use super::driver::{DriverError, ModuleId, PawnRuntime, ReadOnlyModule, SPD_ADDRESSES};
use super::sensors::{issue_from, CpuIdentity, CpuVendor};
use super::spd::{
    self, SpdKind, SpdLimit, SpdSlot, SPD5118_MR0, SPD5118_MR11, SPD5118_MR26, SPD5118_MR49,
    SPD5118_NVM_WINDOW, SPD_TYPE_DDR4,
};
use super::types::AdvancedSpd;
use super::Blobs;

/// Módulo SMBus da plataforma: i801 nos PCH Intel, PIIX4 nos FCH AMD.
pub fn smbus_module(cpu: &CpuIdentity) -> Option<ModuleId> {
    match cpu.vendor {
        CpuVendor::Intel => Some(ModuleId::SmbusI801),
        CpuVendor::Amd => Some(ModuleId::SmbusPIIX4),
        CpuVendor::Other => None,
    }
}

pub fn read_spd(runtime: &dyn PawnRuntime, blobs: &dyn Blobs, cpu: &CpuIdentity) -> AdvancedSpd {
    let Some(module_id) = smbus_module(cpu) else {
        return AdvancedSpd {
            slots: Vec::new(),
            issue: Some(super::sensors::unsupported("chipset sem módulo SMBus")),
        };
    };
    let mut module = match ReadOnlyModule::open(runtime, module_id, blobs.get(module_id)) {
        Ok(m) => m,
        Err(err) => {
            return AdvancedSpd {
                slots: Vec::new(),
                issue: Some(issue_from(&err)),
            }
        }
    };
    let _lock = match runtime.lock_smbus() {
        Ok(lock) => lock,
        Err(err) => {
            return AdvancedSpd {
                slots: Vec::new(),
                issue: Some(issue_from(&err)),
            }
        }
    };
    let slots = SPD_ADDRESSES
        .filter_map(|address| read_slot(&mut module, address))
        .collect();
    AdvancedSpd { slots, issue: None }
}

fn read_range(
    module: &mut ReadOnlyModule,
    address: u8,
    start: u8,
    len: usize,
) -> Result<Vec<u8>, DriverError> {
    (0..len)
        .map(|i| module.smbus_read_byte(address, start.wrapping_add(i as u8)))
        .collect()
}

/// Lê um slot. `None` quando não há nada no endereço (NACK) ou o conteúdo
/// não é SPD DDR4/DDR5.
fn read_slot(module: &mut ReadOnlyModule, address: u8) -> Option<SpdSlot> {
    let head = read_range(module, address, SPD5118_MR0, 3).ok()?;
    if spd::is_spd5118(head[0], head[1]) {
        return Some(read_ddr5(module, address));
    }
    if head[2] == SPD_TYPE_DDR4 {
        let page = read_range(module, address, 0, 256).ok()?;
        return Some(spd::parse_ddr4_page0(address, &page));
    }
    None
}

fn read_ddr5(module: &mut ReadOnlyModule, address: u8) -> SpdSlot {
    let mut slot = SpdSlot {
        smbus_address: address,
        kind: SpdKind::Ddr5,
        die_density_gbit: None,
        timings: None,
        temperature_c: None,
        limit: None,
    };
    slot.temperature_c = read_range(module, address, SPD5118_MR49, 2)
        .ok()
        .and_then(|t| {
            let mr26 = module.smbus_read_byte(address, SPD5118_MR26).ok()?;
            spd::spd5118_temperature(mr26, t[0], t[1])
        });

    let page = module
        .smbus_read_byte(address, SPD5118_MR11)
        .map_err(|_| SpdLimit::TwoByteAddressing)
        .and_then(spd::spd5118_page);
    match page {
        Ok(0) => {}
        Ok(_) => {
            slot.limit = Some(SpdLimit::PageNotZero);
            return slot;
        }
        Err(limit) => {
            slot.limit = Some(limit);
            return slot;
        }
    }
    let Ok(bytes) = read_range(module, address, SPD5118_NVM_WINDOW, 128) else {
        return slot;
    };
    // O lock do SMBus só vale para quem o respeita. Se o MR11 mudou enquanto
    // a janela era lida, os bytes podem ser de outra página.
    if module.smbus_read_byte(address, SPD5118_MR11).ok() != Some(0) {
        slot.limit = Some(SpdLimit::PageChanged);
        return slot;
    }
    let parsed = spd::parse_ddr5_page0(address, &bytes);
    slot.die_density_gbit = parsed.die_density_gbit;
    slot.timings = parsed.timings;
    slot
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probes::advanced::driver::FN_SMBUS_XFER;
    use crate::probes::advanced::fake::{FakeRuntime, LockKind, Reply};
    use crate::probes::advanced::spd::fixtures::{ddr4_3200_page0, ddr5_4800_page0};
    use crate::probes::advanced::tests_support::AllBlobs;

    fn amd() -> CpuIdentity {
        CpuIdentity {
            vendor: CpuVendor::Amd,
            family: 0x19,
            model: 0x75,
            brand: "AMD Ryzen 7 8700G".into(),
        }
    }

    fn intel() -> CpuIdentity {
        CpuIdentity {
            vendor: CpuVendor::Intel,
            family: 6,
            model: 0x9E,
            brand: "Intel Core i7-9700K".into(),
        }
    }

    /// Configura um byte lido em (endereço, offset).
    fn byte(runtime: &FakeRuntime, address: u8, offset: u8, value: u8) {
        runtime.reply(
            FN_SMBUS_XFER,
            &[address as u64, 1, offset as u64, 2],
            Reply::Ok(vec![value as u64]),
        );
    }

    fn ddr5_hub(runtime: &FakeRuntime, address: u8, mr11: u8) {
        byte(runtime, address, 0x00, 0x51);
        byte(runtime, address, 0x01, 0x18);
        byte(runtime, address, 0x02, 0x00);
        byte(runtime, address, 0x0B, mr11);
        byte(runtime, address, 0x1A, 0x00);
        let t = (160u16 << 2).to_le_bytes(); // 40 °C
        byte(runtime, address, 0x31, t[0]);
        byte(runtime, address, 0x32, t[1]);
        for (i, b) in ddr5_4800_page0().iter().enumerate() {
            byte(runtime, address, 0x80 + i as u8, *b);
        }
    }

    fn assert_only_reads(runtime: &FakeRuntime) {
        for (function, input) in runtime.calls() {
            assert_eq!(function, FN_SMBUS_XFER);
            assert!(
                ReadOnlyModule::is_read_only_smbus_input(&input),
                "entrada não é de leitura: {input:?}"
            );
        }
    }

    #[test]
    fn ddr5_na_pagina_0_traz_timings_e_temperatura() {
        let runtime = FakeRuntime::new();
        ddr5_hub(&runtime, 0x51, 0x00);
        ddr5_hub(&runtime, 0x53, 0x00);

        let spd = read_spd(&runtime, &AllBlobs, &amd());

        assert_eq!(spd.issue, None);
        assert_eq!(spd.slots.len(), 2);
        let slot = &spd.slots[0];
        assert_eq!(slot.smbus_address, 0x51);
        assert_eq!(slot.kind, SpdKind::Ddr5);
        assert_eq!(slot.temperature_c, Some(40.0));
        assert_eq!(slot.timings.as_ref().unwrap().cl, 40);
        assert_eq!(slot.limit, None);
        assert_only_reads(&runtime);
    }

    #[test]
    fn ddr5_em_outra_pagina_nao_troca_de_pagina() {
        let runtime = FakeRuntime::new();
        ddr5_hub(&runtime, 0x50, 0x03);

        let spd = read_spd(&runtime, &AllBlobs, &amd());

        let slot = &spd.slots[0];
        assert_eq!(slot.limit, Some(SpdLimit::PageNotZero));
        assert_eq!(slot.timings, None);
        // A temperatura vem dos registradores do hub, que não dependem da
        // página.
        assert_eq!(slot.temperature_c, Some(40.0));
        assert_only_reads(&runtime);
        // Nenhuma leitura da janela do NVM.
        assert!(runtime
            .calls()
            .iter()
            .all(|(_, input)| input[2] < SPD5118_NVM_WINDOW as u64));
    }

    #[test]
    fn varredura_inteira_acontece_com_o_smbus_travado() {
        let runtime = FakeRuntime::new();
        ddr5_hub(&runtime, 0x51, 0x00);

        read_spd(&runtime, &AllBlobs, &amd());

        assert_eq!(runtime.lock_count(LockKind::Smbus), 1);
        let calls = runtime.calls_with_locks();
        assert!(!calls.is_empty());
        assert!(calls.iter().all(|c| c.smbus_held), "chamada fora do lock");
    }

    #[test]
    fn ddr5_descarta_a_janela_se_o_mr11_mudar_durante_a_leitura() {
        let runtime = FakeRuntime::new();
        ddr5_hub(&runtime, 0x50, 0x00);
        // Outro programa trocou a página no meio da leitura: 0 antes, 2 depois.
        runtime.reply_sequence(
            FN_SMBUS_XFER,
            &[0x50, 1, 0x0B, 2],
            vec![Reply::Ok(vec![0x00]), Reply::Ok(vec![0x02])],
        );

        let spd = read_spd(&runtime, &AllBlobs, &amd());

        let slot = &spd.slots[0];
        assert_eq!(slot.limit, Some(SpdLimit::PageChanged));
        assert_eq!(slot.timings, None);
        assert_eq!(slot.die_density_gbit, None);
        assert_only_reads(&runtime);
    }

    #[test]
    fn ddr5_em_enderecamento_de_2_bytes_e_ignorado() {
        let runtime = FakeRuntime::new();
        ddr5_hub(&runtime, 0x50, 0x08);
        let spd = read_spd(&runtime, &AllBlobs, &amd());
        assert_eq!(spd.slots[0].limit, Some(SpdLimit::TwoByteAddressing));
        assert_only_reads(&runtime);
    }

    #[test]
    fn ddr4_le_a_pagina_atual_e_valida_o_crc() {
        let runtime = FakeRuntime::new();
        for (i, b) in ddr4_3200_page0().iter().enumerate() {
            byte(&runtime, 0x52, i as u8, *b);
        }

        let spd = read_spd(&runtime, &AllBlobs, &intel());

        assert_eq!(spd.slots.len(), 1);
        assert_eq!(spd.slots[0].kind, SpdKind::Ddr4);
        assert_eq!(spd.slots[0].timings.as_ref().unwrap().speed_mts, 3200);
        assert_only_reads(&runtime);
        // Nunca toca nos endereços de troca de página do EE1004 (0x36/0x37).
        assert!(runtime
            .calls()
            .iter()
            .all(|(_, input)| (0x50..=0x57).contains(&input[0])));
    }

    #[test]
    fn slots_vazios_somem_sem_erro() {
        let runtime = FakeRuntime::new();
        let spd = read_spd(&runtime, &AllBlobs, &amd());
        assert!(spd.slots.is_empty());
        assert_eq!(spd.issue, None);
    }

    #[test]
    fn modulo_que_nao_carrega_vira_issue() {
        let runtime = FakeRuntime::new();
        runtime.fail_open(
            ModuleId::SmbusPIIX4,
            DriverError::Load {
                module: ModuleId::SmbusPIIX4,
                hresult: -1,
            },
        );
        let spd = read_spd(&runtime, &AllBlobs, &amd());
        assert_eq!(
            spd.issue.unwrap().code,
            crate::probes::advanced::types::IssueCode::ModuleLoad
        );
    }
}
