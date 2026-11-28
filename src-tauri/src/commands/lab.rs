use std::path::PathBuf;

use crate::error::InspectreError;

/// Ferramenta de desenvolvimento da aba Lab: grava o source do ícone dentro
/// de `src-tauri/icons`. Só existe em build de debug; em release o comando
/// recusa a chamada, porque `CARGO_MANIFEST_DIR` aponta para a máquina que
/// compilou o binário.
#[tauri::command]
pub async fn save_icon_source(bytes: Vec<u8>) -> Result<String, InspectreError> {
    if !cfg!(debug_assertions) {
        return Err(InspectreError::Internal(
            "save_icon_source só está disponível em build de desenvolvimento".to_string(),
        ));
    }

    let path = tokio::task::spawn_blocking(move || -> Result<PathBuf, InspectreError> {
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let icons_dir = manifest_dir.join("icons");
        std::fs::create_dir_all(&icons_dir)?;
        let target = icons_dir.join("icon-source.png");
        std::fs::write(&target, &bytes)?;
        Ok(target)
    })
    .await
    .map_err(|e| InspectreError::Internal(e.to_string()))??;

    Ok(path.to_string_lossy().to_string())
}
