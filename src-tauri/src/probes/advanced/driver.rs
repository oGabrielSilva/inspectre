//! Abstração do PawnIO: um runtime abre módulos, cada módulo executa funções
//! pelo nome. O resto do código só enxerga `ReadOnlyModule`, que expõe
//! apenas leituras tipadas e recusa qualquer função fora da lista de
//! leitura antes de ela chegar ao driver.

use std::fmt;

/// Estado da instalação do PawnIO, lido do registro sem tocar no driver.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Installation {
    NotInstalled,
    Broken {
        reason: String,
    },
    Installed {
        version: Option<String>,
        location: String,
    },
}

/// Módulos oficiais do PawnIO.Modules que o Inspectre usa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModuleId {
    IntelMSR,
    AMDFamily17,
    SmbusI801,
    SmbusPIIX4,
}

impl fmt::Display for ModuleId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}

/// Funções de leitura de cada módulo. É a única lista que chega ao driver.
pub const FN_READ_MSR: &str = "ioctl_read_msr";
pub const FN_READ_SMN: &str = "ioctl_read_smn";
pub const FN_SMBUS_XFER: &str = "ioctl_smbus_xfer";
pub const FN_IDENTITY: &str = "ioctl_identity";

impl ModuleId {
    pub fn allowed_functions(self) -> &'static [&'static str] {
        match self {
            ModuleId::IntelMSR => &[FN_READ_MSR],
            ModuleId::AMDFamily17 => &[FN_READ_MSR, FN_READ_SMN],
            // `ioctl_smbus_xfer` também escreve; os argumentos são validados
            // em `ReadOnlyModule::smbus_read_byte`.
            ModuleId::SmbusI801 | ModuleId::SmbusPIIX4 => &[FN_IDENTITY, FN_SMBUS_XFER],
        }
    }
}

/// Endereços SMBus que podem ser lidos: só os EEPROMs/hubs de SPD.
pub const SPD_ADDRESSES: std::ops::RangeInclusive<u8> = 0x50..=0x57;

/// Constantes do protocolo SMBus do Linux, que os módulos SMBus do
/// PawnIO.Modules seguem (`i2c_smbus_xfer`).
pub const I2C_SMBUS_READ: u64 = 1;
pub const I2C_SMBUS_BYTE_DATA: u64 = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DriverError {
    /// O processo não tem permissão para abrir o PawnIO (sem elevação).
    AccessDenied,
    LibraryLoad {
        message: String,
    },
    Open {
        hresult: i32,
    },
    /// Blob do módulo não veio no pacote.
    ModuleMissing {
        module: ModuleId,
    },
    Load {
        module: ModuleId,
        hresult: i32,
    },
    Execute {
        function: String,
        hresult: i32,
    },
    /// Função fora da lista de leitura: nunca chega ao driver.
    Forbidden {
        function: String,
    },
    /// Argumento recusado pelo guard (endereço SMBus fora do SPD, etc.).
    Rejected {
        reason: String,
    },
    /// Resposta mais curta que o esperado.
    ShortOutput {
        function: String,
    },
}

impl fmt::Display for DriverError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DriverError::AccessDenied => write!(f, "acesso negado ao PawnIO"),
            DriverError::LibraryLoad { message } => write!(f, "PawnIOLib: {message}"),
            DriverError::Open { hresult } => write!(f, "pawnio_open falhou: 0x{hresult:08X}"),
            DriverError::ModuleMissing { module } => write!(f, "módulo {module} ausente"),
            DriverError::Load { module, hresult } => {
                write!(f, "pawnio_load({module}) falhou: 0x{hresult:08X}")
            }
            DriverError::Execute { function, hresult } => {
                write!(f, "{function} falhou: 0x{hresult:08X}")
            }
            DriverError::Forbidden { function } => write!(f, "função proibida: {function}"),
            DriverError::Rejected { reason } => write!(f, "leitura recusada: {reason}"),
            DriverError::ShortOutput { function } => write!(f, "{function}: resposta curta"),
        }
    }
}

/// Um módulo carregado no driver.
pub trait PawnExecutor: Send {
    fn execute(
        &mut self,
        function: &str,
        input: &[u64],
        out_len: usize,
    ) -> Result<Vec<u64>, DriverError>;
}

/// Abre módulos no driver. Implementação real em `windows.rs`; fakes nos
/// testes.
pub trait PawnRuntime {
    fn open(&self, module: ModuleId, blob: &[u8]) -> Result<Box<dyn PawnExecutor>, DriverError>;

    /// Trava o SMBus contra outros programas de monitoramento enquanto o
    /// guard viver. O padrão não trava nada (fakes).
    fn lock_smbus(&self) -> Result<Box<dyn std::any::Any>, DriverError> {
        Ok(Box::new(()))
    }

    /// Trava o acesso ao espaço de configuração PCI (`Global\Access_PCI`).
    /// O `ioctl_read_smn` escreve o índice SMN no registrador 0x60 do
    /// 00:00.0, estado compartilhado com outros programas.
    fn lock_pci(&self) -> Result<Box<dyn std::any::Any>, DriverError> {
        Ok(Box::new(()))
    }
}

/// Módulo carregado com acesso só de leitura.
pub struct ReadOnlyModule {
    id: ModuleId,
    inner: Box<dyn PawnExecutor>,
}

impl ReadOnlyModule {
    pub fn open(
        runtime: &dyn PawnRuntime,
        id: ModuleId,
        blob: Option<&[u8]>,
    ) -> Result<Self, DriverError> {
        let blob = blob.ok_or(DriverError::ModuleMissing { module: id })?;
        let inner = runtime.open(id, blob)?;
        Ok(Self { id, inner })
    }

    fn call(
        &mut self,
        function: &'static str,
        input: &[u64],
        out_len: usize,
    ) -> Result<Vec<u64>, DriverError> {
        if !self.id.allowed_functions().contains(&function) {
            return Err(DriverError::Forbidden {
                function: function.to_string(),
            });
        }
        let out = self.inner.execute(function, input, out_len)?;
        if out.len() < out_len {
            return Err(DriverError::ShortOutput {
                function: function.to_string(),
            });
        }
        Ok(out)
    }

    pub fn read_msr(&mut self, msr: u32) -> Result<u64, DriverError> {
        Ok(self.call(FN_READ_MSR, &[msr as u64], 1)?[0])
    }

    pub fn read_smn(&mut self, address: u32) -> Result<u32, DriverError> {
        Ok(self.call(FN_READ_SMN, &[address as u64], 1)?[0] as u32)
    }

    /// Lê um byte do SPD com o protocolo SMBus "read byte data". Só aceita
    /// endereços 0x50-0x57 e só monta transferências de leitura.
    pub fn smbus_read_byte(&mut self, address: u8, command: u8) -> Result<u8, DriverError> {
        if !SPD_ADDRESSES.contains(&address) {
            return Err(DriverError::Rejected {
                reason: format!("endereço SMBus 0x{address:02X} fora do SPD"),
            });
        }
        let input = [
            address as u64,
            I2C_SMBUS_READ,
            command as u64,
            I2C_SMBUS_BYTE_DATA,
        ];
        Ok((self.call(FN_SMBUS_XFER, &input, 1)?[0] & 0xFF) as u8)
    }

    /// Valida que um bloco de entrada para `ioctl_smbus_xfer` é de leitura.
    /// Usado pelos testes para garantir que nenhuma chamada montada pelo
    /// guard pode escrever.
    #[cfg(test)]
    pub fn is_read_only_smbus_input(input: &[u64]) -> bool {
        input.len() == 4
            && SPD_ADDRESSES.contains(&(input[0] as u8))
            && input[1] == I2C_SMBUS_READ
            && input[3] == I2C_SMBUS_BYTE_DATA
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probes::advanced::fake::{FakeRuntime, Reply};

    fn open(runtime: &FakeRuntime, id: ModuleId) -> ReadOnlyModule {
        ReadOnlyModule::open(runtime, id, Some(b"blob")).unwrap()
    }

    #[test]
    fn nenhuma_funcao_permitida_escreve() {
        for id in [
            ModuleId::IntelMSR,
            ModuleId::AMDFamily17,
            ModuleId::SmbusI801,
            ModuleId::SmbusPIIX4,
        ] {
            for f in id.allowed_functions() {
                assert!(!f.contains("write"), "{id}: {f}");
            }
        }
    }

    #[test]
    fn read_msr_chama_a_funcao_de_leitura_com_o_indice() {
        let runtime = FakeRuntime::new();
        runtime.reply(FN_READ_MSR, &[0x19C], Reply::Ok(vec![0x8823_0000]));
        let mut module = open(&runtime, ModuleId::IntelMSR);
        assert_eq!(module.read_msr(0x19C), Ok(0x8823_0000));
        assert_eq!(
            runtime.calls(),
            vec![(FN_READ_MSR.to_string(), vec![0x19C])]
        );
    }

    #[test]
    fn funcao_fora_da_lista_nao_chega_ao_driver() {
        let runtime = FakeRuntime::new();
        let mut module = open(&runtime, ModuleId::IntelMSR);
        // SMN não está na lista do IntelMSR.
        let err = module.read_smn(0x59800).unwrap_err();
        assert!(matches!(err, DriverError::Forbidden { .. }));
        assert!(runtime.calls().is_empty());
    }

    #[test]
    fn smbus_fora_do_spd_e_recusado_antes_do_driver() {
        let runtime = FakeRuntime::new();
        let mut module = open(&runtime, ModuleId::SmbusPIIX4);
        for address in [0x00, 0x2E, 0x36, 0x37, 0x48, 0x58, 0x7F] {
            assert!(matches!(
                module.smbus_read_byte(address, 0),
                Err(DriverError::Rejected { .. })
            ));
        }
        assert!(runtime.calls().is_empty());
    }

    #[test]
    fn smbus_monta_so_transferencia_de_leitura() {
        let runtime = FakeRuntime::new();
        runtime.default_reply(FN_SMBUS_XFER, Reply::Ok(vec![0x51]));
        let mut module = open(&runtime, ModuleId::SmbusI801);
        assert_eq!(module.smbus_read_byte(0x50, 0x00), Ok(0x51));
        let calls = runtime.calls();
        assert_eq!(calls.len(), 1);
        assert!(ReadOnlyModule::is_read_only_smbus_input(&calls[0].1));
    }

    #[test]
    fn blob_ausente_vira_erro_sem_abrir_o_driver() {
        let runtime = FakeRuntime::new();
        let err = ReadOnlyModule::open(&runtime, ModuleId::IntelMSR, None)
            .err()
            .unwrap();
        assert_eq!(
            err,
            DriverError::ModuleMissing {
                module: ModuleId::IntelMSR
            }
        );
        assert_eq!(runtime.opened(), 0);
    }

    #[test]
    fn erro_do_modulo_e_propagado_sem_panico() {
        let runtime = FakeRuntime::new();
        runtime.reply(FN_READ_MSR, &[0x1A2], Reply::Err(0x8000_4005_u32 as i32));
        let mut module = open(&runtime, ModuleId::IntelMSR);
        assert!(matches!(
            module.read_msr(0x1A2),
            Err(DriverError::Execute { .. })
        ));
    }

    #[test]
    fn resposta_curta_e_erro() {
        let runtime = FakeRuntime::new();
        runtime.reply(FN_READ_MSR, &[0x198], Reply::Ok(vec![]));
        let mut module = open(&runtime, ModuleId::IntelMSR);
        assert!(matches!(
            module.read_msr(0x198),
            Err(DriverError::ShortOutput { .. })
        ));
    }
}
