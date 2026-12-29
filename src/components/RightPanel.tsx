import { useEffect, useState } from "react";
import { formatMb, formatMs, formatPercent } from "../lib/format";
import { api } from "../lib/api";
import type { ExecutionResult, ProcessTreeSample } from "../lib/api";

interface Props {
  result: ExecutionResult | null;
  running: boolean;
  toolchains: { language: string; available: boolean; version: string | null }[];
}

export function RightPanel({ result, running, toolchains }: Props) {
  const output = result?.output ?? null;
  const compile = result?.compile ?? null;
  const [tree, setTree] = useState<ProcessTreeSample | null>(null);

  useEffect(() => {
    if (!running) {
      setTree(null);
      return;
    }
    let cancelled = false;
    const timer = window.setInterval(async () => {
      try {
        const sample = await api.sampleProcessTree();
        if (!cancelled) setTree(sample);
      } catch {
        if (!cancelled) setTree(null);
      }
    }, 300);
    return () => {
      cancelled = true;
      window.clearInterval(timer);
    };
  }, [running]);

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
      {running && tree && (
        <div className="stat-panel">
          <h3>Monitor procesu</h3>
          <Stat label="PID" value={tree.root ? String(tree.root.pid) : "—"} />
          <Stat label="Wątki" value={tree.root ? String(tree.root.threads) : "—"} />
          <Stat label="Procesy potomne" value={String(tree.children.length)} />
          <Stat label="RAM łącznie" value={formatMb(tree.total_memory_mb)} />
          <Stat label="CPU łącznie" value={formatPercent(tree.total_cpu_percent)} />
          <Stat
            label="Dysk R/W"
            value={
              tree.root
                ? `${tree.root.disk_read_mb.toFixed(1)} / ${tree.root.disk_write_mb.toFixed(1)} MB`
                : "—"
            }
          />
          <Stat label="Czas działania" value={tree.root ? `${tree.root.run_time_secs} s` : "—"} />
          {tree.alerts.map((a, i) => (
            <div key={i} className="alert-row">
              {a}
            </div>
          ))}
        </div>
      )}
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
