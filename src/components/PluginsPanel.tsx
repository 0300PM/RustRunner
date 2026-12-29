import { useCallback, useEffect, useState } from "react";
import { api } from "../lib/api";
import type { PluginInfo } from "../lib/api";

export function PluginsPanel() {
  const [plugins, setPlugins] = useState<PluginInfo[]>([]);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      setPlugins(await api.listPlugins());
      setError(null);
    } catch (err) {
      setError(String(err));
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  return (
    <div className="plugins">
      <div className="plugins-head">
        <button className="btn ghost" onClick={() => void refresh()}>
          Odśwież
        </button>
        <span className="muted">
          {plugins.length === 0
            ? "Brak pluginów — umieść manifest plugin.json w katalogu danych aplikacji"
            : `${plugins.length} pluginów`}
        </span>
      </div>

      {error && <div className="alert-row">{error}</div>}

      {plugins.map((p) => (
        <div key={p.path} className="plugin-row">
          <div className="plugin-title">
            {p.manifest.name} <span className="muted">{p.manifest.version}</span>
            <span className={p.enabled ? "ok-text" : "error-text"}>
              {p.enabled ? " aktywny" : " nieprawidłowy"}
            </span>
          </div>
          {p.manifest.description && <div className="muted">{p.manifest.description}</div>}
          <div className="muted">
            Języki: {p.manifest.languages.join(", ") || "—"} · Narzędzia:{" "}
            {p.manifest.tools.join(", ") || "—"} · Uprawnienia:{" "}
            {p.manifest.permissions.join(", ") || "—"}
          </div>
          {p.errors.map((e, i) => (
            <div key={i} className="error-text">
              {e}
            </div>
          ))}
        </div>
      ))}
    </div>
  );
}
