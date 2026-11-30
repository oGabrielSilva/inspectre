use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

use crate::error::InspectreError;

/// Prefixo fixo das páginas de release. O frontend só informa a tag que o
/// GitHub devolveu; a URL aberta é montada aqui.
const RELEASE_TAG_URL: &str = "https://github.com/oGabrielSilva/inspectre/releases/tag/";

/// URL da página da release, ou None se a tag não parecer uma versão
/// (`v0.4.0`, `0.4.0`, `v1.0.0-rc.1`). Barra, `?`, `#`, `..` e espaços ficam
/// de fora, então a URL não sai do repositório.
pub(crate) fn release_page_url(tag: &str) -> Option<String> {
    let version = tag.strip_prefix(['v', 'V']).unwrap_or(tag);
    let starts_with_digit = version.chars().next().is_some_and(|c| c.is_ascii_digit());
    let safe = version
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+'));
    if tag.len() > 64 || !starts_with_digit || !safe || version.contains("..") {
        return None;
    }
    Some(format!("{RELEASE_TAG_URL}{tag}"))
}

/// Abre no navegador a página da release com a versão nova.
#[tauri::command]
pub async fn open_release_page(app: AppHandle, tag: String) -> Result<(), InspectreError> {
    let url = release_page_url(&tag)
        .ok_or_else(|| InspectreError::Internal(format!("tag de release inválida: {tag:?}")))?;
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|err| InspectreError::Internal(format!("falha ao abrir o navegador: {err}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monta_a_pagina_da_release_a_partir_da_tag() {
        assert_eq!(
            release_page_url("v0.4.0").as_deref(),
            Some("https://github.com/oGabrielSilva/inspectre/releases/tag/v0.4.0")
        );
        assert_eq!(
            release_page_url("0.10.0").as_deref(),
            Some("https://github.com/oGabrielSilva/inspectre/releases/tag/0.10.0")
        );
        assert!(release_page_url("v1.0.0-rc.1").is_some());
    }

    #[test]
    fn recusa_tag_que_nao_e_versao_ou_sairia_do_repositorio() {
        for tag in [
            "",
            "v",
            "latest",
            "v0.4.0/../../evil",
            "../x",
            "v0.4.0?x=1",
            "v0.4.0#a",
            "v0.4.0 ",
            "0..4",
            "https://evil.example/",
        ] {
            assert_eq!(release_page_url(tag), None, "{tag:?}");
        }
        assert_eq!(release_page_url(&format!("v{}", "1".repeat(80))), None);
    }
}
