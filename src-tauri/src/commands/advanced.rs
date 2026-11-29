use std::path::PathBuf;
use std::sync::Mutex;

use tauri::{AppHandle, Manager, State};

use crate::error::InspectreError;
use crate::probes::advanced::settings::{self, AdvancedSettings};
use crate::probes::advanced::{self, AdvancedSnapshot, AdvancedStatus};

/// Preferência do modo avançado. Começa desligada e só liga por ação
/// explícita do usuário (`set_advanced_mode`).
#[derive(Default)]
pub struct AdvancedState {
    settings: Mutex<AdvancedSettings>,
    path: Mutex<Option<PathBuf>>,
}

impl AdvancedState {
    /// Carrega a preferência salva. Sem pasta de configuração, fica
    /// desligado e não persiste.
    pub fn load(app: &AppHandle) -> Self {
        let path = app
            .path()
            .app_config_dir()
            .map(|dir| settings::path_in(&dir))
            .map_err(|err| tracing::warn!(?err, "pasta de configuração indisponível"))
            .ok();
        let loaded = path.as_deref().map(settings::load).unwrap_or_default();
        Self {
            settings: Mutex::new(loaded),
            path: Mutex::new(path),
        }
    }

    fn enabled(&self) -> bool {
        self.settings
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .enabled
    }
}

#[tauri::command]
pub async fn advanced_status(
    state: State<'_, AdvancedState>,
) -> Result<AdvancedStatus, InspectreError> {
    let enabled = state.enabled();
    tokio::task::spawn_blocking(move || advanced::status(enabled))
        .await
        .map_err(|e| InspectreError::Internal(e.to_string()))
}

#[tauri::command]
pub async fn set_advanced_mode(
    state: State<'_, AdvancedState>,
    enabled: bool,
) -> Result<AdvancedStatus, InspectreError> {
    {
        let mut current = state.settings.lock().unwrap_or_else(|e| e.into_inner());
        current.enabled = enabled;
        let path = state.path.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(path) = path.as_deref() {
            settings::save(path, *current)?;
        }
    }
    tracing::info!(enabled, "modo avançado alterado pelo usuário");
    advanced_status(state).await
}

#[tauri::command]
pub async fn advanced_snapshot(
    state: State<'_, AdvancedState>,
) -> Result<AdvancedSnapshot, InspectreError> {
    if !state.enabled() {
        return Err(InspectreError::AdvancedDisabled);
    }
    tokio::task::spawn_blocking(advanced::read_snapshot)
        .await
        .map_err(|e| InspectreError::Internal(e.to_string()))?
}

/// Página oficial do PawnIO. O link é fixo no backend: o frontend não escolhe
/// a URL aberta.
pub const PAWNIO_SITE: &str = "https://pawnio.eu/";

#[tauri::command]
pub fn open_pawnio_site(app: AppHandle) -> Result<(), InspectreError> {
    use tauri_plugin_opener::OpenerExt;
    app.opener()
        .open_url(PAWNIO_SITE, None::<&str>)
        .map_err(|e| InspectreError::Internal(e.to_string()))
}
