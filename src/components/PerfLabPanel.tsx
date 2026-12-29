import { useCallback, useState } from "react";
import { api } from "../lib/api";
import type { LanguageId, VariantComparison } from "../lib/api";

interface Props {
  language: LanguageId;
  code: string;
  onOutput: (text: string) => void;
}

const DEFAULT_VARIANTS = "-O0:gcc:-O0\n-O2:gcc:-O2\n-O3:gcc:-O3";

export function PerfLabPanel({ language, code, onOutput }: Props) {
  const [spec, setSpec] = useState(DEFAULT_VARIANTS);
  const [repetitions, setRepetitions] = useState(5);
  const [result, setResult] = useState<VariantComparison | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const run = useCallback(async () => {
    const variants = spec
      .split("\n")
      .map((line) => line.trim())
      .filter(Boolean)
      .map((line) => {
        const [label, compiler, ...flags] = line.split(":");
        return {
          label: (label ?? "wariant").trim(),
          compiler: (compiler ?? "gcc").trim(),
          flags: flags.join(":").split(/\s+/).filter(Boolean),
        };
      });
    if (variants.length === 0) return;
    setBusy(true);
    try {
      const res = await api.runPerflab(language, code, variants, repetitions, 15000);
      setResult(res);
      onOutput(res.summary);
      setError(null);
    } catch (err) {
      setError(String(err));
    } finally {
      setBusy(false);
    }
  }, [language, code, spec, repetitions, onOutput]);

  return (
    <div className="perflab">
      <label className="project-custom">
        Warianty (etykieta:kompilator:flagi — jeden na linię)
        <textarea
          className="input textarea"
          rows={4}
          value={spec}
          onChange={(e) => setSpec(e.target.value)}
        />
      </label>
      <div className="perflab-row">
        <label className="project-custom">
          Powtórzenia
          <input
            type="number"
            className="input"
            min={1}
            value={repetitions}
            onChange={(e) => setRepetitions(Number(e.target.value) || 1)}
          />
        </label>
        <button className="btn run" disabled={busy} onClick={() => void run()}>
          {busy ? "Kompiluję..." : "Porównaj warianty"}
        </button>
      </div>

      {error && <div className="alert-row">{error}</div>}
      {result && (
        <>
          <div className="perflab-summary">{result.summary}</div>
          <table className="bench-table">
            <thead>
              <tr>
                <th>Wariant</th>
                <th>Kompilacja</th>
                <th>Mediana</th>
                <th>Min</th>
                <th>Max</th>
                <th>RAM</th>
                <th>Status</th>
              </tr>
            </thead>
            <tbody>
              {result.variants.map((v, i) => (
                <tr key={i}>
                  <td>{v.label}</td>
                  <td>{v.compile_time_ms.toFixed(0)} ms</td>
                  <td>{v.median_ms.toFixed(2)}</td>
                  <td>{v.min_ms.toFixed(2)}</td>
                  <td>{v.max_ms.toFixed(2)}</td>
                  <td>{v.peak_memory_mb.toFixed(1)} MB</td>
                  <td className={v.success ? "ok-text" : "error-text"}>
                    {v.success ? (v.label === result.fastest ? "NAJSZYBSZY" : "OK") : "BŁĄD"}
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
