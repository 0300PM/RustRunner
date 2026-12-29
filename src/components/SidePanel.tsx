import { useState } from "react";
import { formatDate, formatMs } from "../lib/format";
import { ProjectPanel } from "./ProjectPanel";
import { SearchPanel } from "./SearchPanel";
import { AutomationPanel } from "./AutomationPanel";
import type { RunRecord, Snippet } from "../lib/api";

export interface FileNode {
  name: string;
  path: string;
  isDir: boolean;
  children?: FileNode[];
}

interface Props {
  projectName: string;
  files: FileNode[];
  history: RunRecord[];
  onOpenFile: (path: string) => void;
  onOpenHistory: (record: RunRecord) => void;
  onDeleteHistory: (id: string) => void;
  onClearHistory: () => void;
  onRefreshFiles: () => void;
  snippets: Snippet[];
  onInsertSnippet: (code: string) => void;
  projectDir: string | null;
  onProjectOutput: (text: string) => void;
  onOpenSearchHit: (path: string, line: number) => void;
  onAutomationOutput: (text: string) => void;
}

export function SidePanel({
  projectName,
  files,
  history,
  onOpenFile,
  onOpenHistory,
  onDeleteHistory,
  onClearHistory,
  onRefreshFiles,
  snippets,
  onInsertSnippet,
  projectDir,
  onProjectOutput,
  onOpenSearchHit,
  onAutomationOutput,
}: Props) {
  const [tab, setTab] = useState<
    "files" | "history" | "snippets" | "project" | "search" | "automation"
  >("files");
  const [filter, setFilter] = useState("");

  const filteredHistory = history.filter(
    (r) =>
      filter.trim() === "" ||
      r.file_name.toLowerCase().includes(filter.toLowerCase()) ||
      r.language.toLowerCase().includes(filter.toLowerCase()),
  );

  return (
    <aside className="side-panel">
      <div className="side-tabs">
        <button
          className={tab === "files" ? "active" : ""}
          onClick={() => setTab("files")}
        >
          Pliki
        </button>
        <button
          className={tab === "history" ? "active" : ""}
          onClick={() => setTab("history")}
        >
          Historia
        </button>
        <button
          className={tab === "snippets" ? "active" : ""}
          onClick={() => setTab("snippets")}
        >
          Snippety
        </button>
        <button
          className={tab === "project" ? "active" : ""}
          onClick={() => setTab("project")}
        >
          Projekt
        </button>
        <button
          className={tab === "search" ? "active" : ""}
          onClick={() => setTab("search")}
        >
          Szukaj
        </button>
        <button
          className={tab === "automation" ? "active" : ""}
          onClick={() => setTab("automation")}
        >
          Pipeline
        </button>
      </div>

      {tab === "files" ? (
        <div className="side-content">
          <div className="side-header">
            <span className="project-name">{projectName || "Bez projektu"}</span>
            <button className="ghost small" onClick={onRefreshFiles} title="Odśwież">
              ↻
            </button>
          </div>
          <FileTree nodes={files} onOpen={onOpenFile} />
          {files.length === 0 && (
            <p className="muted">Brak plików. Utwórz nowy projekt lub otwórz plik.</p>
          )}
        </div>
      ) : tab === "automation" ? (
        <div className="side-content">
          <AutomationPanel projectDir={projectDir} onOutput={onAutomationOutput} />
        </div>
      ) : tab === "search" ? (
        <div className="side-content">
          <SearchPanel projectDir={projectDir} onOpenHit={onOpenSearchHit} />
        </div>
      ) : tab === "project" ? (
        <div className="side-content">
          <ProjectPanel projectDir={projectDir} onOutput={onProjectOutput} />
        </div>
      ) : tab === "snippets" ? (
        <div className="side-content">
          {snippets.length === 0 && <p className="muted">Brak snippetów dla tego języka.</p>}
          {snippets.map((sn, i) => (
            <div key={i} className="snippet-row">
              <div className="snippet-title">{sn.title}</div>
              <div className="muted">{sn.description}</div>
              <pre className="snippet-code">{sn.code}</pre>
              <button className="ghost small" onClick={() => onInsertSnippet(sn.code)}>
                Wstaw do edytora
              </button>
            </div>
          ))}
        </div>
      ) : (
        <div className="side-content">
          <div className="side-header">
            <input
              className="input small"
              placeholder="Filtruj historię..."
              value={filter}
              onChange={(e) => setFilter(e.target.value)}
            />
            <button className="ghost small" onClick={onClearHistory} title="Wyczyść historię">
              ⌫
            </button>
          </div>
          <div className="history-list">
            {filteredHistory.map((r) => (
              <div key={r.id} className="history-item" onClick={() => onOpenHistory(r)}>
                <div className="history-row">
                  <span className="history-file">{r.file_name}</span>
                  <span className="badge">{r.language}</span>
                </div>
                <div className="history-row small">
                  <span>{formatDate(r.created_at)}</span>
                  <span>{formatMs(r.execution_time_ms)}</span>
                </div>
                <div className="history-row small">
                  <span>exit: {r.exit_code ?? "—"}</span>
                  <button
                    className="ghost small"
                    onClick={(e) => {
                      e.stopPropagation();
                      onDeleteHistory(r.id);
                    }}
                  >
                    Usuń
                  </button>
                </div>
              </div>
            ))}
            {filteredHistory.length === 0 && <p className="muted">Brak wpisów historii.</p>}
          </div>
        </div>
      )}
    </aside>
  );
}

function FileTree({
  nodes,
  onOpen,
}: {
  nodes: FileNode[];
  onOpen: (path: string) => void;
}) {
  return (
    <div className="file-tree">
      {nodes.map((node) =>
        node.isDir ? (
          <div key={node.path} className="file-node dir">
            <span className="file-icon">▾</span>
            <span className="file-name">{node.name}</span>
            <div className="file-children">
              <FileTree nodes={node.children ?? []} onOpen={onOpen} />
            </div>
          </div>
        ) : (
          <button key={node.path} className="file-node file" onClick={() => onOpen(node.path)}>
            <span className="file-icon">▸</span>
            <span className="file-name">{node.name}</span>
          </button>
        ),
      )}
    </div>
  );
}
