//! Preferência do modo avançado, persistida num JSON na pasta de
//! configuração do app. Sem arquivo, ou com arquivo ilegível, o modo fica
//! desligado.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedSettings {
    #[serde(default)]
    pub enabled: bool,
}

pub const FILE_NAME: &str = "advanced-mode.json";

pub fn path_in(dir: &Path) -> PathBuf {
    dir.join(FILE_NAME)
}

pub fn load(path: &Path) -> AdvancedSettings {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

pub fn save(path: &Path, settings: AdvancedSettings) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let raw = serde_json::to_string_pretty(&settings).map_err(std::io::Error::other)?;
    std::fs::write(path, raw)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("inspectre-advanced-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn sem_arquivo_fica_desligado() {
        let dir = temp_dir("vazio");
        assert_eq!(load(&path_in(&dir)), AdvancedSettings { enabled: false });
    }

    #[test]
    fn arquivo_corrompido_fica_desligado() {
        let dir = temp_dir("corrompido");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(path_in(&dir), "{enabled: true").unwrap();
        assert!(!load(&path_in(&dir)).enabled);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn salva_e_le_de_volta() {
        let dir = temp_dir("roundtrip");
        let path = path_in(&dir.join("sub"));
        save(&path, AdvancedSettings { enabled: true }).unwrap();
        assert!(load(&path).enabled);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
