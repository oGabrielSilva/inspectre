//! Leitura de arquivos do procfs e do sysfs com a raiz injetável.
//!
//! Os probes do Linux recebem a raiz (`/` em produção, uma pasta de fixture
//! nos testes) e montam os caminhos a partir dela. Assim os parsers rodam e
//! são testados em qualquer plataforma; só a ligação no `read_snapshot` é
//! `cfg(target_os = "linux")`.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Raiz do sistema de arquivos usada em produção.
pub const SYSTEM_ROOT: &str = "/";

/// Junta `rel` (sem a barra inicial) à raiz.
pub fn join(root: &Path, rel: &str) -> PathBuf {
    root.join(rel.trim_start_matches('/'))
}

/// Conteúdo do arquivo sem espaços nas pontas. `None` se o arquivo não existe,
/// não pode ser lido ou está vazio.
pub fn read_trimmed(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Inteiro decimal do arquivo.
pub fn read_u64(path: &Path) -> Option<u64> {
    read_trimmed(path)?.parse().ok()
}

/// Inteiro em hexadecimal com prefixo `0x`, como `vendor` e `device` do PCI.
pub fn read_hex(path: &Path) -> Option<u32> {
    parse_hex(&read_trimmed(path)?)
}

pub fn parse_hex(raw: &str) -> Option<u32> {
    let digits = raw.trim().trim_start_matches("0x").trim_start_matches("0X");
    u32::from_str_radix(digits, 16).ok()
}

/// Entradas de `dir` cujo nome começa com `prefix` e termina num número,
/// ordenadas por esse número (`cpu2` antes de `cpu10`).
pub fn numbered_entries(dir: &Path, prefix: &str) -> Vec<(u32, PathBuf)> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut found: Vec<(u32, PathBuf)> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name();
            let index = name.to_str()?.strip_prefix(prefix)?.parse().ok()?;
            Some((index, entry.path()))
        })
        .collect();
    found.sort_by_key(|(index, _)| *index);
    found
}

/// Resultado de ler um arquivo que pode exigir root.
#[derive(Debug)]
pub enum Access<T> {
    Ok(T),
    Missing,
    Denied,
}

pub fn read_bytes(path: &Path) -> Access<Vec<u8>> {
    match fs::read(path) {
        Ok(bytes) => Access::Ok(bytes),
        Err(err) if err.kind() == io::ErrorKind::PermissionDenied => Access::Denied,
        Err(_) => Access::Missing,
    }
}

/// Caminho da pasta de fixtures do sysfs/procfs usada nos testes.
#[cfg(test)]
pub fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("linux")
        .join(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_valores_do_sysfs() {
        let root = fixture("amd-desktop");
        let device = join(&root, "/sys/class/drm/card0/device");
        assert_eq!(read_hex(&device.join("vendor")), Some(0x1002));
        assert_eq!(read_u64(&device.join("current_link_width")), Some(16));
        assert_eq!(
            read_trimmed(&device.join("current_link_speed")).as_deref(),
            Some("16.0 GT/s PCIe")
        );
        assert_eq!(read_trimmed(&device.join("nao_existe")), None);
    }

    #[test]
    fn entradas_numeradas_em_ordem_numerica() {
        let root = fixture("amd-desktop");
        let cpus = numbered_entries(&join(&root, "sys/devices/system/cpu"), "cpu");
        let ids: Vec<u32> = cpus.iter().map(|(i, _)| *i).collect();
        assert_eq!(ids, vec![0, 1, 2, 3, 10]);
    }

    #[test]
    fn hex_com_e_sem_prefixo() {
        assert_eq!(parse_hex("0x15bf"), Some(0x15BF));
        assert_eq!(parse_hex("10DE"), Some(0x10DE));
        assert_eq!(parse_hex("xyz"), None);
    }
}
