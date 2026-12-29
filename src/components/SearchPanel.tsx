import { useCallback, useState } from "react";
import { api } from "../lib/api";
import type { SearchHit } from "../lib/api";

interface Props {
  projectDir: string | null;
  onOpenHit: (path: string, line: number) => void;
}

export function SearchPanel({ projectDir, onOpenHit }: Props) {
  const [text, setText] = useState("");
  const [extension, setExtension] = useState("");
  const [caseSensitive, setCaseSensitive] = useState(false);
  const [hits, setHits] = useState<SearchHit[] | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const search = useCallback(async () => {
    if (!projectDir || text.trim() === "") return;
    setBusy(true);
    try {
      const result = await api.searchInProject(projectDir, {
        text,
        case_sensitive: caseSensitive,
        max_results: 200,
        file_extension: extension.trim() === "" ? null : extension.trim().replace(/^\./, ""),
      });
      setHits(result);
      setError(null);
    } catch (err) {
      setError(String(err));
    } finally {
      setBusy(false);
    }
  }, [projectDir, text, caseSensitive, extension]);

  if (!projectDir) {
    return <p className="muted">Otwórz katalog projektu, aby przeszukać pliki.</p>;
  }

  return (
    <div className="search-panel">
      <input
        className="input"
        placeholder="Szukaj w projekcie..."
        value={text}
        onChange={(e) => setText(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Enter") void search();
        }}
      />
      <div className="search-row">
        <input
          className="input"
          placeholder="rozszerzenie (np. py)"
          value={extension}
          onChange={(e) => setExtension(e.target.value)}
        />
        <label className="checkbox">
          <input
            type="checkbox"
            checked={caseSensitive}
            onChange={(e) => setCaseSensitive(e.target.checked)}
          />
          Rozróżniaj wielkość
        </label>
      </div>
      <button className="btn run" onClick={() => void search()} disabled={busy}>
        {busy ? "Szukam..." : "Szukaj"}
      </button>

      {error && <div className="alert-row">{error}</div>}
      {hits && hits.length === 0 && <p className="muted">Brak trafień.</p>}
      {hits && hits.length > 0 && (
        <div className="search-results">
          <div className="muted">{hits.length} trafień</div>
          {hits.map((h, i) => (
            <button key={i} className="search-hit" onClick={() => onOpenHit(h.path, h.line)}>
              <span className="search-hit-path">
                {h.path.split(/[\\/]/).pop()}:{h.line}
              </span>
              <span className="muted">{h.preview}</span>
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
