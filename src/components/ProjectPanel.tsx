import { useCallback, useEffect, useState } from "react";
import { api } from "../lib/api";
import type { ProcessOutput, ProjectProfile } from "../lib/api";

interface Props {
  projectDir: string | null;
  onOutput: (text: string) => void;
}

export function ProjectPanel({ projectDir, onOutput }: Props) {
  const [profile, setProfile] = useState<ProjectProfile | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const load = useCallback(async () => {
    if (!projectDir) {
      setProfile(null);
      return;
    }
    try {
      setProfile(await api.analyzeProject(projectDir));
      setError(null);
    } catch (err) {
      setError(String(err));
    }
  }, [projectDir]);

  useEffect(() => {
    void load();
  }, [load]);

  const runCommand = useCallback(
    async (command: string[]) => {
      if (!projectDir || command.length === 0) return;
      setBusy(true);
      try {
        const out = await api.runProjectCommand(projectDir, command);
        const result: ProcessOutput = out;
        onOutput(
          `$ ${command.join(" ")}\n${result.stdout}${result.stderr}`.trim() +
            `\n[exit ${result.exit_code ?? "—"}, ${result.duration_ms.toFixed(1)} ms]`,
        );
      } catch (err) {
        setError(String(err));
      } finally {
        setBusy(false);
      }
    },
    [projectDir, onOutput],
  );

  const setCustom = useCallback(
    async (kind: "custom_build" | "custom_run", value: string) => {
      if (!projectDir || !profile) return;
      const parts = value.split(/\s+/).filter(Boolean);
      const next = { ...profile, [kind]: parts.length > 0 ? parts : null };
      setProfile(next);
      try {
        await api.saveProjectProfile(projectDir, next);
        setError(null);
      } catch (err) {
        setError(String(err));
      }
    },
    [projectDir, profile],
  );

  if (!projectDir) {
    return <p className="muted">Otwórz katalog projektu, aby zobaczyć konfigurację.</p>;
  }

  return (
    <div className="project-panel">
      {error && <div className="alert-row">{error}</div>}
      {profile && (
        <>
          <div className="project-row">
            <span className="muted">Projekt</span>
            <strong>{profile.name}</strong>
          </div>
          <div className="project-row">
            <span className="muted">Języki</span>
            <span>{profile.languages.join(", ") || "—"}</span>
          </div>
          <div className="project-row">
            <span className="muted">System budowania</span>
            <span>{profile.build_system ? profile.build_system.name : "nie wykryto"}</span>
          </div>
          <div className="project-row">
            <span className="muted">Pliki źródłowe</span>
            <span>{profile.sources.length}</span>
          </div>

          {profile.build_system && (
            <div className="project-actions">
              <button
                className="btn ghost"
                disabled={busy || profile.build_system.build_command.length === 0}
                onClick={() => void runCommand(profile.build_system!.build_command)}
              >
                Build ({profile.build_system.build_command.join(" ")})
              </button>
              <button
                className="btn run"
                disabled={busy || profile.build_system.run_command.length === 0}
                onClick={() => void runCommand(profile.build_system!.run_command)}
              >
                Run ({profile.build_system.run_command.join(" ") || "—"})
              </button>
            </div>
          )}

          <label className="project-custom">
            Własne polecenie build
            <input
              className="input"
              defaultValue={profile.custom_build?.join(" ") ?? ""}
              onBlur={(e) => void setCustom("custom_build", e.target.value)}
              placeholder="np. make release"
            />
          </label>
          <label className="project-custom">
            Własne polecenie run
            <input
              className="input"
              defaultValue={profile.custom_run?.join(" ") ?? ""}
              onBlur={(e) => void setCustom("custom_run", e.target.value)}
              placeholder="np. ./build/app"
            />
          </label>
          <div className="project-actions">
            <button
              className="btn ghost"
              disabled={busy || !profile.custom_build}
              onClick={() => profile.custom_build && void runCommand(profile.custom_build)}
            >
              Uruchom własny build
            </button>
            <button
              className="btn ghost"
              disabled={busy || !profile.custom_run}
              onClick={() => profile.custom_run && void runCommand(profile.custom_run)}
            >
              Uruchom własny run
            </button>
            <button className="btn ghost" onClick={() => void load()}>
              Odśwież
            </button>
          </div>
        </>
      )}
    </div>
  );
}
