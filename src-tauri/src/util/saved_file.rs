//! Utilitários para arquivos que o usuário salva pelo diálogo nativo.

use std::path::PathBuf;
use std::sync::Mutex;

/// Garante que o destino termina na extensão pedida, sem trocar uma
/// extensão diferente (anexa em vez de substituir).
pub fn ensure_extension(path: PathBuf, extension: &str) -> PathBuf {
    let matches = path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case(extension));
    if matches {
        return path;
    }
    let mut raw = path.into_os_string();
    raw.push(".");
    raw.push(extension);
    PathBuf::from(raw)
}

/// Guarda o último arquivo salvo por um fluxo. O frontend só consegue abrir
/// esse arquivo, nunca um caminho arbitrário.
#[derive(Default)]
pub struct LastSaved(Mutex<Option<PathBuf>>);

impl LastSaved {
    pub fn remember(&self, path: &Option<PathBuf>) {
        if let Ok(mut guard) = self.0.lock() {
            guard.clone_from(path);
        }
    }

    pub fn get(&self) -> Option<PathBuf> {
        self.0.lock().ok().and_then(|guard| guard.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ensure_extension_adiciona_quando_falta() {
        assert_eq!(
            ensure_extension(PathBuf::from("C:/x/print"), "png"),
            PathBuf::from("C:/x/print.png")
        );
        assert_eq!(
            ensure_extension(PathBuf::from("C:/x/print.exe"), "png"),
            PathBuf::from("C:/x/print.exe.png")
        );
        assert_eq!(
            ensure_extension(PathBuf::from("C:/x/relatorio.txt"), "html"),
            PathBuf::from("C:/x/relatorio.txt.html")
        );
    }

    #[test]
    fn ensure_extension_preserva_a_extensao_certa() {
        assert_eq!(
            ensure_extension(PathBuf::from("C:/x/print.PNG"), "png"),
            PathBuf::from("C:/x/print.PNG")
        );
        assert_eq!(
            ensure_extension(PathBuf::from("C:/x/r.json"), "json"),
            PathBuf::from("C:/x/r.json")
        );
    }

    #[test]
    fn last_saved_lembra_o_ultimo() {
        let saved = LastSaved::default();
        assert!(saved.get().is_none());
        saved.remember(&Some(PathBuf::from("a.txt")));
        saved.remember(&Some(PathBuf::from("b.txt")));
        assert_eq!(saved.get(), Some(PathBuf::from("b.txt")));
        saved.remember(&None);
        assert!(saved.get().is_none());
    }
}
