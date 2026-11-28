use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, State};

use crate::error::InspectreError;
use crate::probes::bench::{self, BenchReport};

#[derive(Default)]
pub struct BenchState {
    running: AtomicBool,
}

/// Marca o bench como em execução enquanto vive; solta a trava no drop,
/// inclusive se o bench entrar em pânico.
struct RunningGuard<'a>(&'a AtomicBool);

impl<'a> RunningGuard<'a> {
    fn try_acquire(flag: &'a AtomicBool) -> Option<Self> {
        flag.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .ok()
            .map(|_| Self(flag))
    }
}

impl Drop for RunningGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

#[tauri::command]
pub async fn run_bench(
    app: AppHandle,
    state: State<'_, BenchState>,
    duration_secs: u64,
) -> Result<BenchReport, InspectreError> {
    let _guard = RunningGuard::try_acquire(&state.running).ok_or_else(|| InspectreError::Busy {
        task: "bench".to_string(),
    })?;
    tokio::task::spawn_blocking(move || bench::run_full_report(app, duration_secs))
        .await
        .map_err(|e| InspectreError::Internal(e.to_string()))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segunda_execucao_e_recusada_ate_a_primeira_terminar() {
        let flag = AtomicBool::new(false);
        let first = RunningGuard::try_acquire(&flag);
        assert!(first.is_some());
        assert!(RunningGuard::try_acquire(&flag).is_none());
        drop(first);
        assert!(RunningGuard::try_acquire(&flag).is_some());
    }
}
