use tauri::{AppHandle, Emitter, State};

use crate::commands::live::LiveStream;
use crate::error::InspectreError;
use crate::probes::memory::{self, MemoryInfo, MemorySampler};

#[derive(Default)]
pub struct MemoryLiveState(LiveStream);

#[tauri::command]
pub async fn memory_info() -> Result<MemoryInfo, InspectreError> {
    tokio::task::spawn_blocking(memory::read_snapshot)
        .await
        .map_err(|e| InspectreError::Internal(e.to_string()))?
}

/// Inicia o stream `memory:live` e devolve o id que o frontend passa no stop.
#[tauri::command]
pub fn start_memory_live_stream(
    app: AppHandle,
    state: State<'_, MemoryLiveState>,
    interval_ms: u64,
) -> u64 {
    state.0.spawn("memory", interval_ms, move || {
        let mut sampler = MemorySampler::new();
        move || {
            let tick = sampler.tick();
            tracing::trace!(?tick, "memory tick");
            if let Err(err) = app.emit("memory:live", tick) {
                tracing::warn!(?err, "falha ao emitir memory:live");
            }
        }
    })
}

#[tauri::command]
pub fn stop_memory_live_stream(state: State<'_, MemoryLiveState>, stream_id: u64) {
    state.0.stop(stream_id);
}
