import { useMemo, useState } from "react";
import { formatMs, formatMb, formatPercent } from "../lib/format";
import { TestLabPanel } from "./TestLabPanel";
import { CodeQualityPanel } from "./CodeQualityPanel";
import { RegressionPanel } from "./RegressionPanel";
import { PerfLabPanel } from "./PerfLabPanel";
import { DebugPanel } from "./DebugPanel";
import { TrendPanel } from "./TrendPanel";
import { DashboardPanel } from "./DashboardPanel";
import type {
  AnalysisReport,
  LoadTestReport,
  BenchmarkResult,
  ExecutionResult,
  LanguageId,
  TestCase,
  TestSuiteResult,
} from "../lib/api";

interface Props {
  result: ExecutionResult | null;
  bench: BenchmarkResult[];
  benchRunning: boolean;
  onRunBenchmark: () => void;
  onExport: (format: "csv" | "json" | "html") => void;
  args: string;
  stdin: string;
  onArgsChange: (v: string) => void;
  onStdinChange: (v: string) => void;
  timeoutMs: number;
  memoryLimitMb: number;
  onTimeoutChange: (v: number) => void;
  onMemoryLimitChange: (v: number) => void;
  repetitions: number;
  onRepetitionsChange: (v: number) => void;
  suite: TestSuiteResult | null;
  testsRunning: boolean;
  onRunTests: (cases: TestCase[]) => void;
  onLoadTest: (cases: TestCase[], count: number) => Promise<LoadTestReport | null>;
  onExportTests: () => void;
  analysis: AnalysisReport | null;
  analysisRunning: boolean;
  onRunAnalysis: () => void;
  activeTab: { language: LanguageId; code: string; title: string } | null;
  breakpoints: number[];
  onStatus: (text: string) => void;
}

type BottomTab =
  | "console"
  | "errors"
  | "build"
  | "benchmark"
  | "performance"
  | "io"
  | "tests"
  | "quality"
  | "regression"
  | "perflab"
  | "debug"
  | "trends"
  | "dashboard";

export function BottomPanel({
  result,
  bench,
  benchRunning,
  onRunBenchmark,
  onExport,
  args,
  stdin,
  onArgsChange,
  onStdinChange,
  timeoutMs,
  memoryLimitMb,
  onTimeoutChange,
  onMemoryLimitChange,
  repetitions,
  onRepetitionsChange,
  suite,
  testsRunning,
  onRunTests,
  onLoadTest,
  onExportTests,
  analysis,
  analysisRunning,
  onRunAnalysis,
  activeTab,
  onStatus,
  breakpoints,
}: Props) {
  const [tab, setTab] = useState<BottomTab>("console");
  const output = result?.output ?? null;
  const compile = result?.compile ?? null;
  const hasError = Boolean(
    result?.error || compile?.stderr || output?.stderr || output?.timed_out,
  );

  const errorText = useMemo(() => {
    const parts: string[] = [];
    if (result?.error) parts.push(result.error);
    if (compile && !compile.success) parts.push(compile.stderr || compile.stdout);
    if (output?.timed_out) parts.push("Przekroczono limit czasu wykonania.");
    if (output?.cancelled) parts.push("Proces został anulowany.");
    if (output?.stderr) parts.push(output.stderr);
    return parts.join("\n").trim();
  }, [result, compile, output]);

  return (
    <section className="bottom-panel">
      <div className="bottom-tabs">
        <BottomTabButton id="console" label="Console" current={tab} onClick={setTab} />
        <BottomTabButton
          id="errors"
          label={`Errors${hasError ? " ●" : ""}`}
          current={tab}
          onClick={setTab}
        />
        <BottomTabButton id="build" label="Build Output" current={tab} onClick={setTab} />
        <BottomTabButton id="benchmark" label="Benchmark" current={tab} onClick={setTab} />
        <BottomTabButton id="performance" label="Performance" current={tab} onClick={setTab} />
        <BottomTabButton id="io" label="Input" current={tab} onClick={setTab} />
        <BottomTabButton id="tests" label="Test Lab" current={tab} onClick={setTab} />
        <BottomTabButton id="quality" label="Code Quality" current={tab} onClick={setTab} />
        <BottomTabButton id="regression" label="Regresje" current={tab} onClick={setTab} />
        <BottomTabButton id="perflab" label="Perf Lab" current={tab} onClick={setTab} />
        <BottomTabButton id="debug" label="Debugger" current={tab} onClick={setTab} />
        <BottomTabButton id="trends" label="Trendy" current={tab} onClick={setTab} />
        <BottomTabButton id="dashboard" label="Dashboard" current={tab} onClick={setTab} />
      </div>
      <div className="bottom-body">
        {tab === "console" && (
          <pre className="console-out">
            {output ? output.stdout || "(brak wyjścia)" : "Uruchom program, aby zobaczyć wynik."}
          </pre>
        )}
        {tab === "errors" && (
          <pre className={`console-out ${errorText ? "error-text" : ""}`}>
            {errorText || "Brak błędów."}
          </pre>
        )}
        {tab === "build" && (
          <pre className="console-out">
            {compile
              ? `Status: ${compile.success ? "OK" : "BŁĄD"}\nCzas: ${formatMs(compile.duration_ms)}\n\n${compile.stdout}${compile.stderr}`
              : "Brak danych kompilacji (język interpretowany lub brak builda)."}
          </pre>
        )}
        {tab === "benchmark" && (
          <div className="bench-pane">
            <div className="bench-controls">
              <label>
                Powtórzenia
                <input
                  type="number"
                  min={1}
                  max={1000}
                  value={repetitions}
                  onChange={(e) => onRepetitionsChange(Number(e.target.value) || 1)}
                />
              </label>
              <button className="btn run" onClick={onRunBenchmark} disabled={benchRunning}>
                {benchRunning ? "Benchmark..." : "Uruchom benchmark"}
              </button>
              <button className="btn ghost" onClick={() => onExport("csv")} disabled={bench.length === 0}>
                CSV
              </button>
              <button className="btn ghost" onClick={() => onExport("json")} disabled={bench.length === 0}>
                JSON
              </button>
              <button className="btn ghost" onClick={() => onExport("html")} disabled={bench.length === 0}>
                HTML
              </button>
            </div>
            {bench.length > 0 && (
              <div className="bench-table-wrap">
                <table className="bench-table">
                  <thead>
                    <tr>
                      <th>Język</th>
                      <th>Plik</th>
                      <th>Powt.</th>
                      <th>Kompilacja</th>
                      <th>Średnia</th>
                      <th>Min</th>
                      <th>Max</th>
                      <th>Mediana</th>
                      <th>Odch. std.</th>
                      <th>Pamięć</th>
                    </tr>
                  </thead>
                  <tbody>
                    {bench.map((r, i) => (
                      <tr key={i}>
                        <td>{r.language}</td>
                        <td>{r.file_name}</td>
                        <td>{r.stats.runs}</td>
                        <td>{formatMs(r.stats.compile_time_ms)}</td>
                        <td>{formatMs(r.stats.avg_ms)}</td>
                        <td>{formatMs(r.stats.min_ms)}</td>
                        <td>{formatMs(r.stats.max_ms)}</td>
                        <td>{formatMs(r.stats.median_ms)}</td>
                        <td>{formatMs(r.stats.std_dev_ms)}</td>
                        <td>{formatMb(r.stats.peak_memory_mb)}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
                <BenchChart results={bench} />
              </div>
            )}
            {bench.length === 0 && <p className="muted">Brak wyników benchmarku.</p>}
          </div>
        )}
        {tab === "performance" && (
          <div className="perf-grid">
            <PerfCard label="Execution Time" value={formatMs(output?.duration_ms)} />
            <PerfCard label="Compilation Time" value={formatMs(compile?.duration_ms)} />
            <PerfCard label="RAM Usage (peak)" value={formatMb(output?.peak_memory_mb)} />
            <PerfCard label="CPU Usage (avg)" value={formatPercent(output?.avg_cpu_percent)} />
            <PerfCard label="Exit Code" value={output ? String(output.exit_code ?? "—") : "—"} />
            <PerfCard
              label="Sandbox"
              value={output ? (output.sandbox_applied ? "aktywny" : "brak izolacji") : "—"}
            />
          </div>
        )}
        {tab === "tests" && (
          <TestLabPanel
            suite={suite}
            running={testsRunning}
            onRun={onRunTests}
            onExport={onExportTests}
            onLoadTest={onLoadTest}
          />
        )}
        {tab === "regression" && <RegressionPanel />}
        {tab === "trends" && <TrendPanel />}
        {tab === "dashboard" && <DashboardPanel />}
        {tab === "debug" && activeTab && (
          <DebugPanel
            language={activeTab.language}
            code={activeTab.code}
            fileName={activeTab.title}
            breakpoints={breakpoints}
            onError={onStatus}
          />
        )}
        {tab === "perflab" && activeTab && (
          <PerfLabPanel
            language={activeTab.language}
            code={activeTab.code}
            onOutput={onStatus}
          />
        )}
        {tab === "quality" && (
          <CodeQualityPanel report={analysis} running={analysisRunning} onRun={onRunAnalysis} />
        )}
        {tab === "io" && (
          <div className="io-pane">
            <label>
              Argumenty programu
              <input
                className="input"
                placeholder="np. --count 10"
                value={args}
                onChange={(e) => onArgsChange(e.target.value)}
              />
            </label>
            <label>
              Stdin
              <textarea
                className="input textarea"
                rows={4}
                value={stdin}
                onChange={(e) => onStdinChange(e.target.value)}
              />
            </label>
            <div className="io-row">
              <label>
                Limit czasu (ms)
                <input
                  type="number"
                  className="input"
                  value={timeoutMs}
                  onChange={(e) => onTimeoutChange(Number(e.target.value) || 1000)}
                />
              </label>
              <label>
                Limit RAM (MB)
                <input
                  type="number"
                  className="input"
                  value={memoryLimitMb}
                  onChange={(e) => onMemoryLimitChange(Number(e.target.value) || 64)}
                />
              </label>
            </div>
          </div>
        )}
      </div>
    </section>
  );
}

function BottomTabButton({
  id,
  label,
  current,
  onClick,
}: {
  id: BottomTab;
  label: string;
  current: BottomTab;
  onClick: (id: BottomTab) => void;
}) {
  return (
    <button className={current === id ? "active" : ""} onClick={() => onClick(id)}>
      {label}
    </button>
  );
}

function PerfCard({ label, value }: { label: string; value: string }) {
  return (
    <div className="perf-card">
      <span className="perf-label">{label}</span>
      <span className="perf-value">{value}</span>
    </div>
  );
}

function BenchChart({ results }: { results: BenchmarkResult[] }) {
  const max = Math.max(...results.map((r) => r.stats.avg_ms), 1);
  return (
    <div className="bench-chart">
      {results.map((r, i) => (
        <div key={i} className="bench-bar-row">
          <span className="bench-bar-label">{r.language}</span>
          <div className="bench-bar-track">
            <div
              className="bench-bar"
              style={{ width: `${Math.max(2, (r.stats.avg_ms / max) * 100)}%` }}
            />
          </div>
          <span className="bench-bar-value">{formatMs(r.stats.avg_ms)}</span>
        </div>
      ))}
    </div>
  );
}
