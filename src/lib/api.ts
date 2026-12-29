import { invoke } from "@tauri-apps/api/core";

export type LanguageId =
  | "rust"
  | "c"
  | "cpp"
  | "python"
  | "javascript"
  | "typescript"
  | "java"
  | "go"
  | "csharp"
  | "kotlin"
  | "php"
  | "ruby"
  | "lua"
  | "bash"
  | "powershell"
  | "swift"
  | "zig"
  | (string & {});

export interface Shortcut {
  action: string;
  keys: string;
}

export interface TrendPoint {
  label: string;
  median_ms: number;
  peak_memory_mb: number;
}

export interface TrendReport {
  language: string;
  file_name: string;
  points: TrendPoint[];
  direction: string;
  change_percent: number;
}

export interface EditorDiagnostic {
  line: number;
  column: number;
  end_column: number;
  message: string;
  severity: string;
  source: string;
}

export interface PluginLanguage {
  id: string;
  display_name: string;
  extension: string;
  tool: string;
  tool_candidates: string[];
  version_args: string[];
  compile_args: string[];
  run_args: string[];
  needs_compile: boolean;
  plugin_id: string;
}

export interface CompileOutput {
  success: boolean;
  stdout: string;
  stderr: string;
  duration_ms: number;
  exit_code: number | null;
}

export interface ProcessOutput {
  stdout: string;
  stderr: string;
  exit_code: number | null;
  timed_out: boolean;
  cancelled: boolean;
  duration_ms: number;
  peak_memory_mb: number;
  avg_cpu_percent: number;
  sandbox_applied: boolean;
  sandbox_note: string;
}

export interface ExecutionResult {
  run_id: string;
  language: string;
  file_name: string;
  compile: CompileOutput | null;
  output: ProcessOutput | null;
  success: boolean;
  error: string | null;
}

export interface RunRequest {
  language: LanguageId;
  code: string;
  file_name?: string | null;
  args: string[];
  stdin: string;
  timeout_ms: number;
  memory_limit_mb: number;
  sandbox: boolean;
  security_profile?: string | null;
}

export interface BenchmarkStats {
  runs: number;
  failures: number;
  compile_time_ms: number;
  avg_ms: number;
  min_ms: number;
  max_ms: number;
  median_ms: number;
  std_dev_ms: number;
  peak_memory_mb: number;
  avg_cpu_percent: number;
  exit_code: number | null;
}

export interface BenchmarkResult {
  language: string;
  file_name: string;
  stats: BenchmarkStats;
  samples_ms: number[];
  error: string | null;
}

export interface BenchmarkRequest {
  language: LanguageId;
  code: string;
  file_name?: string | null;
  args: string[];
  stdin: string;
  repetitions: number;
  warmup_runs: number;
  delay_ms: number;
  timeout_ms: number;
  memory_limit_mb: number;
  sandbox: boolean;
  security_profile?: string | null;
}

export interface ToolchainStatus {
  language: string;
  available: boolean;
  tool: string;
  path: string | null;
  version: string | null;
  message: string | null;
}

export interface Settings {
  theme: string;
  font_size: number;
  font_family: string;
  default_timeout_ms: number;
  default_memory_limit_mb: number;
  benchmark_repetitions: number;
  projects_dir: string;
  compiler_paths: Record<string, string>;
  sandbox_enabled: boolean;
  security_profile: string;
}

export interface TestCase {
  name: string;
  input: string;
  expected_output: string;
  timeout_ms?: number | null;
  memory_limit_mb?: number | null;
  args: string[];
}

export interface TestResult {
  name: string;
  passed: boolean;
  expected: string;
  actual: string;
  exit_code: number | null;
  timed_out: boolean;
  duration_ms: number;
  message: string;
}

export interface TestSuiteResult {
  total: number;
  passed: number;
  failed: number;
  results: TestResult[];
}

export interface TestLabRequest {
  language: LanguageId;
  code: string;
  file_name?: string | null;
  cases: TestCase[];
  timeout_ms: number;
  memory_limit_mb: number;
  sandbox: boolean;
  security_profile?: string | null;
}

export interface ProfileLimits {
  memory_limit_mb: number;
  cpu_limit_percent: number;
  file_access: string;
  network: string;
  environment_isolated: boolean;
  isolate_children: boolean;
}

export interface ProfileInfo {
  id: string;
  description: string;
  warning: string;
  limits: ProfileLimits;
}

export interface ProcessSample {
  pid: number;
  name: string;
  memory_mb: number;
  cpu_percent: number;
  threads: number;
  children: number;
  run_time_secs: number;
  disk_read_mb: number;
  disk_write_mb: number;
}

export interface ProcessTreeSample {
  root: ProcessSample | null;
  children: ProcessSample[];
  total_memory_mb: number;
  total_cpu_percent: number;
  alerts: string[];
}

export interface Finding {
  rule: string;
  severity: string;
  line: number;
  message: string;
}

export interface ToolRun {
  name: string;
  available: boolean;
  output: string;
  exit_code: number | null;
}

export interface AnalysisReport {
  language: string;
  lines: number;
  findings: Finding[];
  tools: ToolRun[];
  summary: string;
}

export interface AnalyzeRequest {
  language: LanguageId;
  code: string;
  file_name?: string | null;
}

export interface PluginManifest {
  id: string;
  name: string;
  version: string;
  description: string;
  languages: string[];
  tools: string[];
  permissions: string[];
  requires: string[];
}

export interface PluginInfo {
  manifest: PluginManifest;
  path: string;
  enabled: boolean;
  errors: string[];
}

export interface Snippet {
  language: LanguageId;
  title: string;
  description: string;
  code: string;
}

export interface BuildSystemInfo {
  id: string;
  name: string;
  marker: string;
  build_command: string[];
  run_command: string[];
}

export interface ProjectProfile {
  name: string;
  root: string;
  build_system: BuildSystemInfo | null;
  languages: string[];
  custom_build: string[] | null;
  custom_run: string[] | null;
  sources: string[];
}

export interface BenchmarkRecord {
  id: string;
  created_at: string;
  language: string;
  file_name: string;
  result: BenchmarkResult;
}

export interface Regression {
  language: string;
  file_name: string;
  metric: string;
  previous: number;
  current: number;
  change_percent: number;
  regressed: boolean;
}

export interface RegressionReport {
  comparisons: Regression[];
  regressions: number;
  improvements: number;
}

export interface DebugCapability {
  language: string;
  supported: boolean;
  adapter: string | null;
  reason: string;
}

export interface Breakpoint {
  line: number;
  verified: boolean;
}

export interface StackFrame {
  id: number;
  name: string;
  line: number;
  column: number;
  source: string | null;
}

export interface Variable {
  name: string;
  value: string;
  kind: string;
}

export interface DebugSnapshot {
  stopped: boolean;
  reason: string;
  frames: StackFrame[];
  variables: Variable[];
  output: string[];
  breakpoints: Breakpoint[];
  finished: boolean;
}

export interface VariantConfig {
  label: string;
  compiler: string;
  flags: string[];
}

export interface VariantResult {
  label: string;
  compile_time_ms: number;
  median_ms: number;
  min_ms: number;
  max_ms: number;
  peak_memory_mb: number;
  success: boolean;
  error: string | null;
}

export interface VariantComparison {
  baseline: string;
  variants: VariantResult[];
  fastest: string | null;
  summary: string;
}

export interface PipelineStep {
  name: string;
  program: string;
  args: string[];
  continue_on_error: boolean;
}

export interface Pipeline {
  name: string;
  steps: PipelineStep[];
}

export interface StepOutcome {
  name: string;
  success: boolean;
  exit_code: number | null;
  output: string;
  duration_ms: number;
}

export interface PipelineOutcome {
  name: string;
  success: boolean;
  steps: StepOutcome[];
}

export interface LoadTestConfig {
  cases: number;
  concurrency: number;
  timeout_ms: number;
}

export interface LoadTestReport {
  total: number;
  passed: number;
  failed: number;
  avg_ms: number;
  p95_ms: number;
  max_ms: number;
  pass_rate_percent: number;
}

export interface DashboardPoint {
  label: string;
  value: number;
}

export interface PerformanceDashboard {
  runs: number;
  languages: string[];
  avg_execution_ms: number;
  avg_memory_mb: number;
  peak_memory_mb: number;
  failure_rate_percent: number;
  by_language: DashboardPoint[];
}

export interface ScheduleEntry {
  name: string;
  pipeline: string;
  interval_minutes: number;
  enabled: boolean;
  last_run: string | null;
}

export interface Schedule {
  entries: ScheduleEntry[];
}

export interface WatchRun {
  root: string;
  changed: boolean;
  ran: boolean;
  outcome: PipelineOutcome | null;
  state: WatchState;
}

export interface WatchState {
  path: string;
  last_modified: number | null;
}

export interface SearchHit {
  path: string;
  line: number;
  column: number;
  preview: string;
}

export interface SearchQuery {
  text: string;
  case_sensitive: boolean;
  max_results?: number | null;
  file_extension?: string | null;
}

export interface PaletteCommand {
  id: string;
  label: string;
  hint: string;
}

export interface RunRecord {
  id: string;
  created_at: string;
  language: string;
  file_name: string;
  compile_time_ms: number;
  execution_time_ms: number;
  memory_mb: number;
  exit_code: number | null;
  stdout: string;
  stderr: string;
}

export interface HistoryFilter {
  language?: string | null;
  file_name?: string | null;
  limit?: number | null;
}

export const api = {
  runCode: (request: RunRequest) => invoke<ExecutionResult>("run_code", { request }),
  buildCode: (request: RunRequest) => invoke<ExecutionResult>("build_code", { request }),
  stopRun: () => invoke<boolean>("stop_run"),
  runBenchmark: (request: BenchmarkRequest) =>
    invoke<BenchmarkResult>("run_benchmark", { request }),
  runTests: (request: TestLabRequest) => invoke<TestSuiteResult>("run_tests", { request }),
  listSecurityProfiles: () => invoke<ProfileInfo[]>("list_security_profiles"),
  sampleProcessTree: () => invoke<ProcessTreeSample | null>("sample_process_tree"),
  analyzeCode: (request: AnalyzeRequest) => invoke<AnalysisReport>("analyze_code", { request }),
  listPlugins: () => invoke<PluginInfo[]>("list_plugins"),
  listSnippets: (language: LanguageId) => invoke<Snippet[]>("list_snippets", { language }),
  analyzeProject: (root: string) => invoke<ProjectProfile>("analyze_project", { root }),
  listShortcuts: () => invoke<Shortcut[]>("list_shortcuts"),
  saveShortcut: (action: string, keys: string) =>
    invoke<Shortcut[]>("save_shortcut", { action, keys }),
  resetShortcuts: () => invoke<Shortcut[]>("reset_shortcuts"),
  recordBenchmarkTrend: (
    language: string,
    fileName: string,
    medianMs: number,
    peakMemoryMb: number,
  ) =>
    invoke<TrendReport>("record_benchmark_trend", {
      language,
      fileName,
      medianMs,
      peakMemoryMb,
    }),
  listBenchmarkTrends: () => invoke<TrendReport[]>("list_benchmark_trends"),
  editorDiagnostics: (path: string, content: string) =>
    invoke<EditorDiagnostic[]>("editor_diagnostics", { path, content }),
  debugStart: (
    code: string,
    breakpoints: number[],
    fileName?: string | null,
    language?: LanguageId,
  ) =>
    invoke<DebugSnapshot>("debug_start", { code, breakpoints, fileName, language }),
  debugCapability: (language: LanguageId) =>
    invoke<DebugCapability>("debug_capability", { language }),
  debugStep: (kind: "over" | "into" | "out") =>
    invoke<DebugSnapshot>("debug_step", { kind }),
  debugContinue: () => invoke<DebugSnapshot>("debug_continue"),
  debugStop: () => invoke<void>("debug_stop"),
  createConfigBackup: () => invoke<string>("create_config_backup"),
  listConfigBackups: () => invoke<string[]>("list_config_backups"),
  restoreConfigBackup: (path: string) => invoke<Settings>("restore_config_backup", { path }),
  runPerflab: (
    language: LanguageId,
    code: string,
    variants: VariantConfig[],
    repetitions: number,
    timeoutMs: number,
  ) => invoke<VariantComparison>("run_perflab", { language, code, variants, repetitions, timeoutMs }),
  runPipeline: (root: string, pipeline: Pipeline, timeoutMs?: number) =>
    invoke<PipelineOutcome>("run_pipeline", { root, pipeline, timeoutMs }),
  loadPipeline: (root: string) => invoke<Pipeline | null>("load_pipeline", { root }),
  savePipeline: (root: string, pipeline: Pipeline) =>
    invoke<string>("save_pipeline", { root, pipeline }),
  watchSnapshot: (root: string) => invoke<WatchState>("watch_snapshot", { root }),
  runLoadTest: (request: TestLabRequest, config: LoadTestConfig) =>
    invoke<LoadTestReport>("run_load_test", { request, config }),
  performanceDashboard: () => invoke<PerformanceDashboard>("performance_dashboard"),
  loadSchedule: (root: string) => invoke<Schedule>("load_schedule", { root }),
  saveSchedule: (root: string, schedule: Schedule) =>
    invoke<string>("save_schedule", { root, schedule }),
  runDueSchedules: (root: string, timeoutMs?: number) =>
    invoke<PipelineOutcome[]>("run_due_schedules", { root, timeoutMs }),
  watchOnce: (root: string, previous: WatchState, timeoutMs?: number) =>
    invoke<WatchRun>("watch_once", { root, previous, timeoutMs }),
  searchInProject: (root: string, query: SearchQuery) =>
    invoke<SearchHit[]>("search_in_project", { root, query }),
  listPaletteCommands: (query?: string) =>
    invoke<PaletteCommand[]>("list_palette_commands", { query }),
  listBenchmarkSets: (limit?: number) =>
    invoke<BenchmarkRecord[]>("list_benchmark_sets", { limit }),
  deleteBenchmarkSet: (id: string) => invoke<boolean>("delete_benchmark_set", { id }),
  compareBenchmarks: (previousId: string, currentId: string) =>
    invoke<RegressionReport>("compare_benchmarks", { previousId, currentId }),
  saveProjectProfile: (root: string, profile: ProjectProfile) =>
    invoke<string>("save_project_profile", { root, profile }),
  runProjectCommand: (root: string, command: string[], timeoutMs?: number) =>
    invoke<ProcessOutput>("run_project_command", { root, command, timeoutMs }),
  installPlugin: (fileName: string, content: string) =>
    invoke<PluginInfo>("install_plugin", { fileName, content }),
  listToolchains: () => invoke<ToolchainStatus[]>("list_toolchains"),
  listPluginLanguages: () => invoke<PluginLanguage[]>("list_plugin_languages"),
  getSettings: () => invoke<Settings>("get_settings"),
  updateSettings: (settings: Settings) => invoke<Settings>("update_settings", { settings }),
  listHistory: (filter?: HistoryFilter) => invoke<RunRecord[]>("list_history", { filter }),
  deleteHistoryEntry: (id: string) => invoke<boolean>("delete_history_entry", { id }),
  clearHistory: () => invoke<void>("clear_history"),
  exportBenchmark: (format: "csv" | "json" | "html", results: BenchmarkResult[]) =>
    invoke<string>("export_benchmark", { payload: { format, results } }),
  detectLanguage: (path: string) => invoke<string | null>("detect_language", { path }),
};
