use std::path::PathBuf;

use chrono::Local;
use serde::Deserialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;
use tracing::info;
use ts_rs::TS;

use crate::error::InspectreError;
use crate::probes::os::{self, OsInfo};
use crate::util::saved_file::{ensure_extension, LastSaved};

/// Teto de tamanho do relatório recebido do frontend. Um relatório real tem
/// dezenas de KB; isto só barra um payload absurdo.
const MAX_REPORT_BYTES: usize = 8 * 1024 * 1024;

const FILE_STEM_MAX_LEN: usize = 48;
const FILE_STEM_FALLBACK: &str = "inspectre-report";
const FILTER_NAME_MAX_LEN: usize = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "lowercase")]
pub enum ReportFormat {
    Txt,
    Html,
    Json,
}

impl ReportFormat {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Txt => "txt",
            Self::Html => "html",
            Self::Json => "json",
        }
    }
}

#[derive(Default)]
pub struct ReportState {
    last_saved: LastSaved,
}

fn report_error(message: impl Into<String>) -> InspectreError {
    InspectreError::Probe {
        domain: "report".to_string(),
        message: message.into(),
    }
}

/// Nome sugerido no diálogo: o prefixo traduzido vindo do frontend, mais a
/// data e a extensão do formato.
pub(crate) fn default_file_name(stem: &str, format: ReportFormat, timestamp: &str) -> String {
    format!("{}-{timestamp}.{}", sanitize_stem(stem), format.extension())
}

/// O prefixo vira só `[a-z0-9-]`, sem separadores de caminho, com tamanho
/// limitado; vazio vira o padrão.
pub(crate) fn sanitize_stem(stem: &str) -> String {
    let mut out = String::with_capacity(stem.len());
    for ch in stem.chars().flat_map(char::to_lowercase) {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let limited: String = out
        .trim_matches('-')
        .chars()
        .take(FILE_STEM_MAX_LEN)
        .collect();
    let limited = limited.trim_end_matches('-');
    if limited.is_empty() {
        FILE_STEM_FALLBACK.to_string()
    } else {
        limited.to_string()
    }
}

/// Rótulo do tipo de arquivo no diálogo, traduzido pelo frontend. Sem
/// caracteres de controle e com tamanho limitado; vazio vira o formato.
pub(crate) fn sanitize_filter_name(name: &str, format: ReportFormat) -> String {
    let clean: String = name
        .chars()
        .filter(|ch| !ch.is_control())
        .take(FILTER_NAME_MAX_LEN)
        .collect();
    let clean = clean.trim();
    if clean.is_empty() {
        format.extension().to_uppercase()
    } else {
        clean.to_string()
    }
}

/// Sistema operacional, para o cabeçalho do relatório.
#[tauri::command]
pub async fn os_info() -> Result<OsInfo, InspectreError> {
    tokio::task::spawn_blocking(os::read_os_info)
        .await
        .map_err(|e| InspectreError::Internal(e.to_string()))
}

/// Abre o diálogo de salvar e grava o relatório já renderizado pelo frontend.
/// Retorna `None` quando o usuário cancela.
#[tauri::command]
pub async fn save_report(
    app: AppHandle,
    state: State<'_, ReportState>,
    format: ReportFormat,
    contents: String,
    file_stem: String,
    filter_name: String,
) -> Result<Option<String>, InspectreError> {
    if contents.len() > MAX_REPORT_BYTES {
        return Err(report_error("relatório grande demais"));
    }
    let webview = app
        .get_webview_window("main")
        .ok_or_else(|| report_error("janela principal não encontrada"))?;

    let timestamp = Local::now().format("%Y-%m-%d-%H%M%S").to_string();
    let default_name = default_file_name(&file_stem, format, &timestamp);
    let filter_name = sanitize_filter_name(&filter_name, format);
    let default_dir = app.path().document_dir().ok().map(|dir| {
        let inspectre = dir.join("Inspectre");
        if std::fs::create_dir_all(&inspectre).is_ok() {
            inspectre
        } else {
            dir
        }
    });

    let dialog_app = app.clone();
    let saved = tokio::task::spawn_blocking(move || -> Result<Option<PathBuf>, InspectreError> {
        let mut dialog = dialog_app
            .dialog()
            .file()
            .set_parent(&webview)
            .set_file_name(&default_name)
            .add_filter(&filter_name, &[format.extension()]);
        if let Some(dir) = default_dir {
            dialog = dialog.set_directory(dir);
        }
        let Some(target) = dialog.blocking_save_file() else {
            return Ok(None);
        };
        let target = target
            .into_path()
            .map_err(|err| report_error(format!("destino inválido: {err}")))?;
        let target = ensure_extension(target, format.extension());
        std::fs::write(&target, contents.as_bytes())
            .map_err(|err| report_error(format!("falha ao gravar: {err}")))?;
        info!("relatório salvo em {}", target.display());
        Ok(Some(target))
    })
    .await
    .map_err(|err| InspectreError::Internal(format!("task: {err}")))??;

    state.last_saved.remember(&saved);
    Ok(saved.map(|path| path.to_string_lossy().to_string()))
}

/// Abre no programa padrão o último relatório salvo nesta sessão.
#[tauri::command]
pub async fn open_last_report(
    app: AppHandle,
    state: State<'_, ReportState>,
) -> Result<(), InspectreError> {
    let path = state
        .last_saved
        .get()
        .ok_or_else(|| report_error("nenhum relatório salvo"))?;
    app.opener()
        .open_path(path.to_string_lossy(), None::<&str>)
        .map_err(|err| report_error(format!("falha ao abrir relatório: {err}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formato_vem_do_frontend_em_minusculas() {
        let format: ReportFormat = serde_json::from_str("\"html\"").unwrap();
        assert_eq!(format, ReportFormat::Html);
        assert!(serde_json::from_str::<ReportFormat>("\"exe\"").is_err());
    }

    #[test]
    fn cada_formato_tem_sua_extensao() {
        assert_eq!(ReportFormat::Txt.extension(), "txt");
        assert_eq!(ReportFormat::Html.extension(), "html");
        assert_eq!(ReportFormat::Json.extension(), "json");
    }

    #[test]
    fn nome_padrao_usa_o_prefixo_traduzido_com_data_e_extensao() {
        assert_eq!(
            default_file_name(
                "inspectre-relatorio",
                ReportFormat::Json,
                "2026-11-28-120000"
            ),
            "inspectre-relatorio-2026-11-28-120000.json"
        );
        assert_eq!(
            default_file_name("inspectre-report", ReportFormat::Txt, "2026-11-28-120000"),
            "inspectre-report-2026-11-28-120000.txt"
        );
    }

    #[test]
    fn prefixo_nao_aceita_caminho_nem_vazio() {
        assert_eq!(sanitize_stem("../../Windows/evil"), "windows-evil");
        assert_eq!(sanitize_stem(r"C:\tmp\x"), "c-tmp-x");
        assert_eq!(sanitize_stem("Relatório do PC"), "relat-rio-do-pc");
        assert_eq!(sanitize_stem(""), "inspectre-report");
        assert_eq!(sanitize_stem("../.."), "inspectre-report");
        assert_eq!(sanitize_stem(&"a".repeat(200)).len(), 48);
    }

    #[test]
    fn filtro_do_dialogo_usa_o_rotulo_traduzido() {
        assert_eq!(sanitize_filter_name("Texto", ReportFormat::Txt), "Texto");
        assert_eq!(sanitize_filter_name("Text", ReportFormat::Txt), "Text");
        assert_eq!(sanitize_filter_name(" \n\t", ReportFormat::Html), "HTML");
        assert_eq!(sanitize_filter_name("a\u{0}b", ReportFormat::Json), "ab");
        assert_eq!(
            sanitize_filter_name(&"x".repeat(100), ReportFormat::Json).len(),
            40
        );
    }
}
