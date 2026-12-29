import { useCallback, useEffect, useState } from "react";
import { api } from "../lib/api";
import type { TrendReport } from "../lib/api";

export function TrendPanel() {
  const [trends, setTrends] = useState<TrendReport[]>([]);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      setTrends(await api.listBenchmarkTrends());
      setError(null);
    } catch (err) {
      setError(String(err));
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  return (
    <div className="trend-panel">
      <div className="perflab-row">
        <button className="btn ghost" onClick={() => void refresh()}>
          Odśwież trendy
        </button>
        <span className="muted">
          Zapisane pomiary: {trends.length === 0 ? "brak" : trends.length}
        </span>
      </div>

      {error && <div className="alert-row">{error}</div>}

      {trends.length > 0 && (
        <table className="bench-table">
          <thead>
            <tr>
              <th>Czas</th>
              <th>Język</th>
              <th>Plik</th>
              <th>Mediana</th>
              <th>RAM</th>
            </tr>
          </thead>
          <tbody>
            {trends
              .slice()
              .reverse()
              .map((t, i) => (
                <tr key={i}>
                  <td>{t.points[0]?.label ?? "—"}</td>
                  <td>{t.language}</td>
                  <td>{t.file_name}</td>
                  <td>{t.points[0]?.median_ms.toFixed(2) ?? "—"} ms</td>
                  <td>{t.points[0]?.peak_memory_mb.toFixed(1) ?? "—"} MB</td>
                </tr>
              ))}
          </tbody>
        </table>
      )}
    </div>
  );
}
