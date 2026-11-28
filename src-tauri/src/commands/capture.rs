use std::path::PathBuf;
use std::sync::Mutex;

use chrono::Local;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;
use tracing::info;
use xcap::Monitor;

use crate::error::InspectreError;

const SECTION_MAX_LEN: usize = 32;
const SECTION_FALLBACK: &str = "captura";

/// Guarda o último arquivo salvo pela captura. O frontend só consegue abrir
/// esse arquivo, nunca um caminho arbitrário.
#[derive(Default)]
pub struct CaptureState {
    last_saved: Mutex<Option<PathBuf>>,
}

fn capture_error(message: impl Into<String>) -> InspectreError {
    InspectreError::Capture {
        message: message.into(),
    }
}

/// Captura a área interna da janela, abre o diálogo de salvar e grava o PNG
/// no destino escolhido. Retorna `None` quando o usuário cancela.
#[tauri::command]
pub async fn capture_window(
    app: AppHandle,
    state: State<'_, CaptureState>,
    section: String,
) -> Result<Option<String>, InspectreError> {
    let webview = app
        .get_webview_window("main")
        .ok_or_else(|| capture_error("janela principal não encontrada"))?;
    let position = webview
        .inner_position()
        .map_err(|err| capture_error(format!("posição da janela indisponível: {err}")))?;
    let size = webview
        .inner_size()
        .map_err(|err| capture_error(format!("tamanho da janela indisponível: {err}")))?;

    let win_x = position.x;
    let win_y = position.y;
    let win_w = size.width as i32;
    let win_h = size.height as i32;

    if win_w <= 0 || win_h <= 0 {
        return Err(capture_error(format!(
            "dimensões inválidas: {win_w}x{win_h}"
        )));
    }

    let section = sanitize_section(&section);
    let timestamp = Local::now().format("%Y-%m-%d-%H%M%S").to_string();
    let default_name = format!("inspectre-{section}-{timestamp}.png");
    let default_dir = app.path().picture_dir().ok().map(|dir| {
        let inspectre = dir.join("Inspectre");
        if std::fs::create_dir_all(&inspectre).is_ok() {
            inspectre
        } else {
            dir
        }
    });

    let dialog_app = app.clone();
    let saved = tokio::task::spawn_blocking(move || -> Result<Option<PathBuf>, InspectreError> {
        let image = capture_region(win_x, win_y, win_w, win_h)?;

        let mut dialog = dialog_app
            .dialog()
            .file()
            .set_parent(&webview)
            .set_file_name(&default_name)
            .add_filter("PNG", &["png"]);
        if let Some(dir) = default_dir {
            dialog = dialog.set_directory(dir);
        }
        let Some(target) = dialog.blocking_save_file() else {
            return Ok(None);
        };
        let target = target
            .into_path()
            .map_err(|err| capture_error(format!("destino inválido: {err}")))?;
        let target = ensure_png_extension(target);

        image
            .save_with_format(&target, image::ImageFormat::Png)
            .map_err(|err| capture_error(format!("falha ao salvar PNG: {err}")))?;
        info!("captura salva em {}", target.display());
        Ok(Some(target))
    })
    .await
    .map_err(|err| InspectreError::Internal(format!("task: {err}")))??;

    if let Ok(mut guard) = state.last_saved.lock() {
        guard.clone_from(&saved);
    }

    Ok(saved.map(|path| path.to_string_lossy().to_string()))
}

/// Abre no visualizador padrão a última captura salva nesta sessão.
#[tauri::command]
pub async fn open_last_capture(
    app: AppHandle,
    state: State<'_, CaptureState>,
) -> Result<(), InspectreError> {
    let path = state
        .last_saved
        .lock()
        .ok()
        .and_then(|guard| guard.clone())
        .ok_or_else(|| capture_error("nenhuma captura salva"))?;
    app.opener()
        .open_path(path.to_string_lossy(), None::<&str>)
        .map_err(|err| capture_error(format!("falha ao abrir captura: {err}")))
}

fn capture_region(
    win_x: i32,
    win_y: i32,
    win_w: i32,
    win_h: i32,
) -> Result<image::RgbaImage, InspectreError> {
    let center_x = win_x + win_w / 2;
    let center_y = win_y + win_h / 2;

    let monitor = Monitor::from_point(center_x, center_y)
        .map_err(|err| capture_error(format!("falha ao localizar monitor: {err}")))?;

    let mon_x = monitor
        .x()
        .map_err(|err| capture_error(format!("monitor.x falhou: {err}")))?;
    let mon_y = monitor
        .y()
        .map_err(|err| capture_error(format!("monitor.y falhou: {err}")))?;

    let rel_x = (win_x - mon_x).max(0) as u32;
    let rel_y = (win_y - mon_y).max(0) as u32;

    monitor
        .capture_region(rel_x, rel_y, win_w as u32, win_h as u32)
        .map_err(|err| capture_error(format!("captura da região falhou: {err}")))
}

/// Normaliza o id da seção para uso em nome de arquivo: só `[a-z0-9-]`,
/// sem separadores de caminho, com tamanho limitado.
pub(crate) fn sanitize_section(section: &str) -> String {
    let mut out = String::with_capacity(section.len());
    for ch in section.chars().flat_map(char::to_lowercase) {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let trimmed = out.trim_matches('-');
    let limited: String = trimmed.chars().take(SECTION_MAX_LEN).collect();
    let limited = limited.trim_end_matches('-');
    if limited.is_empty() {
        SECTION_FALLBACK.to_string()
    } else {
        limited.to_string()
    }
}

/// Garante que o destino termina em `.png`, sem trocar uma extensão
/// diferente (anexa em vez de substituir).
pub(crate) fn ensure_png_extension(path: PathBuf) -> PathBuf {
    let is_png = path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("png"));
    if is_png {
        return path;
    }
    let mut raw = path.into_os_string();
    raw.push(".png");
    PathBuf::from(raw)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_section_mantem_ids_validos() {
        assert_eq!(sanitize_section("cpu"), "cpu");
        assert_eq!(sanitize_section("mainboard"), "mainboard");
    }

    #[test]
    fn sanitize_section_remove_separadores_de_caminho() {
        assert_eq!(sanitize_section("../../Windows/x"), "windows-x");
        assert_eq!(sanitize_section(r"..\..\evil"), "evil");
        assert_eq!(sanitize_section(r"C:\tmp"), "c-tmp");
    }

    #[test]
    fn sanitize_section_vazio_vira_padrao() {
        assert_eq!(sanitize_section(""), "captura");
        assert_eq!(sanitize_section("../.."), "captura");
    }

    #[test]
    fn sanitize_section_limita_tamanho() {
        let longo = "a".repeat(200);
        assert_eq!(sanitize_section(&longo).len(), 32);
    }

    #[test]
    fn ensure_png_extension_adiciona_quando_falta() {
        assert_eq!(
            ensure_png_extension(PathBuf::from("C:/x/print")),
            PathBuf::from("C:/x/print.png")
        );
        assert_eq!(
            ensure_png_extension(PathBuf::from("C:/x/print.exe")),
            PathBuf::from("C:/x/print.exe.png")
        );
    }

    #[test]
    fn ensure_png_extension_preserva_png() {
        assert_eq!(
            ensure_png_extension(PathBuf::from("C:/x/print.PNG")),
            PathBuf::from("C:/x/print.PNG")
        );
    }
}
