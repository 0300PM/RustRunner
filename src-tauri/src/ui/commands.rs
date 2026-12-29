use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tauri::State;

use crate::benchmark::{self, BenchmarkRequest, BenchmarkResult};
use crate::config::Settings;
use crate::core::executor::{self, ExecutionResult};
use crate::database::{HistoryFilter, RunRecord};
use crate::process::RunRequest;
use crate::runners::{self, ToolchainStatus};
use crate::security::SecurityProfile;
use crate::testlab::runner::TestLabRequest;
use crate::testlab::TestSuiteResult;
use crate::ui::state::AppState;

type CmdResult<T> = Result<T, String>;

fn to_string_err<E: std::fmt::Display>(err: E) -> String {
    err.to_string()
}

#[tauri::command]
pub async fn run_code(
    state: State<'_, Arc<AppState>>,
    request: RunRequest,
) -> CmdResult<ExecutionResult> {
    let compiler_paths = state.settings().compiler_paths;
    let registry = state.registry.clone();
    let plugin_language = crate::plugins::language::plugin_languages(&crate::plugins::loader::list_plugins(None))
        .into_iter()
        .find(|l| l.id == request.language);
    let result = match plugin_language {
        Some(language) => {
            executor::run_plugin(registry, request, &language, &compiler_paths)
                .await
                .map_err(to_string_err)?
        }
        None => executor::run(registry, request, &compiler_paths)
            .await
            .map_err(to_string_err)?,
    };
    let summary = executor::summarize(&result);
    let _ = state.database.insert_run(&summary);
    Ok(result)
}

#[tauri::command]
pub async fn build_code(
    state: State<'_, Arc<AppState>>,
    request: RunRequest,
) -> CmdResult<ExecutionResult> {
    let compiler_paths = state.settings().compiler_paths;
    let language = runners::Language::from_id(&request.language).map_err(to_string_err)?;
    let artifacts =
        executor::prepare(language, &request.code, request.file_name.as_deref(), &compiler_paths)
            .map_err(to_string_err)?;
    let compile = executor::compile_artifacts(&artifacts)
        .await
        .map_err(to_string_err)?;
    Ok(ExecutionResult {
        run_id: uuid::Uuid::new_v4().to_string(),
        language: language.id().to_string(),
        file_name: artifacts
            .source_path
            .file_name()
            .map(|f| f.to_string_lossy().to_string())
            .unwrap_or_default(),
        compile: compile.clone(),
        output: None,
        success: compile.as_ref().map(|c| c.success).unwrap_or(true),
        error: None,
    })
}

#[tauri::command]
pub async fn cancel_run(state: State<'_, Arc<AppState>>, run_id: Option<u64>) -> CmdResult<bool> {
    if let Some(id) = run_id {
        return Ok(state.registry.cancel(id));
    }
    let cancelled = state.registry.active_count() > 0;
    state.registry.cancel_all();
    Ok(cancelled)
}

#[tauri::command]
pub fn stop_run(state: State<'_, Arc<AppState>>) -> bool {
    let cancelled = state.registry.active_count() > 0;
    state.registry.cancel_all();
    cancelled
}

#[tauri::command]
pub async fn run_benchmark(
    state: State<'_, Arc<AppState>>,
    request: BenchmarkRequest,
) -> CmdResult<BenchmarkResult> {
    let compiler_paths = state.settings().compiler_paths;
    let result = benchmark::run_benchmark(state.registry.clone(), request, &compiler_paths)
        .await
        .map_err(to_string_err)?;
    let _ = state.database.save_benchmark_set(&result);
    Ok(result)
}

#[tauri::command]
pub async fn run_tests(
    state: State<'_, Arc<AppState>>,
    request: TestLabRequest,
) -> CmdResult<TestSuiteResult> {
    let compiler_paths = state.settings().compiler_paths;
    crate::testlab::runner::run_suite(state.registry.clone(), request, &compiler_paths)
        .await
        .map_err(to_string_err)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyzeRequest {
    pub language: String,
    pub code: String,
    pub file_name: Option<String>,
}

#[tauri::command]
pub async fn analyze_code(
    state: State<'_, Arc<AppState>>,
    request: AnalyzeRequest,
) -> CmdResult<crate::analyzer::AnalysisReport> {
    let language = runners::Language::from_id(&request.language).map_err(to_string_err)?;
    let compiler_paths = state.settings().compiler_paths;
    let artifacts = executor::prepare(
        language,
        &request.code,
        request.file_name.as_deref(),
        &compiler_paths,
    )
    .map_err(to_string_err)?;
    crate::analyzer::tools::analyze(language, &request.code, &artifacts.source_path, 60_000)
        .await
        .map_err(to_string_err)
}

#[tauri::command]
pub fn list_shortcuts(state: State<'_, Arc<AppState>>) -> Vec<crate::config::shortcuts::Shortcut> {
    let settings = state.settings();
    crate::config::shortcuts::merge(&settings.shortcuts)
        .into_iter()
        .map(|(action, keys)| crate::config::shortcuts::Shortcut { action, keys })
        .collect()
}

#[tauri::command]
pub fn save_shortcut(
    state: State<'_, Arc<AppState>>,
    action: String,
    keys: String,
) -> CmdResult<Vec<crate::config::shortcuts::Shortcut>> {
    let normalized = crate::config::shortcuts::normalize(&keys).map_err(to_string_err)?;
    let mut settings = state.settings();
    settings.shortcuts.insert(action, normalized);
    let conflicts = crate::config::shortcuts::conflicts(&crate::config::shortcuts::merge(&settings.shortcuts));
    if !conflicts.is_empty() {
        return Err(format!("kolizja skrótów: {}", conflicts.join("; ")));
    }
    state.update_settings(settings.clone()).map_err(to_string_err)?;
    Ok(crate::config::shortcuts::merge(&settings.shortcuts)
        .into_iter()
        .map(|(action, keys)| crate::config::shortcuts::Shortcut { action, keys })
        .collect())
}

#[tauri::command]
pub fn reset_shortcuts(state: State<'_, Arc<AppState>>) -> CmdResult<Vec<crate::config::shortcuts::Shortcut>> {
    let mut settings = state.settings();
    settings.shortcuts.clear();
    state.update_settings(settings).map_err(to_string_err)?;
    Ok(crate::config::shortcuts::default_shortcuts()
        .into_iter()
        .map(|(action, keys)| crate::config::shortcuts::Shortcut { action, keys })
        .collect())
}

#[tauri::command]
pub fn record_benchmark_trend(
    language: String,
    file_name: String,
    median_ms: f64,
    peak_memory_mb: f64,
) -> CmdResult<crate::benchmark::trend::TrendReport> {
    let point = crate::benchmark::trend::TrendPoint {
        label: chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        median_ms,
        peak_memory_mb,
    };
    let report = crate::benchmark::trend::build_trend(&language, &file_name, vec![point]);
    let path = crate::database::database_path()
        .parent()
        .map(|p| p.join("benchmark-trends.json"))
        .unwrap_or_else(|| std::path::PathBuf::from("benchmark-trends.json"));
    crate::benchmark::trend::record_trend(&path, &report).map_err(to_string_err)?;
    Ok(report)
}

#[tauri::command]
pub fn list_benchmark_trends() -> Vec<crate::benchmark::trend::TrendReport> {
    let path = crate::database::database_path()
        .parent()
        .map(|p| p.join("benchmark-trends.json"))
        .unwrap_or_else(|| std::path::PathBuf::from("benchmark-trends.json"));
    crate::benchmark::trend::load_trends(&path)
}

#[tauri::command]
pub fn editor_diagnostics(path: String, content: String) -> CmdResult<Vec<crate::core::diagnostics::EditorDiagnostic>> {
    let query = crate::core::search::SearchQuery {
        text: "TODO".to_string(),
        case_sensitive: true,
        max_results: Some(200),
        file_extension: None,
    };
    crate::core::diagnostics::collect(std::path::Path::new(&path), &content, &query)
        .map_err(to_string_err)
}

#[tauri::command]
pub fn debug_capability(language: String) -> CmdResult<crate::debugger::paths::DebugCapability> {
    let lang = runners::Language::from_id(&language).map_err(to_string_err)?;
    Ok(crate::debugger::paths::capability(lang))
}

#[tauri::command]
pub async fn debug_start(
    state: State<'_, Arc<AppState>>,
    code: String,
    language: Option<String>,
    file_name: Option<String>,
    breakpoints: Vec<u32>,
) -> CmdResult<crate::debugger::session::DebugSnapshot> {
    let compiler_paths = state.settings().compiler_paths;
    let lang = match language.as_deref() {
        Some(id) => runners::Language::from_id(id).map_err(to_string_err)?,
        None => runners::Language::Python,
    };

    let (session, snapshot) = match lang {
        runners::Language::Python => {
            let artifacts = executor::prepare(
                runners::Language::Python,
                &code,
                file_name.as_deref(),
                &compiler_paths,
            )
            .map_err(to_string_err)?;
            let python = runners::resolve_tool(
                runners::Language::Python,
                &compiler_paths,
                &runners::candidate_tools(runners::Language::Python),
            )
            .ok_or_else(|| "nie znaleziono Pythona".to_string())?;
            let mut session = crate::debugger::session::DebugSession::start(
                &python.to_string_lossy(),
                &artifacts.source_path,
            )
            .await
            .map_err(to_string_err)?;
            let bps = session
                .set_breakpoints(&artifacts.source_path, &breakpoints)
                .await
                .map_err(to_string_err)?;
            session.configuration_done().await.map_err(to_string_err)?;
            let snapshot = session.wait_stopped(20_000).await.map_err(to_string_err)?;
            (
                crate::debugger::native::AnySession::Python(session),
                crate::debugger::session::DebugSnapshot {
                    breakpoints: bps,
                    ..snapshot
                },
            )
        }
        other => {
            let adapter = crate::debugger::paths::resolve_adapter(other)
                .ok_or_else(|| {
                    format!(
                        "brak adaptera DAP dla języka {} — zainstaluj {}",
                        other.display_name(),
                        crate::debugger::paths::candidate_adapter_programs(other).join(" lub ")
                    )
                })?;
            let kind = match other {
                runners::Language::Go => crate::debugger::native::NativeKind::Go,
                _ => crate::debugger::native::NativeKind::Native,
            };
            let artifacts = executor::prepare(other, &code, file_name.as_deref(), &compiler_paths)
                .map_err(to_string_err)?;
            let program = match (&artifacts.plan.output_path, kind) {
                (Some(path), _) => path.clone(),
                (None, _) => std::path::PathBuf::from(&artifacts.plan.runtime_program),
            };
            let args = artifacts.plan.runtime_args.clone();
            let mut session = crate::debugger::native::NativeSession::start(
                &adapter,
                kind,
                &program,
                &args,
                &artifacts.source_path,
                breakpoints.is_empty(),
            )
            .await
            .map_err(to_string_err)?;
            let bps = session
                .set_breakpoints(&artifacts.source_path, &breakpoints)
                .await
                .map_err(to_string_err)?;
            session.configuration_done().await.map_err(to_string_err)?;
            let snapshot = session.wait_stopped(20_000).await.map_err(to_string_err)?;
            (
                crate::debugger::native::AnySession::Native(session),
                crate::debugger::session::DebugSnapshot {
                    breakpoints: bps,
                    ..snapshot
                },
            )
        }
    };

    let mut guard = state.debug_session.lock().await;
    *guard = Some(session);
    Ok(snapshot)
}

#[tauri::command]
pub async fn debug_step(
    state: State<'_, Arc<AppState>>,
    kind: String,
) -> CmdResult<crate::debugger::session::DebugSnapshot> {
    let mut guard = state.debug_session.lock().await;
    let session = guard
        .as_mut()
        .ok_or_else(|| "brak aktywnej sesji debugowania".to_string())?;
    match kind.as_str() {
        "over" => session.step_over(20_000).await.map_err(to_string_err),
        "into" => session.step_into(20_000).await.map_err(to_string_err),
        "out" => session.step_out(20_000).await.map_err(to_string_err),
        other => Err(format!("nieznany krok debugowania: {other}")),
    }
}

#[tauri::command]
pub async fn debug_continue(
    state: State<'_, Arc<AppState>>,
) -> CmdResult<crate::debugger::session::DebugSnapshot> {
    let mut guard = state.debug_session.lock().await;
    let session = guard
        .as_mut()
        .ok_or_else(|| "brak aktywnej sesji debugowania".to_string())?;
    session.resume(20_000).await.map_err(to_string_err)
}

#[tauri::command]
pub async fn debug_stop(state: State<'_, Arc<AppState>>) -> CmdResult<()> {
    let mut guard = state.debug_session.lock().await;
    if let Some(mut session) = guard.take() {
        session.stop().await;
    }
    Ok(())
}

#[tauri::command]
pub fn create_config_backup(state: State<'_, Arc<AppState>>) -> CmdResult<String> {
    let base = crate::database::database_path()
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    crate::config::backup::create_backup(&base, &state.settings())
        .map(|p| p.to_string_lossy().to_string())
        .map_err(to_string_err)
}

#[tauri::command]
pub fn list_config_backups() -> Vec<String> {
    let base = crate::database::database_path()
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    crate::config::backup::list_backups(&base)
        .into_iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect()
}

#[tauri::command]
pub fn restore_config_backup(
    state: State<'_, Arc<AppState>>,
    path: String,
) -> CmdResult<crate::config::Settings> {
    let settings = crate::config::backup::restore_backup(std::path::Path::new(&path))
        .map_err(to_string_err)?;
    state.update_settings(settings.clone()).map_err(to_string_err)?;
    Ok(settings)
}

#[tauri::command]
pub async fn run_perflab(
    state: State<'_, Arc<AppState>>,
    language: String,
    code: String,
    variants: Vec<crate::perflab::VariantConfig>,
    repetitions: u32,
    timeout_ms: u64,
) -> CmdResult<crate::perflab::VariantComparison> {
    let lang = runners::Language::from_id(&language).map_err(to_string_err)?;
    let compiler_paths = state.settings().compiler_paths;
    let artifacts = executor::prepare(lang, &code, None, &compiler_paths).map_err(to_string_err)?;
    let mut results = Vec::new();

    for variant in &variants {
        let output_bin = artifacts.temp_dir.path().join("variant_bin");
        let source = artifacts.source_path.to_string_lossy().to_string();
        let command = crate::perflab::build_command(
            variant,
            &source,
            &output_bin.to_string_lossy(),
        );
        let compile = crate::process::compile(
            &command[0],
            &command[1..],
            artifacts.temp_dir.path(),
            timeout_ms,
        )
        .await;
        match compile {
            Ok(compile_out) if compile_out.exit_code == Some(0) => {
                let mut samples = Vec::new();
                let mut peak = 0.0_f64;
                for _ in 0..repetitions.max(1) {
                    let run = crate::process::execute(
                        state.registry.clone(),
                        crate::process::CommandSpec {
                            program: &output_bin.to_string_lossy(),
                            args: &[],
                            cwd: artifacts.temp_dir.path(),
                            stdin: None,
                            timeout_ms,
                            memory_limit_mb: 0,
                            sandbox: false,
                            security_profile: None,
                        },
                    )
                    .await;
                    match run {
                        Ok((out, _)) => {
                            samples.push(out.duration_ms);
                            peak = peak.max(out.peak_memory_mb);
                        }
                        Err(_) => break,
                    }
                }
                let stats = crate::benchmark::compute_stats(&samples, 0);
                results.push(crate::perflab::VariantResult {
                    label: variant.label.clone(),
                    compile_time_ms: compile_out.duration_ms,
                    median_ms: stats.median_ms,
                    min_ms: stats.min_ms,
                    max_ms: stats.max_ms,
                    peak_memory_mb: peak,
                    success: !samples.is_empty(),
                    error: None,
                });
            }
            Ok(compile_out) => results.push(crate::perflab::VariantResult {
                label: variant.label.clone(),
                compile_time_ms: compile_out.duration_ms,
                median_ms: 0.0,
                min_ms: 0.0,
                max_ms: 0.0,
                peak_memory_mb: 0.0,
                success: false,
                error: Some(compile_out.stderr),
            }),
            Err(err) => results.push(crate::perflab::VariantResult {
                label: variant.label.clone(),
                compile_time_ms: 0.0,
                median_ms: 0.0,
                min_ms: 0.0,
                max_ms: 0.0,
                peak_memory_mb: 0.0,
                success: false,
                error: Some(err.to_string()),
            }),
        }
    }

    Ok(crate::perflab::compare(results))
}

#[tauri::command]
pub async fn run_pipeline(
    root: String,
    pipeline: crate::automation::Pipeline,
    timeout_ms: Option<u64>,
) -> CmdResult<crate::automation::PipelineOutcome> {
    crate::automation::run_pipeline(
        &pipeline,
        std::path::Path::new(&root),
        timeout_ms.unwrap_or(120_000),
    )
    .await
    .map_err(to_string_err)
}

#[tauri::command]
pub fn load_pipeline(root: String) -> CmdResult<Option<crate::automation::Pipeline>> {
    crate::automation::load_pipeline(std::path::Path::new(&root)).map_err(to_string_err)
}

#[tauri::command]
pub fn save_pipeline(root: String, pipeline: crate::automation::Pipeline) -> CmdResult<String> {
    crate::automation::save_pipeline(std::path::Path::new(&root), &pipeline)
        .map(|p| p.to_string_lossy().to_string())
        .map_err(to_string_err)
}

#[tauri::command]
pub fn watch_snapshot(root: String) -> CmdResult<crate::automation::WatchState> {
    crate::automation::snapshot(std::path::Path::new(&root)).map_err(to_string_err)
}

#[tauri::command]
pub async fn run_load_test(
    state: State<'_, Arc<AppState>>,
    request: crate::testlab::runner::TestLabRequest,
    config: crate::testlab::load::LoadTestConfig,
) -> CmdResult<crate::testlab::load::LoadTestReport> {
    crate::testlab::load::validate(&config).map_err(to_string_err)?;
    let cases = crate::testlab::load::expand_cases(&request.cases, &config);
    let mut durations = Vec::new();
    let mut passed = 0usize;
    let compiler_paths = state.settings().compiler_paths;
    for case in cases {
        let single = crate::testlab::runner::TestLabRequest {
            cases: vec![case],
            ..request.clone()
        };
        let suite = crate::testlab::runner::run_suite(state.registry.clone(), single, &compiler_paths)
            .await
            .map_err(to_string_err)?;
        for result in suite.results {
            durations.push(result.duration_ms);
            if result.passed {
                passed += 1;
            }
        }
    }
    Ok(crate::testlab::load::summarize(&durations, passed))
}

#[tauri::command]
pub fn performance_dashboard(
    state: State<'_, Arc<AppState>>,
) -> CmdResult<crate::monitor::dashboard::PerformanceDashboard> {
    let records = state
        .database
        .list_runs(&crate::database::HistoryFilter {
            language: None,
            file_name: None,
            limit: Some(500),
        })
        .map_err(to_string_err)?;
    Ok(crate::monitor::dashboard::build(&records))
}

#[tauri::command]
pub fn load_schedule(root: String) -> crate::automation::schedule::Schedule {
    crate::automation::schedule::load(std::path::Path::new(&root))
}

#[tauri::command]
pub fn save_schedule(
    root: String,
    schedule: crate::automation::schedule::Schedule,
) -> CmdResult<String> {
    crate::automation::schedule::save(std::path::Path::new(&root), &schedule)
        .map(|p| p.to_string_lossy().to_string())
        .map_err(to_string_err)
}

#[tauri::command]
pub async fn run_due_schedules(
    root: String,
    timeout_ms: Option<u64>,
) -> CmdResult<Vec<crate::automation::PipelineOutcome>> {
    let path = std::path::Path::new(&root);
    let pipeline = crate::automation::load_pipeline(path)
        .map_err(to_string_err)?
        .ok_or_else(|| "brak pipeline w katalogu projektu".to_string())?;
    let mut schedule = crate::automation::schedule::load(path);
    let now_minutes = (chrono::Utc::now().timestamp() / 60) as u64;
    let mut outcomes = Vec::new();
    for entry in schedule.entries.iter_mut() {
        if crate::automation::schedule::due(entry, now_minutes) {
            let outcome = crate::automation::run_pipeline(&pipeline, path, timeout_ms.unwrap_or(120_000))
                .await
                .map_err(to_string_err)?;
            crate::automation::schedule::mark_run(entry);
            outcomes.push(outcome);
        }
    }
    crate::automation::schedule::save(path, &schedule).map_err(to_string_err)?;
    Ok(outcomes)
}

#[tauri::command]
pub async fn watch_once(
    root: String,
    previous: crate::automation::WatchState,
    timeout_ms: Option<u64>,
) -> CmdResult<crate::automation::WatchRun> {
    let path = std::path::Path::new(&root);
    let pipeline = crate::automation::load_pipeline(path)
        .map_err(to_string_err)?
        .ok_or_else(|| "brak pipeline w katalogu projektu".to_string())?;
    crate::automation::watch_once(path, &previous, &pipeline, timeout_ms.unwrap_or(120_000))
        .await
        .map_err(to_string_err)
}

#[tauri::command]
pub fn search_in_project(
    root: String,
    query: crate::core::search::SearchQuery,
) -> CmdResult<Vec<crate::core::search::SearchHit>> {
    crate::core::search::search_directory(std::path::Path::new(&root), &query)
        .map_err(to_string_err)
}

#[tauri::command]
pub fn list_palette_commands(query: Option<String>) -> Vec<crate::ui::palette::PaletteCommand> {
    let commands = crate::ui::palette::builtin_commands();
    match query {
        Some(q) => crate::ui::palette::filter_commands(&commands, &q),
        None => commands,
    }
}

#[tauri::command]
pub fn list_benchmark_sets(
    state: State<'_, Arc<AppState>>,
    limit: Option<u32>,
) -> CmdResult<Vec<crate::database::BenchmarkRecord>> {
    state
        .database
        .list_benchmark_sets(limit)
        .map_err(to_string_err)
}

#[tauri::command]
pub fn delete_benchmark_set(
    state: State<'_, Arc<AppState>>,
    id: String,
) -> CmdResult<bool> {
    state
        .database
        .delete_benchmark_set(&id)
        .map_err(to_string_err)
}

#[tauri::command]
pub fn compare_benchmarks(
    state: State<'_, Arc<AppState>>,
    previous_id: String,
    current_id: String,
) -> CmdResult<crate::reports::RegressionReport> {
    let sets = state
        .database
        .list_benchmark_sets(Some(500))
        .map_err(to_string_err)?;
    let previous = sets
        .iter()
        .find(|r| r.id == previous_id)
        .ok_or_else(|| "nie znaleziono poprzedniego zestawu".to_string())?;
    let current = sets
        .iter()
        .find(|r| r.id == current_id)
        .ok_or_else(|| "nie znaleziono bieżącego zestawu".to_string())?;
    Ok(crate::reports::compare_runs(&previous.result, &current.result))
}

#[tauri::command]
pub fn analyze_project(root: String) -> CmdResult<crate::project::ProjectProfile> {
    crate::project::analyze_project(std::path::Path::new(&root)).map_err(to_string_err)
}

#[tauri::command]
pub fn save_project_profile(
    root: String,
    profile: crate::project::ProjectProfile,
) -> CmdResult<String> {
    crate::project::save_profile(std::path::Path::new(&root), &profile)
        .map(|p| p.to_string_lossy().to_string())
        .map_err(to_string_err)
}

#[tauri::command]
pub async fn run_project_command(
    _state: State<'_, Arc<AppState>>,
    root: String,
    command: Vec<String>,
    timeout_ms: Option<u64>,
) -> CmdResult<crate::process::ProcessOutput> {
    if command.is_empty() {
        return Err("pusta komenda".to_string());
    }
    let program = command[0].clone();
    let args = command[1..].to_vec();
    crate::process::compile(&program, &args, std::path::Path::new(&root), timeout_ms.unwrap_or(120_000))
        .await
        .map_err(to_string_err)
        .map(|out| crate::process::ProcessOutput {
            stdout: out.stdout,
            stderr: out.stderr,
            exit_code: out.exit_code,
            duration_ms: out.duration_ms,
            timed_out: false,
            cancelled: false,
            peak_memory_mb: 0.0,
            avg_cpu_percent: 0.0,
            sandbox_applied: false,
            sandbox_note: String::new(),
        })
}

#[tauri::command]
pub fn list_snippets(language: String) -> CmdResult<Vec<crate::core::snippets::Snippet>> {
    let lang = runners::Language::from_id(&language).map_err(to_string_err)?;
    Ok(crate::core::snippets::snippets_for(lang))
}

#[tauri::command]
pub fn list_plugins() -> Vec<crate::plugins::PluginInfo> {
    crate::plugins::loader::list_plugins(None)
}

#[tauri::command]
pub fn install_plugin(file_name: String, content: String) -> CmdResult<crate::plugins::PluginInfo> {
    crate::plugins::loader::install_manifest(&crate::plugins::plugins_dir(), &file_name, &content)
        .map_err(to_string_err)
}

#[tauri::command]
pub fn sample_process_tree(state: State<'_, Arc<AppState>>) -> Option<crate::monitor::procmon::ProcessTreeSample> {
    let pid = state.registry.active_pid()?;
    let limit = state.settings().default_memory_limit_mb;
    Some(crate::monitor::procmon::sample_tree(pid, limit))
}

#[tauri::command]
pub fn list_security_profiles() -> Vec<ProfileInfo> {
    SecurityProfile::all()
        .iter()
        .map(|p| ProfileInfo {
            id: p.id().to_string(),
            description: p.description().to_string(),
            warning: p.warning().to_string(),
            limits: p.limits(),
        })
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileInfo {
    pub id: String,
    pub description: String,
    pub warning: String,
    pub limits: crate::security::ProfileLimits,
}

#[tauri::command]
pub fn list_toolchains(state: State<'_, Arc<AppState>>) -> Vec<ToolchainStatus> {
    let settings = state.settings();
    let mut list: Vec<ToolchainStatus> = runners::Language::all()
        .iter()
        .map(|lang| runners::toolchain_status(*lang, &settings.compiler_paths))
        .collect();
    let plugin_languages =
        crate::plugins::language::plugin_languages(&crate::plugins::loader::list_plugins(None));
    for language in &plugin_languages {
        list.push(crate::plugins::language::toolchain_status(
            language,
            &settings.compiler_paths,
        ));
    }
    list
}

#[tauri::command]
pub fn list_plugin_languages() -> Vec<runners::PluginLanguage> {
    crate::plugins::language::plugin_languages(&crate::plugins::loader::list_plugins(None))
}

#[tauri::command]
pub fn get_settings(state: State<'_, Arc<AppState>>) -> Settings {
    state.settings()
}

#[tauri::command]
pub fn update_settings(state: State<'_, Arc<AppState>>, settings: Settings) -> CmdResult<Settings> {
    state.update_settings(settings.clone()).map_err(to_string_err)?;
    Ok(settings)
}

#[tauri::command]
pub fn list_history(
    state: State<'_, Arc<AppState>>,
    filter: Option<HistoryFilter>,
) -> CmdResult<Vec<RunRecord>> {
    state
        .database
        .list_runs(&filter.unwrap_or_default())
        .map_err(to_string_err)
}

#[tauri::command]
pub fn delete_history_entry(state: State<'_, Arc<AppState>>, id: String) -> CmdResult<bool> {
    state.database.delete_run(&id).map_err(to_string_err)
}

#[tauri::command]
pub fn clear_history(state: State<'_, Arc<AppState>>) -> CmdResult<()> {
    state.database.clear_history().map_err(to_string_err)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportPayload {
    pub format: String,
    pub results: Vec<BenchmarkResult>,
}

#[tauri::command]
pub fn export_benchmark(payload: ExportPayload) -> CmdResult<String> {
    match payload.format.as_str() {
        "csv" => Ok(benchmark::export_csv(&payload.results)),
        "json" => benchmark::export_json(&payload.results).map_err(to_string_err),
        "html" => Ok(benchmark::export_html(&payload.results)),
        other => Err(format!("nieznany format eksportu: {other}")),
    }
}

#[tauri::command]
pub fn read_text_file(path: String) -> CmdResult<String> {
    crate::core::files::read_text_file(&path).map_err(to_string_err)
}

#[tauri::command]
pub fn write_text_file(path: String, content: String) -> CmdResult<()> {
    crate::core::files::write_text_file(&path, &content).map_err(to_string_err)
}

#[tauri::command]
pub fn list_directory(path: String) -> CmdResult<Vec<crate::core::files::FsEntry>> {
    crate::core::files::list_directory(&path).map_err(to_string_err)
}

#[tauri::command]
pub fn detect_language(path: String) -> Option<String> {
    runners::Language::from_path(std::path::Path::new(&path)).map(|l| l.id().to_string())
}
