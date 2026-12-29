import { useEffect, useMemo, useRef, useState } from "react";
import Editor from "@monaco-editor/react";
import { LANGUAGES, languageById } from "../lib/languages";
import type { EditorDiagnostic, LanguageId } from "../lib/api";

export interface EditorTab {
  id: string;
  title: string;
  path: string | null;
  language: LanguageId;
  code: string;
  dirty: boolean;
}

interface Props {
  tabs: EditorTab[];
  activeId: string;
  fontSize: number;
  fontFamily: string;
  theme: string;
  onSelect: (id: string) => void;
  onClose: (id: string) => void;
  onChange: (id: string, code: string) => void;
  onNew: () => void;
  breakpoints: number[];
  onToggleBreakpoint: (line: number) => void;
  diagnostics: EditorDiagnostic[];
}

export function EditorTabs({
  tabs,
  activeId,
  fontSize,
  fontFamily,
  theme,
  onSelect,
  onClose,
  onChange,
  onNew,
  breakpoints,
  onToggleBreakpoint,
  diagnostics,
}: Props) {
  const active = tabs.find((t) => t.id === activeId) ?? tabs[0];
  const [showHints, setShowHints] = useState(true);
  const editorRef = useRef<unknown>(null);
  const breakpointHandler = useRef(onToggleBreakpoint);
  breakpointHandler.current = onToggleBreakpoint;
  const breakpointRenderer = useRef<((lines: number[]) => void) | null>(null);
  const markerRenderer = useRef<((list: EditorDiagnostic[]) => void) | null>(null);
  const monacoRef = useRef<unknown>(null);

  useEffect(() => {
    breakpointRenderer.current?.(breakpoints);
  }, [breakpoints]);

  useEffect(() => {
    markerRenderer.current?.(diagnostics);
  }, [diagnostics]);

  useEffect(() => {
    if (editorRef.current && typeof (editorRef.current as { updateOptions: Function }).updateOptions === "function") {
      (editorRef.current as { updateOptions: (o: object) => void }).updateOptions({
        fontSize,
        fontFamily,
      });
    }
  }, [fontSize, fontFamily]);

  const hints = useMemo(() => {
    if (!active) return [];
    const info = languageById(active.language);
    return info ? [info.name, `rozszerzenie .${info.extension}`] : [];
  }, [active]);

  if (!active) {
    return (
      <div className="editor-empty">
        <p>Brak otwartego pliku.</p>
        <button className="btn primary" onClick={onNew}>
          Nowy plik
        </button>
      </div>
    );
  }

  return (
    <div className="editor-pane">
      <div className="tabs-bar">
        {tabs.map((tab) => (
          <div
            key={tab.id}
            className={`tab ${tab.id === activeId ? "active" : ""}`}
            onClick={() => onSelect(tab.id)}
            title={tab.path ?? tab.title}
          >
            <span className="tab-dot" />
            <span className="tab-title">
              {tab.title}
              {tab.dirty ? " •" : ""}
            </span>
            <button
              className="tab-close"
              onClick={(e) => {
                e.stopPropagation();
                onClose(tab.id);
              }}
              aria-label={`Zamknij ${tab.title}`}
            >
              ×
            </button>
          </div>
        ))}
        <button className="tab-new" onClick={onNew} title="Nowy plik (Ctrl+N)">
          +
        </button>
      </div>
      <div className="editor-toolbar">
        <span className="lang-badge">{languageById(active.language)?.name ?? active.language}</span>
        {showHints && hints.length > 0 && (
          <span className="hint">{hints.join(" · ")}</span>
        )}
        <span className="spacer" />
        <button className="ghost" onClick={() => setShowHints((v) => !v)}>
          {showHints ? "Ukryj podpowiedzi" : "Pokaż podpowiedzi"}
        </button>
      </div>
      {breakpoints.length > 0 && (
        <div className="breakpoint-bar">
          Breakpointy:{" "}
          {breakpoints
            .slice()
            .sort((a, b) => a - b)
            .map((line) => (
              <span key={line} className="breakpoint-chip">
                linia {line}
              </span>
            ))}
        </div>
      )}
      <div className="editor-host">
        <Editor
          height="100%"
          language={languageById(active.language)?.monaco ?? "plaintext"}
          theme={theme === "light" ? "vs" : "vs-dark"}
          value={active.code}
          onChange={(value) => onChange(active.id, value ?? "")}
          onMount={(editor, monaco) => {
            editorRef.current = editor;
            editor.updateOptions({ fontSize, fontFamily });
            const glyphs = editor.createDecorationsCollection([]);
            const renderGlyphs = (lines: number[]) => {
              glyphs.set(
                lines.map((line) => ({
                  range: new monaco.Range(line, 1, line, 1),
                  options: {
                    isWholeLine: false,
                    glyphMarginClassName: "breakpoint-glyph",
                    stickiness: monaco.editor.TrackedRangeStickiness.NeverGrowsWhenTypingAtEdges,
                  },
                })),
              );
            };
            breakpointRenderer.current = renderGlyphs;
            renderGlyphs(breakpoints);

            monacoRef.current = monaco;
            markerRenderer.current = (list: EditorDiagnostic[]) => {
              const markers = list.map((d) => ({
                severity: monaco.MarkerSeverity.Warning,
                message: d.message,
                startLineNumber: d.line,
                startColumn: d.column,
                endLineNumber: d.line,
                endColumn: Math.max(d.end_column, d.column + 1),
                source: d.source,
              }));
              monaco.editor.setModelMarkers(editor.getModel(), "rustrunner", markers);
            };
            markerRenderer.current(diagnostics);
            editor.onMouseDown((event) => {
              const target = event.target as { type?: number; position?: { lineNumber?: number } };
              if (target.type === monaco.editor.MouseTargetType.GUTTER_GLYPH_MARGIN && target.position?.lineNumber) {
                breakpointHandler.current(target.position.lineNumber);
              }
            });
          }}
          options={{
            fontSize,
            fontFamily,
            minimap: { enabled: false },
            glyphMargin: true,
            automaticLayout: true,
            tabSize: 4,
            insertSpaces: true,
            autoIndent: "full",
            suggestOnTriggerCharacters: true,
            quickSuggestions: true,
            scrollBeyondLastLine: false,
            smoothScrolling: true,
            padding: { top: 12 },
          }}
        />
      </div>
    </div>
  );
}

export function defaultLanguageOptions(): LanguageId[] {
  return LANGUAGES.map((l) => l.id);
}
