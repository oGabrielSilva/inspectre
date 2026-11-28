//! Blobs assinados dos módulos oficiais (PawnIO.Modules, LGPL-2.1).
//!
//! O `build.rs` embute cada `src-tauri/pawnio-modules/<Módulo>.bin` que
//! existir no momento do build. Sem o arquivo, o módulo fica `None` e a
//! seção correspondente mostra "módulo ausente" sem quebrar nada.

use super::driver::ModuleId;
use super::Blobs;

mod generated {
    include!(concat!(env!("OUT_DIR"), "/pawnio_blobs.rs"));
}

pub struct Embedded;

impl Blobs for Embedded {
    fn get(&self, module: ModuleId) -> Option<&[u8]> {
        match module {
            ModuleId::IntelMSR => generated::INTEL_MSR,
            ModuleId::AMDFamily17 => generated::AMD_FAMILY_17,
            ModuleId::SmbusI801 => generated::SMBUS_I801,
            ModuleId::SmbusPIIX4 => generated::SMBUS_PIIX4,
        }
    }
}
