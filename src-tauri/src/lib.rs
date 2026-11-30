mod commands;
mod error;
mod log;
mod probes;
mod util;

use commands::advanced::AdvancedState;
use commands::bench::BenchState;
use commands::capture::CaptureState;
use commands::cpu::CpuLiveState;
use commands::memory::MemoryLiveState;
use commands::report::ReportState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    log::init();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            app.manage(AdvancedState::load(app.handle()));
            Ok(())
        })
        .manage(BenchState::default())
        .manage(CaptureState::default())
        .manage(CpuLiveState::default())
        .manage(MemoryLiveState::default())
        .manage(ReportState::default())
        .invoke_handler(tauri::generate_handler![
            commands::about::third_party_notices,
            commands::advanced::advanced_snapshot,
            commands::advanced::advanced_status,
            commands::advanced::open_pawnio_site,
            commands::advanced::set_advanced_mode,
            commands::bench::bench_history,
            commands::bench::clear_bench_history,
            commands::bench::delete_bench_history_entry,
            commands::bench::open_reference_contribution,
            commands::bench::run_bench,
            commands::capture::capture_window,
            commands::capture::open_last_capture,
            commands::cpu::cpu_info,
            commands::cpu::start_cpu_live_stream,
            commands::cpu::stop_cpu_live_stream,
            commands::graphics::graphics_info,
            commands::lab::save_icon_source,
            commands::mainboard::mainboard_info,
            commands::memory::memory_info,
            commands::memory::start_memory_live_stream,
            commands::memory::stop_memory_live_stream,
            commands::report::open_last_report,
            commands::report::os_info,
            commands::report::save_report,
            commands::update::open_release_page,
        ])
        .run(tauri::generate_context!())
        .expect("falha ao iniciar Tauri");
}
