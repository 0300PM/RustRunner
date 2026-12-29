import { useCallback, useEffect, useState } from "react";
import { api } from "../lib/api";
import type { BenchmarkRecord, RegressionReport } from "../lib/api";

export function RegressionPanel() {
  const [sets, setSets] = useState<BenchmarkRecord[]>([]);
  const [previousId, setPreviousId] = useState("");
  const [currentId, setCurrentId] = useState("");
  const [report, setReport] = useState<RegressionReport | null>(null);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      const list = await api.listBenchmarkSets(100);
      setSets(list);
      if (list.length >= 2) {
        setPreviousId(list[1].id);
        setCurrentId(list[0].id);
      }
      setError(null);
    } catch (err) {
      setError(String(err));
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const compare = useCallback(async () => {
    if (!previousId || !currentId) return;
    try {
      setReport(await api.compareBenchmarks(previousId, currentId));
      setError(null);
    } catch (err) {
      setError(String(err));
    }
  }, [previousId, currentId]);

  const label = (s: BenchmarkRecord) =>
    `${new Date(s.created_at).toLocaleString()} · ${s.language} · ${s.file_name} · ${s.result.stats.median_ms.toFixed(2)} ms`;

  return (
    <div className="regression">
      <div className="regression-head">
        <select
          className="input"
          value={previousId}
          onChange={(e) => setPreviousId(e.target.value)}
        >
          <option value="">— poprzedni pomiar —</option>
          {sets.map((s) => (
            <option key={s.id} value={s.id}>
              {label(s)}
            </option>
          ))}
        </select>
        <select
          className="input"
          value={currentId}
          onChange={(e) => setCurrentId(e.target.value)}
        >
          <option value="">— bieżący pomiar —</option>
          {sets.map((s) => (
            <option key={s.id} value={s.id}>
              {label(s)}
            </option>
          ))}
        </select>
        <button className="btn run" disabled={!previousId || !currentId} onClick={() => void compare()}>
          Porównaj
        </button>
        <button className="btn ghost" onClick={() => void refresh()}>
          Odśwież
        </button>
      </div>

      {error && <div className="alert-row">{error}</div>}
      {sets.length === 0 && (
        <p className="muted">Brak zapisanych pomiarów. Uruchom benchmark, aby dodać pierwszy.</p>
      )}

      {report && (
        <>
          <div className="regression-summary">
            regresje: {report.regressions}, poprawy: {report.improvements}
          </div>
          <table className="bench-table">
            <thead>
              <tr>
                <th>Metryka</th>
                <th>Poprzednio</th>
                <th>Teraz</th>
                <th>Zmiana</th>
                <th>Status</th>
              </tr>
            </thead>
            <tbody>
              {report.comparisons.map((c, i) => (
                <tr key={i}>
                  <td>{c.metric}</td>
                  <td>{c.previous.toFixed(2)}</td>
                  <td>{c.current.toFixed(2)}</td>
                  <td>{c.change_percent.toFixed(1)}%</td>
                  <td className={c.regressed ? "error-text" : "ok-text"}>
                    {c.regressed ? "REGRESJA" : "OK"}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </>
      )}
    </div>
  );
}
