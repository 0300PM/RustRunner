import { useCallback, useEffect, useState } from "react";
import { api } from "../lib/api";
import type { PerformanceDashboard } from "../lib/api";

export function DashboardPanel() {
  const [data, setData] = useState<PerformanceDashboard | null>(null);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      setData(await api.performanceDashboard());
      setError(null);
    } catch (err) {
      setError(String(err));
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const max = data ? Math.max(1, ...data.by_language.map((p) => p.value)) : 1;

  return (
    <div className="dashboard-panel">
      <div className="perflab-row">
        <button className="btn ghost" onClick={() => void refresh()}>
          Odśwież dashboard
        </button>
        {data && <span className="muted">Uruchomień w historii: {data.runs}</span>}
      </div>

      {error && <div className="alert-row">{error}</div>}

      {data && data.runs === 0 && (
        <p className="muted">Brak historii uruchomień — uruchom kod, aby zobaczyć statystyki.</p>
      )}

      {data && data.runs > 0 && (
        <>
          <div className="dashboard-cards">
            <div className="dashboard-card">
              <span className="muted">Średni czas</span>
              <strong>{data.avg_execution_ms.toFixed(2)} ms</strong>
            </div>
            <div className="dashboard-card">
              <span className="muted">Średni RAM</span>
              <strong>{data.avg_memory_mb.toFixed(1)} MB</strong>
            </div>
            <div className="dashboard-card">
              <span className="muted">Szczyt RAM</span>
              <strong>{data.peak_memory_mb.toFixed(1)} MB</strong>
            </div>
            <div className="dashboard-card">
              <span className="muted">Odsetek błędów</span>
              <strong>{data.failure_rate_percent.toFixed(1)}%</strong>
            </div>
          </div>

          <div className="dashboard-bars">
            {data.by_language.map((p) => (
              <div key={p.label} className="dashboard-bar-row">
                <span className="dashboard-bar-label">{p.label}</span>
                <div className="dashboard-bar-track">
                  <div
                    className="dashboard-bar-fill"
                    style={{ width: `${Math.max(2, (p.value / max) * 100)}%` }}
                  />
                </div>
                <span className="muted">{p.value.toFixed(2)} ms</span>
              </div>
            ))}
          </div>
        </>
      )}
    </div>
  );
}
