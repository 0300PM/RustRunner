import { useCallback, useEffect, useState } from "react";
import { api } from "../lib/api";
import type { Pipeline, PipelineOutcome, Schedule, WatchState } from "../lib/api";

interface Props {
  projectDir: string | null;
  onOutput: (text: string) => void;
}

const DEFAULT_PIPELINE: Pipeline = {
  name: "build",
  steps: [],
};

export function AutomationPanel({ projectDir, onOutput }: Props) {
  const [pipeline, setPipeline] = useState<Pipeline>(DEFAULT_PIPELINE);
  const [outcome, setOutcome] = useState<PipelineOutcome | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [stepText, setStepText] = useState("");
  const [watching, setWatching] = useState(false);
  const [watchState, setWatchState] = useState<WatchState | null>(null);
  const [watchLog, setWatchLog] = useState<string[]>([]);
  const [schedule, setSchedule] = useState<Schedule>({ entries: [] });
  const [scheduleName, setScheduleName] = useState("");
  const [scheduleInterval, setScheduleInterval] = useState(30);

  useEffect(() => {
    if (!projectDir) return;
    let cancelled = false;
    api
      .loadSchedule(projectDir)
      .then((loaded) => {
        if (!cancelled) setSchedule(loaded);
      })
      .catch(() => undefined);
    api
      .loadPipeline(projectDir)
      .then((loaded) => {
        if (!cancelled && loaded) setPipeline(loaded);
      })
      .catch(() => undefined);
    return () => {
      cancelled = true;
    };
  }, [projectDir]);

  const addStep = useCallback(() => {
    const parts = stepText.trim().split(/\s+/).filter(Boolean);
    if (parts.length === 0) return;
    setPipeline((prev) => ({
      ...prev,
      steps: [
        ...prev.steps,
        { name: parts[0], program: parts[0], args: parts.slice(1), continue_on_error: false },
      ],
    }));
    setStepText("");
  }, [stepText]);

  const save = useCallback(async () => {
    if (!projectDir) return;
    try {
      await api.savePipeline(projectDir, pipeline);
      setError(null);
      onOutput(`Zapisano pipeline (${pipeline.steps.length} kroków)`);
    } catch (err) {
      setError(String(err));
    }
  }, [projectDir, pipeline, onOutput]);

  const run = useCallback(async () => {
    if (!projectDir || pipeline.steps.length === 0) return;
    setBusy(true);
    try {
      const result = await api.runPipeline(projectDir, pipeline);
      setOutcome(result);
      onOutput(
        result.steps
          .map((s) => `[${s.success ? "OK" : "BŁĄD"}] ${s.name}: ${s.output.trim()}`)
          .join("\n"),
      );
      setError(null);
    } catch (err) {
      setError(String(err));
    } finally {
      setBusy(false);
    }
  }, [projectDir, pipeline, onOutput]);

  useEffect(() => {
    if (!watching || !projectDir) return;
    let cancelled = false;
    let previous: WatchState | null = watchState;
    const tick = async () => {
      try {
        if (!previous) {
          previous = await api.watchSnapshot(projectDir);
          if (!cancelled) setWatchState(previous);
          return;
        }
        const run = await api.watchOnce(projectDir, previous);
        if (cancelled) return;
        previous = run.state;
        setWatchState(run.state);
        if (run.ran && run.outcome) {
          setWatchLog((prev) => [
            ...prev.slice(-19),
            `${new Date().toLocaleTimeString()} ${run.outcome?.success ? "OK" : "BŁĄD"}`,
          ]);
          setOutcome(run.outcome);
        }
      } catch (err) {
        if (!cancelled) {
          setError(String(err));
          setWatching(false);
        }
      }
    };
    const timer = window.setInterval(() => void tick(), 1500);
    void tick();
    return () => {
      cancelled = true;
      window.clearInterval(timer);
    };
  }, [watching, projectDir, watchState]);

  const addScheduleEntry = useCallback(async () => {
    if (!projectDir || !scheduleName.trim()) return;
    const next: Schedule = {
      entries: [
        ...schedule.entries,
        {
          name: scheduleName.trim(),
          pipeline: pipeline.name,
          interval_minutes: Math.max(1, scheduleInterval),
          enabled: true,
          last_run: null,
        },
      ],
    };
    setSchedule(next);
    setScheduleName("");
    try {
      await api.saveSchedule(projectDir, next);
      setError(null);
    } catch (err) {
      setError(String(err));
    }
  }, [projectDir, scheduleName, scheduleInterval, schedule, pipeline.name]);

  const runDue = useCallback(async () => {
    if (!projectDir) return;
    setBusy(true);
    try {
      const results = await api.runDueSchedules(projectDir);
      onOutput(
        results.length === 0
          ? "Harmonogram: nic nie wymaga uruchomienia"
          : results.map((r) => `[${r.success ? "OK" : "BŁĄD"}] ${r.name}`).join("\n"),
      );
      setSchedule(await api.loadSchedule(projectDir));
      setError(null);
    } catch (err) {
      setError(String(err));
    } finally {
      setBusy(false);
    }
  }, [projectDir, onOutput]);

  if (!projectDir) {
    return <p className="muted">Otwórz katalog projektu, aby zdefiniować pipeline.</p>;
  }

  return (
    <div className="automation">
      <label className="project-custom">
        Nazwa pipeline
        <input
          className="input"
          value={pipeline.name}
          onChange={(e) => setPipeline({ ...pipeline, name: e.target.value })}
        />
      </label>
      <div className="automation-row">
        <input
          className="input"
          placeholder="np. cargo build"
          value={stepText}
          onChange={(e) => setStepText(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter") addStep();
          }}
        />
        <button className="btn ghost" onClick={addStep}>
          Dodaj krok
        </button>
      </div>

      <div className="perflab-row">
        <button
          className="btn ghost"
          disabled={busy || pipeline.steps.length === 0}
          onClick={() => setWatching((v) => !v)}
        >
          {watching ? "Zatrzymaj watch mode" : "Uruchom watch mode"}
        </button>
        <span className="muted">
          {watching
            ? `Obserwuję katalog (ostatnia zmiana: ${watchState?.last_modified ?? "—"})`
            : "Watch mode sprawdza zmiany co 1,5 s"}
        </span>
      </div>
      <div className="automation-row">
        <input
          className="input"
          placeholder="nazwa wpisu harmonogramu"
          value={scheduleName}
          onChange={(e) => setScheduleName(e.target.value)}
        />
        <input
          className="input"
          type="number"
          min={1}
          style={{ width: 90 }}
          value={scheduleInterval}
          onChange={(e) => setScheduleInterval(Number(e.target.value) || 1)}
        />
        <button className="btn ghost" onClick={() => void addScheduleEntry()}>
          Dodaj do harmonogramu
        </button>
        <button className="btn ghost" disabled={busy} onClick={() => void runDue()}>
          Uruchom zaległe
        </button>
      </div>
      {schedule.entries.length > 0 && (
        <div className="muted">
          Harmonogram:{" "}
          {schedule.entries
            .map((e) => `${e.name} (co ${e.interval_minutes} min${e.last_run ? `, ostatnio ${e.last_run}` : ""})`)
            .join(" · ")}
        </div>
      )}

      {watchLog.length > 0 && (
        <div className="muted">Uruchomienia watch: {watchLog.join(" · ")}</div>
      )}

      {pipeline.steps.map((s, i) => (
        <div key={i} className="automation-step">
          <span>{i + 1}. {s.program} {s.args.join(" ")}</span>
          <button
            className="ghost small"
            onClick={() =>
              setPipeline({ ...pipeline, steps: pipeline.steps.filter((_, j) => j !== i) })
            }
          >
            Usuń
          </button>
        </div>
      ))}

      <div className="project-actions">
        <button className="btn run" disabled={busy || pipeline.steps.length === 0} onClick={() => void run()}>
          {busy ? "Uruchamiam..." : "Uruchom pipeline"}
        </button>
        <button className="btn ghost" onClick={() => void save()}>
          Zapisz
        </button>
      </div>

      {error && <div className="alert-row">{error}</div>}
      {outcome && (
        <div className="automation-outcome">
          <div className={outcome.success ? "ok-text" : "error-text"}>
            {outcome.success ? "Sukces" : "Błąd"} · {outcome.steps.length} kroków
          </div>
          {outcome.steps.map((s, i) => (
            <div key={i} className="automation-step">
              <span>
                {s.name} — {s.success ? "OK" : "BŁĄD"} ({s.duration_ms.toFixed(1)} ms)
              </span>
              {s.output.trim() && <pre className="console-out">{s.output}</pre>}
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
