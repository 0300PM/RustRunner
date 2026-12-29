import { useCallback, useEffect, useMemo, useState } from "react";
import { api } from "../lib/api";
import type { DebugCapability, DebugSnapshot, LanguageId } from "../lib/api";

interface Props {
  language: LanguageId;
  code: string;
  fileName: string;
  breakpoints: number[];
  onError: (text: string) => void;
}

export function DebugPanel({ language, code, fileName, breakpoints, onError }: Props) {
  const [lines, setLines] = useState("");
  const [snapshot, setSnapshot] = useState<DebugSnapshot | null>(null);
  const [busy, setBusy] = useState(false);

  const run = useCallback(
    async (action: () => Promise<DebugSnapshot>) => {
      setBusy(true);
      try {
        setSnapshot(await action());
      } catch (err) {
        onError(String(err));
      } finally {
        setBusy(false);
      }
    },
    [onError],
  );

  const manualLines = useMemo(
    () =>
      lines
        .split(",")
        .map((v) => Number(v.trim()))
        .filter((n) => Number.isFinite(n) && n > 0),
    [lines],
  );

  const activeBreakpoints = useMemo(() => {
    const merged = new Set<number>([...breakpoints, ...manualLines]);
    return [...merged].sort((a, b) => a - b);
  }, [breakpoints, manualLines]);

  const [capability, setCapability] = useState<DebugCapability | null>(null);

  useEffect(() => {
    let cancelled = false;
    api
      .debugCapability(language)
      .then((cap) => {
        if (!cancelled) setCapability(cap);
      })
      .catch(() => undefined);
    return () => {
      cancelled = true;
    };
  }, [language]);

  const start = useCallback(() => {
    void run(() => api.debugStart(code, activeBreakpoints, fileName, language));
  }, [activeBreakpoints, code, fileName, language, run]);

  const stop = useCallback(async () => {
    try {
      await api.debugStop();
      setSnapshot(null);
    } catch (err) {
      onError(String(err));
    }
  }, [onError]);

  if (capability && !capability.supported) {
    return (
      <p className="muted">
        {capability.reason} (język: {language}).
      </p>
    );
  }

  return (
    <div className="debug">
      <div className="debug-row">
        <label className="project-custom">
          Dodatkowe breakpointy (numery linii, po przecinku)
          <input
            className="input"
            placeholder="np. 3, 7"
            value={lines}
            onChange={(e) => setLines(e.target.value)}
          />
        </label>
        <span className="muted">
          Z gutteru edytora: {breakpoints.length === 0 ? "brak" : breakpoints.join(", ")}
        </span>
        <button className="btn run" disabled={busy} onClick={start}>
          {busy ? "Debuguję..." : "Start debugowania"}
        </button>
      </div>

      <div className="debug-actions">
        <button className="btn ghost" disabled={busy || !snapshot} onClick={() => void run(() => api.debugStep("over"))}>
          Step over
        </button>
        <button className="btn ghost" disabled={busy || !snapshot} onClick={() => void run(() => api.debugStep("into"))}>
          Step into
        </button>
        <button className="btn ghost" disabled={busy || !snapshot} onClick={() => void run(() => api.debugStep("out"))}>
          Step out
        </button>
        <button className="btn ghost" disabled={busy || !snapshot} onClick={() => void run(() => api.debugContinue())}>
          Kontynuuj
        </button>
        <button className="btn ghost" disabled={!snapshot} onClick={() => void stop()}>
          Zatrzymaj
        </button>
      </div>

      {snapshot && (
        <>
          <div className="debug-status">
            <span className={snapshot.finished ? "ok-text" : "muted"}>
              {snapshot.finished ? "zakończono" : `zatrzymano: ${snapshot.reason}`}
            </span>
            {snapshot.breakpoints.length > 0 && (
              <span className="muted">
                breakpointy:{" "}
                {snapshot.breakpoints
                  .map((b) => `${b.line}${b.verified ? "" : " (niezweryfikowany)"}`)
                  .join(", ")}
              </span>
            )}
          </div>

          <div className="debug-section">
            <h4>Stos wywołań</h4>
            {snapshot.frames.length === 0 && <p className="muted">Brak ramek.</p>}
            {snapshot.frames.map((f) => (
              <div key={f.id} className="debug-frame">
                <span>{f.name}</span>
                <span className="muted">
                  {f.source ? f.source.split(/[\\/]/).pop() : "?"}:{f.line}:{f.column}
                </span>
              </div>
            ))}
          </div>

          <div className="debug-section">
            <h4>Zmienne</h4>
            {snapshot.variables.length === 0 && <p className="muted">Brak zmiennych w zakresie.</p>}
            <table className="bench-table">
              <tbody>
                {snapshot.variables.map((v, i) => (
                  <tr key={i}>
                    <td>{v.name}</td>
                    <td>{v.value}</td>
                    <td className="muted">{v.kind}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </>
      )}
    </div>
  );
}
