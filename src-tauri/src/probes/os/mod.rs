use serde::Serialize;
use sysinfo::System;
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct OsInfo {
    /// Nome do sistema ("Windows", "Ubuntu"...).
    pub name: Option<String>,
    /// Versão longa ("Windows 11 Pro 24H2", "Linux 24.04 Ubuntu").
    pub long_version: Option<String>,
    pub kernel_version: Option<String>,
    /// Arquitetura da CPU vista pelo sistema ("x86_64", "aarch64").
    pub arch: String,
    /// Nome da máquina na rede. É identificador: o relatório oculta por padrão.
    pub hostname: Option<String>,
}

pub fn read_os_info() -> OsInfo {
    OsInfo {
        name: System::name(),
        long_version: System::long_os_version(),
        kernel_version: System::kernel_version(),
        arch: System::cpu_arch(),
        hostname: System::host_name(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_a_arquitetura_e_o_nome_do_sistema() {
        let info = read_os_info();
        assert!(!info.arch.is_empty());
        assert!(info.name.is_some());
    }
}
