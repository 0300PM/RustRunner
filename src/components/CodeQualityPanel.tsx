import type { AnalysisReport } from "../lib/api";

interface Props {
  report: AnalysisReport | null;
  running: boolean;
  onRun: () => void;
}

export function CodeQualityPanel({ report, running, onRun }: Props) {
  return (
    <div className="quality">
      <div className="quality-head">
        <button className="btn run" onClick={onRun} disabled={running}>
          {running ? "Analizuję..." : "Analizuj kod"}
        </button>
        {report && <span className="quality-summary">{report.summary}</span>}
      </div>

      {report && (
        <>
          {report.findings.length === 0 && (
            <p className="muted">Brak trafień reguł heurystycznych.</p>
          )}
          <table className="bench-table">
            <thead>
              <tr>
                <th>Linia</th>
                <th>Reguła</th>
                <th>Poziom</th>
                <th>Komunikat</th>
              </tr>
            </thead>
            <tbody>
              {report.findings.map((f, i) => (
                <tr key={i}>
                  <td>{f.line}</td>
                  <td>{f.rule}</td>
                  <td className={f.severity === "warning" ? "error-text" : "muted"}>
                    {f.severity}
                  </td>
                  <td>{f.message}</td>
                </tr>
              ))}
            </tbody>
          </table>

          {report.tools.length > 0 && (
            <div className="quality-tools">
              {report.tools.map((t, i) => (
                <div key={i} className="quality-tool">
                  <span className="muted">
                    {t.name}: {t.available ? `exit ${t.exit_code ?? "—"}` : "niedostępne"}
                  </span>
                  {t.output && <pre className="console-out">{t.output}</pre>}
                </div>
              ))}
            </div>
          )}
        </>
      )}
    </div>
  );
}
