import { useCallback, useEffect, useState } from "react";
import { api } from "../lib/api";
import type { Settings } from "../lib/api";

interface Props {
  onRestored: (settings: Settings) => void;
}

export function BackupSection({ onRestored }: Props) {
  const [backups, setBackups] = useState<string[]>([]);
  const [message, setMessage] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      setBackups(await api.listConfigBackups());
    } catch (err) {
      setMessage(String(err));
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const create = useCallback(async () => {
    try {
      const path = await api.createConfigBackup();
      setMessage(`Utworzono kopię: ${path}`);
      await refresh();
    } catch (err) {
      setMessage(String(err));
    }
  }, [refresh]);

  const restore = useCallback(
    async (path: string) => {
      try {
        const settings = await api.restoreConfigBackup(path);
        onRestored(settings);
        setMessage("Przywrócono ustawienia z kopii");
      } catch (err) {
        setMessage(String(err));
      }
    },
    [onRestored],
  );

  return (
    <div className="backup-section">
      <div className="project-actions">
        <button className="btn ghost" onClick={() => void create()}>
          Utwórz kopię ustawień
        </button>
        <button className="btn ghost" onClick={() => void refresh()}>
          Odśwież listę
        </button>
      </div>
      {message && <div className="muted">{message}</div>}
      {backups.length === 0 && <p className="muted">Brak kopii zapasowych.</p>}
      {backups.map((path) => (
        <div key={path} className="automation-step">
          <span className="muted">{path.split(/[\\/]/).pop()}</span>
          <button className="ghost small" onClick={() => void restore(path)}>
            Przywróć
          </button>
        </div>
      ))}
    </div>
  );
}
