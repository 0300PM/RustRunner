import { useCallback, useEffect, useState } from "react";
import { api } from "../lib/api";
import type { Settings, Shortcut } from "../lib/api";

const LABELS: Record<string, string> = {
  run: "Uruchom",
  build: "Zbuduj",
  benchmark: "Benchmark",
  analysis: "Analiza kodu",
  tests: "Testy",
  palette: "Command Palette",
  save: "Zapisz",
  search: "Szukaj w projekcie",
};

export function ShortcutsSection({ onChanged }: { onChanged: (settings: Settings) => void }) {
  const [shortcuts, setShortcuts] = useState<Shortcut[]>([]);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      setShortcuts(await api.listShortcuts());
      setError(null);
    } catch (err) {
      setError(String(err));
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const save = useCallback(
    async (action: string, keys: string) => {
      try {
        setShortcuts(await api.saveShortcut(action, keys));
        setError(null);
        onChanged(await api.getSettings());
      } catch (err) {
        setError(String(err));
      }
    },
    [onChanged],
  );

  const reset = useCallback(async () => {
    try {
      setShortcuts(await api.resetShortcuts());
      setError(null);
      onChanged(await api.getSettings());
    } catch (err) {
      setError(String(err));
    }
  }, [onChanged]);

  return (
    <div className="shortcuts-section">
      {error && <div className="alert-row">{error}</div>}
      {shortcuts.map((s) => (
        <div key={s.action} className="shortcut-row">
          <span>{LABELS[s.action] ?? s.action}</span>
          <input
            className="input shortcut-input"
            value={s.keys}
            onChange={(e) =>
              setShortcuts((prev) =>
                prev.map((item) => (item.action === s.action ? { ...item, keys: e.target.value } : item)),
              )
            }
            onBlur={(e) => void save(s.action, e.target.value)}
          />
        </div>
      ))}
      <button className="btn ghost" onClick={() => void reset()}>
        Przywróć domyślne
      </button>
    </div>
  );
}
