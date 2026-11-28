use tauri::{AppHandle, Emitter, State};

use crate::commands::live::LiveStream;
use crate::error::InspectreError;
use crate::probes::cpu::{self, CpuInfo, CpuSampler};

#[derive(Default)]
pub struct CpuLiveState(LiveStream);

#[tauri::command]
pub async fn cpu_info() -> Result<CpuInfo, InspectreError> {
    tokio::task::spawn_blocking(cpu::read_snapshot)
        .await
        .map_err(|e| InspectreError::Internal(e.to_string()))?
}

/// Inicia o stream `cpu:live` e devolve o id que o frontend passa no stop.
#[tauri::command]
pub fn start_cpu_live_stream(
    app: AppHandle,
    state: State<'_, CpuLiveState>,
    interval_ms: u64,
) -> u64 {
    state.0.spawn("cpu", interval_ms, move || {
        let mut sampler = CpuSampler::new();
        move || {
            let tick = sampler.tick();
            if let Err(err) = app.emit("cpu:live", tick) {
                tracing::warn!(?err, "falha ao emitir cpu:live");
            }
        }
    })
}

#[tauri::command]
pub fn stop_cpu_live_stream(state: State<'_, CpuLiveState>, stream_id: u64) {
    state.0.stop(stream_id);
}
