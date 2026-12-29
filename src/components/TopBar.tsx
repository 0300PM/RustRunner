import { LANGUAGES } from "../lib/languages";
import type { LanguageId } from "../lib/api";

interface Props {
  language: LanguageId;
  running: boolean;
  onLanguageChange: (lang: LanguageId) => void;
  onRun: () => void;
  onBuild: () => void;
  onStop: () => void;
  onSettings: () => void;
  onOpen: () => void;
  onSave: () => void;
  onNewProject: () => void;
}

export function TopBar({
  language,
  running,
  onLanguageChange,
  onRun,
  onBuild,
  onStop,
  onSettings,
  onOpen,
  onSave,
  onNewProject,
}: Props) {
  return (
    <header className="topbar">
      <div className="brand">
        <span className="brand-mark">RR</span>
        <span className="brand-name">RustRunner</span>
      </div>
      <div className="topbar-actions">
        <select
          className="select"
          value={language}
          onChange={(e) => onLanguageChange(e.target.value as LanguageId)}
          title="Język programowania"
        >
          {LANGUAGES.map((l) => (
            <option key={l.id} value={l.id}>
              {l.name}
            </option>
          ))}
        </select>
        <button className="btn ghost" onClick={onOpen} title="Otwórz plik (Ctrl+O)">
          Otwórz
        </button>
        <button className="btn ghost" onClick={onSave} title="Zapisz (Ctrl+S)">
          Zapisz
        </button>
        <button className="btn ghost" onClick={onNewProject} title="Nowy projekt">
          Nowy projekt
        </button>
        <button className="btn run" onClick={onRun} disabled={running} title="Uruchom (Ctrl+Enter)">
          ▶ RUN
        </button>
        <button className="btn build" onClick={onBuild} disabled={running} title="Kompiluj (Ctrl+B)">
          ⚙ BUILD
        </button>
        <button className="btn stop" onClick={onStop} disabled={!running} title="Zatrzymaj">
          ■ STOP
        </button>
        <button className="btn ghost" onClick={onSettings} title="Ustawienia">
          ⚙
        </button>
      </div>
    </header>
  );
}
