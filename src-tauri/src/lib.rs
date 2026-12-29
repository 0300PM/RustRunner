pub mod config;
pub mod core;
pub mod analyzer;
pub mod automation;
pub mod benchmark;
pub mod database;
pub mod debugger;
pub mod monitor;
pub mod perflab;
pub mod plugins;
pub mod project;
pub mod reports;
pub mod process;
pub mod runners;
pub mod security;
pub mod testlab;
pub mod ui;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let handle = app.handle();
            let state = ui::state::AppState::new(handle)?;
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            ui::commands::run_code,
            ui::commands::build_code,
            ui::commands::cancel_run,
            ui::commands::stop_run,
            ui::commands::run_benchmark,
            ui::commands::run_tests,
            ui::commands::analyze_code,
            ui::commands::list_snippets,
            ui::commands::list_shortcuts,
            ui::commands::save_shortcut,
            ui::commands::reset_shortcuts,
            ui::commands::record_benchmark_trend,
            ui::commands::list_benchmark_trends,
            ui::commands::editor_diagnostics,
            ui::commands::debug_capability,
            ui::commands::debug_start,
            ui::commands::debug_step,
            ui::commands::debug_continue,
            ui::commands::debug_stop,
            ui::commands::create_config_backup,
            ui::commands::list_config_backups,
            ui::commands::restore_config_backup,
            ui::commands::run_perflab,
            ui::commands::run_pipeline,
            ui::commands::load_pipeline,
            ui::commands::save_pipeline,
            ui::commands::run_load_test,
            ui::commands::performance_dashboard,
            ui::commands::load_schedule,
            ui::commands::save_schedule,
            ui::commands::run_due_schedules,
            ui::commands::watch_snapshot,
            ui::commands::watch_once,
            ui::commands::search_in_project,
            ui::commands::list_palette_commands,
            ui::commands::list_benchmark_sets,
            ui::commands::delete_benchmark_set,
            ui::commands::compare_benchmarks,
            ui::commands::analyze_project,
            ui::commands::save_project_profile,
            ui::commands::run_project_command,
            ui::commands::list_plugins,
            ui::commands::install_plugin,
            ui::commands::list_security_profiles,
            ui::commands::sample_process_tree,
            ui::commands::list_toolchains,
            ui::commands::list_plugin_languages,
            ui::commands::get_settings,
            ui::commands::update_settings,
            ui::commands::list_history,
            ui::commands::delete_history_entry,
            ui::commands::clear_history,
            ui::commands::export_benchmark,
            ui::commands::read_text_file,
            ui::commands::write_text_file,
            ui::commands::list_directory,
            ui::commands::detect_language
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
