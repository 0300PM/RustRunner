import { useCallback, useState } from "react";
import { formatMs } from "../lib/format";
import type { LoadTestReport, TestCase, TestSuiteResult } from "../lib/api";

interface Props {
  suite: TestSuiteResult | null;
  running: boolean;
  onRun: (cases: TestCase[]) => void;
  onExport: () => void;
  onLoadTest: (cases: TestCase[], count: number) => Promise<LoadTestReport | null>;
}

const EMPTY_CASE: TestCase = {
  name: "test",
  input: "",
  expected_output: "",
  timeout_ms: null,
  memory_limit_mb: null,
  args: [],
};

export function TestLabPanel({ suite, running, onRun, onExport, onLoadTest }: Props) {
  const [cases, setCases] = useState<TestCase[]>([EMPTY_CASE]);
  const [draft, setDraft] = useState<TestCase>(EMPTY_CASE);
  const [loadCount, setLoadCount] = useState(20);
  const [loadReport, setLoadReport] = useState<LoadTestReport | null>(null);
  const [loadBusy, setLoadBusy] = useState(false);

  const runLoad = useCallback(async () => {
    if (cases.length === 0) return;
    setLoadBusy(true);
    try {
      const report = await onLoadTest(cases, Math.max(1, loadCount));
      setLoadReport(report);
    } finally {
      setLoadBusy(false);
    }
  }, [cases, loadCount, onLoadTest]);

  const addCase = () => {
    if (!draft.name.trim()) return;
    setCases((prev) => [...prev, { ...draft, args: [...draft.args] }]);
    setDraft({ ...EMPTY_CASE, name: `test${cases.length + 1}` });
  };

  const removeCase = (index: number) => {
    setCases((prev) => prev.filter((_, i) => i !== index));
  };

  return (
    <div className="testlab">
      <div className="testlab-row">
        <label>
          Liczba przebiegów (test obciążeniowy)
          <input
            className="input"
            type="number"
            min={1}
            value={loadCount}
            onChange={(e) => setLoadCount(Number(e.target.value) || 1)}
          />
        </label>
        <button className="btn ghost" disabled={loadBusy} onClick={() => void runLoad()}>
          {loadBusy ? "Obciążam..." : "Uruchom test obciążeniowy"}
        </button>
        {loadReport && (
          <span className="muted">
            {loadReport.passed}/{loadReport.total} zaliczone · średnio {loadReport.avg_ms.toFixed(2)} ms ·
            p95 {loadReport.p95_ms.toFixed(2)} ms · max {loadReport.max_ms.toFixed(2)} ms ·{" "}
            {loadReport.pass_rate_percent.toFixed(1)}%
          </span>
        )}
      </div>
      <div className="testlab-form">
        <div className="testlab-row">
          <label>
            Nazwa
            <input
              className="input"
              value={draft.name}
              onChange={(e) => setDraft({ ...draft, name: e.target.value })}
            />
          </label>
          <label>
            Argumenty
            <input
              className="input"
              value={draft.args.join(" ")}
              onChange={(e) =>
                setDraft({ ...draft, args: e.target.value.split(/\s+/).filter(Boolean) })
              }
            />
          </label>
        </div>
        <label>
          Input (stdin)
          <textarea
            className="input textarea"
            rows={2}
            value={draft.input}
            onChange={(e) => setDraft({ ...draft, input: e.target.value })}
          />
        </label>
        <label>
          Oczekiwane wyjście
          <textarea
            className="input textarea"
            rows={2}
            value={draft.expected_output}
            onChange={(e) => setDraft({ ...draft, expected_output: e.target.value })}
          />
        </label>
        <div className="testlab-row">
          <label>
            Limit czasu (ms)
            <input
              type="number"
              className="input"
              value={draft.timeout_ms ?? ""}
              onChange={(e) =>
                setDraft({ ...draft, timeout_ms: e.target.value === "" ? null : Number(e.target.value) })
              }
            />
          </label>
          <label>
            Limit RAM (MB)
            <input
              type="number"
              className="input"
              value={draft.memory_limit_mb ?? ""}
              onChange={(e) =>
                setDraft({
                  ...draft,
                  memory_limit_mb: e.target.value === "" ? null : Number(e.target.value),
                })
              }
            />
          </label>
        </div>
        <div className="testlab-actions">
          <button className="btn ghost" onClick={addCase}>
            Dodaj przypadek
          </button>
          <button
            className="btn run"
            disabled={running || cases.length === 0}
            onClick={() => onRun(cases)}
          >
            {running ? "Testuję..." : "Uruchom testy"}
          </button>
          <button className="btn ghost" disabled={!suite} onClick={onExport}>
            Eksport HTML
          </button>
        </div>
      </div>

      <div className="testlab-cases">
        {cases.map((c, i) => (
          <div key={i} className="testlab-case">
            <span className="testlab-case-name">{c.name}</span>
            <span className="muted">in: {c.input || "—"}</span>
            <span className="muted">out: {c.expected_output || "—"}</span>
            <button className="ghost small" onClick={() => removeCase(i)}>
              Usuń
            </button>
          </div>
        ))}
      </div>

      {suite && (
        <div className="testlab-results">
          <div className="testlab-summary">
            {suite.passed}/{suite.total} zaliczonych
            {suite.failed > 0 ? `, ${suite.failed} niezaliczonych` : ""}
          </div>
          <table className="bench-table">
            <thead>
              <tr>
                <th>Test</th>
                <th>Status</th>
                <th>Czas</th>
                <th>Exit</th>
                <th>Komunikat</th>
              </tr>
            </thead>
            <tbody>
              {suite.results.map((r, i) => (
                <tr key={i}>
                  <td>{r.name}</td>
                  <td className={r.passed ? "ok-text" : "error-text"}>
                    {r.passed ? "PASS" : "FAIL"}
                  </td>
                  <td>{formatMs(r.duration_ms)}</td>
                  <td>{r.exit_code ?? "—"}</td>
                  <td>{r.message}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
