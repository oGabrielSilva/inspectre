use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use sysinfo::{CpuRefreshKind, RefreshKind, System};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;

use crate::error::InspectreError;
use crate::probes::bench::history::{new_entry_id, BenchHistoryEntry, BenchHistoryStore};
use crate::probes::bench::{self, BenchReport};

const HISTORY_FILE: &str = "bench-history.json";

/// Formulários de issue para enviar uma medição à tabela de referência, um
/// por idioma da interface. Endereços fixos: o frontend só escolhe o idioma,
/// nunca a URL que o app abre.
const REFERENCE_CONTRIBUTION_URL_PT: &str =
    "https://github.com/oGabrielSilva/inspectre/issues/new?template=bench-reference.yml";
const REFERENCE_CONTRIBUTION_URL_EN: &str =
    "https://github.com/oGabrielSilva/inspectre/issues/new?template=bench-reference-en.yml";

pub(crate) fn reference_contribution_url(locale: &str) -> &'static str {
    if locale.to_ascii_lowercase().starts_with("en") {
        REFERENCE_CONTRIBUTION_URL_EN
    } else {
        REFERENCE_CONTRIBUTION_URL_PT
    }
}

#[derive(Default)]
pub struct BenchState {
    running: AtomicBool,
    /// Serializa leitura e escrita do arquivo de histórico.
    history: Mutex<()>,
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
    let bench_app = app.clone();
    let report =
        tokio::task::spawn_blocking(move || bench::run_full_report(bench_app, duration_secs))
            .await
            .map_err(|e| InspectreError::Internal(e.to_string()))??;

    // Falha ao gravar o histórico não invalida o resultado: o bench já rodou.
    if let Err(err) = record_history(&app, &state, duration_secs, &report) {
        tracing::warn!(?err, "falha ao gravar o histórico do bench");
    }
    Ok(report)
}

/// Execuções gravadas nesta máquina, a mais recente primeiro.
#[tauri::command]
pub async fn bench_history(
    app: AppHandle,
    state: State<'_, BenchState>,
) -> Result<Vec<BenchHistoryEntry>, InspectreError> {
    let _lock = lock_history(&state)?;
    history_store(&app)?.list()
}

#[tauri::command]
pub async fn delete_bench_history_entry(
    app: AppHandle,
    state: State<'_, BenchState>,
    id: String,
) -> Result<bool, InspectreError> {
    let _lock = lock_history(&state)?;
    history_store(&app)?.remove(&id)
}

#[tauri::command]
pub async fn clear_bench_history(
    app: AppHandle,
    state: State<'_, BenchState>,
) -> Result<(), InspectreError> {
    let _lock = lock_history(&state)?;
    history_store(&app)?.clear()
}

/// Abre no navegador o formulário de contribuição da tabela de referência.
#[tauri::command]
pub async fn open_reference_contribution(
    app: AppHandle,
    locale: String,
) -> Result<(), InspectreError> {
    app.opener()
        .open_url(reference_contribution_url(&locale), None::<&str>)
        .map_err(|err| InspectreError::Internal(format!("falha ao abrir o navegador: {err}")))
}

fn record_history(
    app: &AppHandle,
    state: &BenchState,
    duration_secs: u64,
    report: &BenchReport,
) -> Result<(), InspectreError> {
    let now = chrono::Utc::now();
    let entry = BenchHistoryEntry {
        id: new_entry_id(now),
        recorded_at: now.to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        app_version: app.package_info().version.to_string(),
        cpu_name: cpu_brand(),
        duration_secs: duration_secs.clamp(1, 30),
        report: report.clone(),
    };
    let _lock = lock_history(state)?;
    history_store(app)?.append(entry)
}

fn lock_history(state: &BenchState) -> Result<std::sync::MutexGuard<'_, ()>, InspectreError> {
    state
        .history
        .lock()
        .map_err(|_| InspectreError::Internal("trava do histórico envenenada".to_string()))
}

fn history_store(app: &AppHandle) -> Result<BenchHistoryStore, InspectreError> {
    let dir: PathBuf = app
        .path()
        .app_data_dir()
        .map_err(|err| InspectreError::Internal(format!("pasta de dados indisponível: {err}")))?;
    Ok(BenchHistoryStore::new(dir.join(HISTORY_FILE)))
}

/// Nome comercial do processador, sem consultar WMI.
fn cpu_brand() -> String {
    let sys =
        System::new_with_specifics(RefreshKind::nothing().with_cpu(CpuRefreshKind::nothing()));
    sys.cpus()
        .first()
        .map(|cpu| cpu.brand().trim().to_string())
        .filter(|brand| !brand.is_empty())
        .unwrap_or_else(|| "?".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contribuicao_abre_o_modelo_de_issue_do_idioma() {
        for url in [REFERENCE_CONTRIBUTION_URL_PT, REFERENCE_CONTRIBUTION_URL_EN] {
            assert!(url.starts_with("https://github.com/oGabrielSilva/inspectre/issues/new?"));
        }
        assert!(reference_contribution_url("pt-BR").ends_with("template=bench-reference.yml"));
        assert!(reference_contribution_url("en").ends_with("template=bench-reference-en.yml"));
        assert!(reference_contribution_url("EN-us").ends_with("template=bench-reference-en.yml"));
        assert_eq!(
            reference_contribution_url("xx"),
            REFERENCE_CONTRIBUTION_URL_PT
        );
    }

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
