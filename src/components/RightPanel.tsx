import { formatMb, formatMs, formatPercent } from "../lib/format";
import type { ExecutionResult } from "../lib/api";

interface Props {
  result: ExecutionResult | null;
  running: boolean;
  toolchains: { language: string; available: boolean; version: string | null }[];
}

export function RightPanel({ result, running, toolchains }: Props) {
  const output = result?.output ?? null;
  const compile = result?.compile ?? null;

  return (
    <aside className="right-panel">
      <div className="stat-panel">
        <h3>Statystyki</h3>
        <Stat label="CPU Usage" value={running ? "..." : formatPercent(output?.avg_cpu_percent)} />
        <Stat label="RAM Usage" value={formatMb(output?.peak_memory_mb)} />
        <Stat label="Execution Time" value={formatMs(output?.duration_ms)} />
        <Stat label="Compilation Time" value={formatMs(compile?.duration_ms)} />
        <Stat
          label="Exit Code"
          value={output ? String(output.exit_code ?? "—") : "—"}
          tone={
            output && output.exit_code === 0 && !output.timed_out ? "ok" : output ? "bad" : undefined
          }
        />
        <Stat
          label="Status"
          value={
            running
              ? "działa"
              : result
                ? result.success
                  ? "sukces"
                  : "błąd"
                : "bezczynny"
          }
        />
      </div>
      <div className="stat-panel">
        <h3>Środowiska</h3>
        {toolchains.map((t) => (
          <div key={t.language} className="env-row">
            <span className="env-name">{t.language}</span>
            <span className={`env-dot ${t.available ? "ok" : "bad"}`} />
            <span className="env-ver">{t.version ?? "brak"}</span>
          </div>
        ))}
      </div>
    </aside>
  );
}

function Stat({
  label,
  value,
  tone,
}: {
  label: string;
  value: string;
  tone?: "ok" | "bad";
}) {
  return (
    <div className="stat-row">
      <span className="stat-label">{label}</span>
      <span className={`stat-value ${tone ?? ""}`}>{value}</span>
    </div>
  );
}
