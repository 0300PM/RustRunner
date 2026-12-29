import { useState } from "react";
import type { Settings, ToolchainStatus } from "../lib/api";
import { LANGUAGES } from "../lib/languages";
import { PluginsPanel } from "./PluginsPanel";
import { BackupSection } from "./BackupSection";
import { ShortcutsSection } from "./ShortcutsSection";

interface Props {
  settings: Settings;
  toolchains: ToolchainStatus[];
  onClose: () => void;
  onSave: (settings: Settings) => void;
}

export function SettingsModal({ settings, toolchains, onClose, onSave }: Props) {
  const [draft, setDraft] = useState<Settings>(settings);

  const update = <K extends keyof Settings>(key: K, value: Settings[K]) =>
    setDraft((prev) => ({ ...prev, [key]: value }));

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div className="modal" onClick={(e) => e.stopPropagation()}>
        <div className="modal-head">
          <h2>Ustawienia</h2>
          <button className="ghost" onClick={onClose}>
            ×
          </button>
        </div>
        <div className="modal-body">
          <div className="form-grid">
            <label>
              Motyw
              <select
                className="input"
                value={draft.theme}
                onChange={(e) => update("theme", e.target.value)}
              >
                <option value="dark">ciemny</option>
                <option value="light">jasny</option>
              </select>
            </label>
            <label>
              Rozmiar czcionki
              <input
                type="number"
                className="input"
                min={10}
                max={28}
                value={draft.font_size}
                onChange={(e) => update("font_size", Number(e.target.value) || 14)}
              />
            </label>
            <label>
              Czcionka
              <input
                className="input"
                value={draft.font_family}
                onChange={(e) => update("font_family", e.target.value)}
              />
            </label>
            <label>
              Domyślny limit czasu (ms)
              <input
                type="number"
                className="input"
                value={draft.default_timeout_ms}
                onChange={(e) => update("default_timeout_ms", Number(e.target.value) || 10000)}
              />
            </label>
            <label>
              Domyślny limit RAM (MB)
              <input
                type="number"
                className="input"
                value={draft.default_memory_limit_mb}
                onChange={(e) => update("default_memory_limit_mb", Number(e.target.value) || 512)}
              />
            </label>
            <label>
              Powtórzenia benchmarku
              <input
                type="number"
                className="input"
                value={draft.benchmark_repetitions}
                onChange={(e) => update("benchmark_repetitions", Number(e.target.value) || 10)}
              />
            </label>
            <label>
              Katalog projektów
              <input
                className="input"
                value={draft.projects_dir}
                onChange={(e) => update("projects_dir", e.target.value)}
              />
            </label>
            <label className="checkbox">
              <input
                type="checkbox"
                checked={draft.sandbox_enabled}
                onChange={(e) => update("sandbox_enabled", e.target.checked)}
              />
              Włącz warstwę sandbox
            </label>
            <label>
              Profil bezpieczeństwa
              <select
                className="input"
                value={draft.security_profile}
                onChange={(e) => update("security_profile", e.target.value)}
              >
                <option value="trusted">Trusted — brak ograniczeń</option>
                <option value="restricted">Restricted — ograniczony dostęp</option>
                <option value="sandbox">Sandbox — maksymalna izolacja</option>
                <option value="benchmark">Benchmark — kontrolowane warunki</option>
              </select>
            </label>
          </div>

          <h3>Ścieżki do kompilatorów</h3>
          <div className="form-grid">
            {LANGUAGES.map((l) => (
              <label key={l.id}>
                {l.name}
                <input
                  className="input"
                  placeholder="auto"
                  value={draft.compiler_paths[l.id] ?? ""}
                  onChange={(e) =>
                    update("compiler_paths", {
                      ...draft.compiler_paths,
                      [l.id]: e.target.value,
                    })
                  }
                />
              </label>
            ))}
          </div>

          <h3>Wykryte środowiska</h3>
          <div className="env-list">
            {toolchains.map((t) => (
              <div key={t.language} className="env-row">
                <span className="env-name">{t.language}</span>
                <span className={`env-dot ${t.available ? "ok" : "bad"}`} />
                <span className="env-ver">{t.path ?? "nie znaleziono"}</span>
              </div>
            ))}
          </div>
        </div>
        <div className="modal-foot">
          <button className="btn ghost" onClick={onClose}>
            Anuluj
          </button>
          <button className="btn run" onClick={() => onSave(draft)}>
            Zapisz
          </button>
        </div>
      </div>
      <div className="settings-section">
    <h3>Skróty klawiszowe</h3>
    <ShortcutsSection onChanged={onSave} />
  </div>
  <div className="settings-section">
    <h3>Kopie zapasowe</h3>
    <BackupSection onRestored={onSave} />
  </div>
  <div className="settings-section">
    <h3>Pluginy</h3>
    <PluginsPanel />
  </div>
</div>
  );
}
