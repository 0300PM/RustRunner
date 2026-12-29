import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { open, save } from "@tauri-apps/plugin-dialog";
import { invoke } from "@tauri-apps/api/core";
import { api } from "./lib/api";
import type {
  AnalysisReport,
  LoadTestReport,
  EditorDiagnostic,
  BenchmarkResult,
  ExecutionResult,
  LanguageId,
  RunRecord,
  Settings,
  Snippet,
  TestCase,
  TestSuiteResult,
  ToolchainStatus,
} from "./lib/api";
import { LANGUAGES, languageById, languageInfo } from "./lib/languages";
import { TopBar } from "./components/TopBar";
import { EditorTabs, type EditorTab } from "./components/EditorTabs";
import { SidePanel, type FileNode } from "./components/SidePanel";
import { BottomPanel } from "./components/BottomPanel";
import { RightPanel } from "./components/RightPanel";
import { SettingsModal } from "./components/SettingsModal";
import { CommandPalette } from "./components/CommandPalette";
import "./styles.css";

const uid = () => `${Date.now()}-${Math.random().toString(36).slice(2, 8)}`;

function newTab(language: LanguageId, code?: string): EditorTab {
  const info = languageInfo(language);
  return {
    id: uid(),
    title: `main.${info.extension}`,
    path: null,
    language,
    code: code ?? info.template,
    dirty: false,
  };
}

interface FsEntry {
  name: string;
  path: string;
  isDir: boolean;
  children?: FsEntry[];
}

export default function App() {
  const [tabs, setTabs] = useState<EditorTab[]>([newTab("python")]);
  const [activeId, setActiveId] = useState<string>("");
  const [settings, setSettings] = useState<Settings | null>(null);
  const [toolchains, setToolchains] = useState<ToolchainStatus[]>([]);
  const [history, setHistory] = useState<RunRecord[]>([]);
  const [result, setResult] = useState<ExecutionResult | null>(null);
  const [bench, setBench] = useState<BenchmarkResult[]>([]);
  const [running, setRunning] = useState(false);
  const [benchRunning, setBenchRunning] = useState(false);
  const [suite, setSuite] = useState<TestSuiteResult | null>(null);
  const [testsRunning, setTestsRunning] = useState(false);
  const [analysis, setAnalysis] = useState<AnalysisReport | null>(null);
  const [snippets, setSnippets] = useState<Snippet[]>([]);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [breakpoints, setBreakpoints] = useState<number[]>([]);
  const [diagnostics, setDiagnostics] = useState<EditorDiagnostic[]>([]);
  const [analysisRunning, setAnalysisRunning] = useState(false);
  const [showSettings, setShowSettings] = useState(false);
  const [projectDir, setProjectDir] = useState<string | null>(null);
  const [files, setFiles] = useState<FileNode[]>([]);
  const [args, setArgs] = useState("");
  const [stdin, setStdin] = useState("");
  const [timeoutMs, setTimeoutMs] = useState(10000);
  const [memoryLimitMb, setMemoryLimitMb] = useState(512);
  const [repetitions, setRepetitions] = useState(10);
  const [statusMessage, setStatusMessage] = useState<string | null>(null);
  const [bottomHeight, setBottomHeight] = useState(260);
  const [leftWidth, setLeftWidth] = useState(240);
  const [rightWidth, setRightWidth] = useState(240);
  const dragState = useRef<{ kind: string; startX: number; startY: number; value: number } | null>(
    null,
  );

  useEffect(() => {
    if (tabs.length > 0 && !tabs.some((t) => t.id === activeId)) {
      setActiveId(tabs[0].id);
    }
  }, [tabs, activeId]);

  useEffect(() => {
    (async () => {
      try {
        const [s, tc, h] = await Promise.all([
          api.getSettings(),
          api.listToolchains(),
          api.listHistory(),
        ]);
        setSettings(s);
        setToolchains(tc);
        setHistory(h);
        setTimeoutMs(s.default_timeout_ms);
        setMemoryLimitMb(s.default_memory_limit_mb);
        setRepetitions(s.benchmark_repetitions);
      } catch (err) {
        setStatusMessage(`Błąd inicjalizacji: ${String(err)}`);
      }
    })();
  }, []);

  const activeTab = useMemo(
    () => tabs.find((t) => t.id === activeId) ?? tabs[0],
    [tabs, activeId],
  );

  const updateTab = useCallback((id: string, patch: Partial<EditorTab>) => {
    setTabs((prev) => prev.map((t) => (t.id === id ? { ...t, ...patch } : t)));
  }, []);

  const handleCodeChange = useCallback(
    (id: string, code: string) => updateTab(id, { code, dirty: true }),
    [updateTab],
  );

  const handleLanguageChange = useCallback(
    (lang: LanguageId) => {
      if (!activeTab) return;
      updateTab(activeTab.id, { language: lang });
    },
    [activeTab, updateTab],
  );

  const handleNewTab = useCallback(() => {
    const tab = newTab(activeTab?.language ?? "python");
    setTabs((prev) => [...prev, tab]);
    setActiveId(tab.id);
  }, [activeTab]);

  const handleToggleBreakpoint = useCallback((line: number) => {
    setBreakpoints((prev) =>
      prev.includes(line) ? prev.filter((l) => l !== line) : [...prev, line].sort((a, b) => a - b),
    );
  }, []);

  const handleCloseTab = useCallback(
    (id: string) => {
      setTabs((prev) => prev.filter((t) => t.id !== id));
    },
    [],
  );

  const handleOpen = useCallback(async () => {
    try {
      const selected = await open({
        multiple: false,
        filters: LANGUAGES.map((l) => ({ name: l.name, extensions: [l.extension] })),
      });
      if (!selected || typeof selected !== "string") return;
      const content = await invoke<string>("read_text_file", { path: selected });
      const detected = await api.detectLanguage(selected);
      const lang = (detected as LanguageId) ?? "python";
      const name = selected.split(/[\\/]/).pop() ?? "main";
      const tab: EditorTab = {
        id: uid(),
        title: name,
        path: selected,
        language: lang,
        code: content,
        dirty: false,
      };
      setTabs((prev) => [...prev, tab]);
      setActiveId(tab.id);
    } catch (err) {
      setStatusMessage(`Nie udało się otworzyć pliku: ${String(err)}`);
    }
  }, []);

  const handleSave = useCallback(async () => {
    if (!activeTab) return;
    try {
      let target = activeTab.path;
      if (!target) {
        target = await save({
          defaultPath: activeTab.title,
          filters: [{ name: "Kod", extensions: [languageInfo(activeTab.language).extension] }],
        });
      }
      if (!target) return;
      await invoke("write_text_file", { path: target, content: activeTab.code });
      updateTab(activeTab.id, { path: target, title: target.split(/[\\/]/).pop() ?? activeTab.title, dirty: false });
      setStatusMessage(`Zapisano: ${target}`);
    } catch (err) {
      setStatusMessage(`Nie udało się zapisać pliku: ${String(err)}`);
    }
  }, [activeTab, updateTab]);

  const refreshFiles = useCallback(async (dir: string) => {
    try {
      const entries = await invoke<FsEntry[]>("list_directory", { path: dir });
      setFiles(entries);
    } catch (err) {
      setStatusMessage(`Nie udało się odczytać katalogu: ${String(err)}`);
    }
  }, []);

  const handleNewProject = useCallback(async () => {
    try {
      const selected = await open({ directory: true, multiple: false });
      if (!selected || typeof selected !== "string") return;
      setProjectDir(selected);
      await refreshFiles(selected);
      setStatusMessage(`Projekt: ${selected}`);
    } catch (err) {
      setStatusMessage(`Nie udało się utworzyć projektu: ${String(err)}`);
    }
  }, [refreshFiles]);

  const handleOpenFile = useCallback(async (path: string) => {
    try {
      const content = await invoke<string>("read_text_file", { path });
      const detected = await api.detectLanguage(path);
      const lang = (detected as LanguageId) ?? "python";
      const name = path.split(/[\\/]/).pop() ?? "main";
      const tab: EditorTab = {
        id: uid(),
        title: name,
        path,
        language: lang,
        code: content,
        dirty: false,
      };
      setTabs((prev) => [...prev, tab]);
      setActiveId(tab.id);
    } catch (err) {
      setStatusMessage(`Nie udało się otworzyć pliku: ${String(err)}`);
    }
  }, []);

  const buildRequest = useCallback(() => {
    if (!activeTab) return null;
    const parsedArgs = args.trim() === "" ? [] : args.trim().split(/\s+/);
    return {
      language: activeTab.language,
      code: activeTab.code,
      file_name: activeTab.title,
      args: parsedArgs,
      stdin,
      timeout_ms: timeoutMs,
      memory_limit_mb: memoryLimitMb,
      sandbox: settings?.sandbox_enabled ?? true,
      security_profile: settings?.security_profile ?? "restricted",
    };
  }, [activeTab, args, stdin, timeoutMs, memoryLimitMb, settings]);

  const handleRun = useCallback(async () => {
    const request = buildRequest();
    if (!request) return;
    setRunning(true);
    setResult(null);
    try {
      const res = await api.runCode(request);
      setResult(res);
      setHistory(await api.listHistory());
    } catch (err) {
      setResult({
        run_id: "error",
        language: request.language,
        file_name: request.file_name ?? "main",
        compile: null,
        output: null,
        success: false,
        error: String(err),
      });
    } finally {
      setRunning(false);
    }
  }, [buildRequest]);

  const handleBuild = useCallback(async () => {
    const request = buildRequest();
    if (!request) return;
    setRunning(true);
    try {
      const res = await api.buildCode(request);
      setResult(res);
    } catch (err) {
      setResult({
        run_id: "error",
        language: request.language,
        file_name: request.file_name ?? "main",
        compile: null,
        output: null,
        success: false,
        error: String(err),
      });
    } finally {
      setRunning(false);
    }
  }, [buildRequest]);

  const handleStop = useCallback(async () => {
    try {
      await api.stopRun();
    } catch (err) {
      setStatusMessage(`Nie udało się zatrzymać procesu: ${String(err)}`);
    }
  }, []);

  const handleBenchmark = useCallback(async () => {
    const request = buildRequest();
    if (!request) return;
    setBenchRunning(true);
    try {
      const res = await api.runBenchmark({ ...request, repetitions, warmup_runs: 0, delay_ms: 0 });
      setBench((prev) => [...prev, res]);
      if (res.stats && !res.error) {
        await api
          .recordBenchmarkTrend(
            res.language,
            res.file_name,
            res.stats.median_ms,
            res.stats.peak_memory_mb,
          )
          .catch(() => undefined);
      }
    } catch (err) {
      setStatusMessage(`Benchmark nie powiódł się: ${String(err)}`);
    } finally {
      setBenchRunning(false);
    }
  }, [buildRequest, repetitions]);

  const handleRunTests = useCallback(
    async (cases: TestCase[]) => {
      const request = buildRequest();
      if (!request) return;
      setTestsRunning(true);
      try {
        const res = await api.runTests({ ...request, cases });
        setSuite(res);
      } catch (err) {
        setStatusMessage(`Testy nie powiodły się: ${String(err)}`);
      } finally {
        setTestsRunning(false);
      }
    },
    [buildRequest],
  );

  useEffect(() => {
    if (!activeTab) {
      setSnippets([]);
      return;
    }
    let cancelled = false;
    api
      .listSnippets(activeTab.language)
      .then((list) => {
        if (!cancelled) setSnippets(list);
      })
      .catch(() => {
        if (!cancelled) setSnippets([]);
      });
    return () => {
      cancelled = true;
    };
  }, [activeTab]);

  const handleInsertSnippet = useCallback(
    (code: string) => {
      if (!activeTab) return;
      updateTab(activeTab.id, { code, dirty: true });
      setStatusMessage("Wstawiono snippet do edytora");
    },
    [activeTab, updateTab],
  );

  const handleRunAnalysis = useCallback(async () => {
    if (!activeTab) return;
    setAnalysisRunning(true);
    try {
      const report = await api.analyzeCode({
        language: activeTab.language,
        code: activeTab.code,
        file_name: activeTab.title,
      });
      setAnalysis(report);
    } catch (err) {
      setStatusMessage(`Analiza nie powiodła się: ${String(err)}`);
    } finally {
      setAnalysisRunning(false);
    }
  }, [activeTab]);

  useEffect(() => {
    if (!activeTab) {
      setDiagnostics([]);
      return;
    }
    let cancelled = false;
    const timer = window.setTimeout(() => {
      void api
        .editorDiagnostics(activeTab.path ?? activeTab.title, activeTab.code)
        .then((list) => {
          if (!cancelled) setDiagnostics(list);
        })
        .catch(() => undefined);
    }, 400);
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [activeTab]);

  const handleLoadTest = useCallback(
    async (cases: TestCase[], count: number): Promise<LoadTestReport | null> => {
      const request = buildRequest();
      if (!request) return null;
      try {
        return await api.runLoadTest(
          { ...request, cases },
          { cases: count, concurrency: 1, timeout_ms: request.timeout_ms },
        );
      } catch (err) {
        setStatusMessage(`Test obciążeniowy nie powiódł się: ${String(err)}`);
        return null;
      }
    },
    [buildRequest],
  );

  const handleExportTests = useCallback(async () => {
    if (!suite) return;
    try {
      const rows = suite.results
        .map(
          (r) =>
            `<tr><td>${r.name}</td><td>${r.passed ? "PASS" : "FAIL"}</td><td>${r.duration_ms.toFixed(3)}</td><td>${r.message}</td></tr>`,
        )
        .join("");
      const html = `<!doctype html><html lang="pl"><head><meta charset="utf-8"><title>RustRunner — raport testów</title></head><body><h1>Raport testów</h1><p>${suite.passed}/${suite.total} zaliczonych</p><table border="1"><thead><tr><th>Test</th><th>Status</th><th>Czas (ms)</th><th>Komunikat</th></tr></thead><tbody>${rows}</tbody></table></body></html>`;
      const target = await save({
        defaultPath: "raport-testow.html",
        filters: [{ name: "HTML", extensions: ["html"] }],
      });
      if (!target) return;
      await invoke("write_text_file", { path: target, content: html });
      setStatusMessage(`Wyeksportowano: ${target}`);
    } catch (err) {
      setStatusMessage(`Eksport nie powiódł się: ${String(err)}`);
    }
  }, [suite]);

  const handleExport = useCallback(
    async (format: "csv" | "json" | "html") => {
      try {
        const content = await api.exportBenchmark(format, bench);
        const target = await save({
          defaultPath: `benchmark.${format}`,
          filters: [{ name: format.toUpperCase(), extensions: [format] }],
        });
        if (!target) return;
        await invoke("write_text_file", { path: target, content });
        setStatusMessage(`Wyeksportowano: ${target}`);
      } catch (err) {
        setStatusMessage(`Eksport nie powiódł się: ${String(err)}`);
      }
    },
    [bench],
  );

  const handleSaveSettings = useCallback(async (next: Settings) => {
    try {
      const saved = await api.updateSettings(next);
      setSettings(saved);
      setTimeoutMs(saved.default_timeout_ms);
      setMemoryLimitMb(saved.default_memory_limit_mb);
      setRepetitions(saved.benchmark_repetitions);
      setToolchains(await api.listToolchains());
      setShowSettings(false);
    } catch (err) {
      setStatusMessage(`Nie udało się zapisać ustawień: ${String(err)}`);
    }
  }, []);

  const handleDeleteHistory = useCallback(async (id: string) => {
    try {
      await api.deleteHistoryEntry(id);
      setHistory(await api.listHistory());
    } catch (err) {
      setStatusMessage(`Nie udało się usunąć wpisu: ${String(err)}`);
    }
  }, []);

  const handleClearHistory = useCallback(async () => {
    try {
      await api.clearHistory();
      setHistory([]);
    } catch (err) {
      setStatusMessage(`Nie udało się wyczyścić historii: ${String(err)}`);
    }
  }, []);

  const handleOpenHistory = useCallback((record: RunRecord) => {
    const lang = (languageById(record.language)?.id ?? "python") as LanguageId;
    const tab: EditorTab = {
      id: uid(),
      title: record.file_name,
      path: null,
      language: lang,
      code: record.stdout || "",
      dirty: false,
    };
    setTabs((prev) => [...prev, tab]);
    setActiveId(tab.id);
  }, []);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const mod = e.ctrlKey || e.metaKey;
      if (!mod) return;
      if (e.key === "Enter") {
        e.preventDefault();
        handleRun();
      } else if (e.key.toLowerCase() === "b") {
        e.preventDefault();
        handleBuild();
      } else if (e.key.toLowerCase() === "s") {
        e.preventDefault();
        handleSave();
      } else if (e.key.toLowerCase() === "o") {
        e.preventDefault();
        handleOpen();
      } else if (e.key.toLowerCase() === "n") {
        e.preventDefault();
        handleNewTab();
      } else if (e.key.toLowerCase() === "p") {
        e.preventDefault();
        setPaletteOpen(true);
      } else if (e.key === "=" || e.key === "+") {
        e.preventDefault();
        setSettings((prev) => (prev ? { ...prev, font_size: Math.min(28, prev.font_size + 1) } : prev));
      } else if (e.key === "-") {
        e.preventDefault();
        setSettings((prev) => (prev ? { ...prev, font_size: Math.max(10, prev.font_size - 1) } : prev));
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [handleRun, handleBuild, handleSave, handleOpen, handleNewTab]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const mod = e.ctrlKey || e.metaKey;
      if (!mod || !e.shiftKey) return;
      const key = e.key.toLowerCase();
      if (key === "b") {
        e.preventDefault();
        void handleBenchmark();
      } else if (key === "a") {
        e.preventDefault();
        void handleRunAnalysis();
      } else if (key === "t") {
        e.preventDefault();
        void handleRunTests([]);
      } else if (key === "f") {
        e.preventDefault();
        setStatusMessage("Wyszukiwanie: zakładka „Szukaj” w panelu bocznym");
      } else if (key === "s") {
        e.preventDefault();
        void handleSave();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [handleBenchmark, handleRunAnalysis, handleRunTests, handleSave]);

  const handlePaletteCommand = useCallback(
    (id: string) => {
      switch (id) {
        case "run":
          void handleRun();
          break;
        case "build":
          void handleBuild();
          break;
        case "save":
          void handleSave();
          break;
        case "open-file":
          void handleOpen();
          break;
        case "open-project":
          void handleNewProject();
          break;
        case "new-tab":
          handleNewTab();
          break;
        case "stop":
          void handleStop();
          break;
        case "benchmark":
          void handleBenchmark();
          break;
        case "tests":
          void handleRunTests([]);
          break;
        case "analysis":
          void handleRunAnalysis();
          break;
        case "settings":
          setShowSettings(true);
          break;
        case "history":
          break;
        case "clear-console":
          setResult(null);
          break;
        default:
          break;
      }
    },
    [
      handleRun,
      handleBuild,
      handleSave,
      handleOpen,
      handleNewProject,
      handleNewTab,
      handleStop,
      handleBenchmark,
      handleRunAnalysis,
      handleRunTests,
    ],
  );

  useEffect(() => {
    const move = (e: MouseEvent) => {
      const state = dragState.current;
      if (!state) return;
      if (state.kind === "bottom") {
        setBottomHeight(Math.min(600, Math.max(120, state.value - (e.clientY - state.startY))));
      } else if (state.kind === "left") {
        setLeftWidth(Math.min(420, Math.max(160, state.value + (e.clientX - state.startX))));
      } else if (state.kind === "right") {
        setRightWidth(Math.min(420, Math.max(160, state.value - (e.clientX - state.startX))));
      }
    };
    const up = () => {
      dragState.current = null;
    };
    window.addEventListener("mousemove", move);
    window.addEventListener("mouseup", up);
    return () => {
      window.removeEventListener("mousemove", move);
      window.removeEventListener("mouseup", up);
    };
  }, []);

  const theme = settings?.theme ?? "dark";

  return (
    <div className={`app ${theme}`} data-theme={theme}>
      <TopBar
        language={activeTab?.language ?? "python"}
        running={running || benchRunning}
        onLanguageChange={handleLanguageChange}
        onRun={handleRun}
        onBuild={handleBuild}
        onStop={handleStop}
        onSettings={() => setShowSettings(true)}
        onOpen={handleOpen}
        onSave={handleSave}
        onNewProject={handleNewProject}
      />
      <div className="workspace">
        <div style={{ width: leftWidth }} className="left-col">
          <SidePanel
            projectName={projectDir ? projectDir.split(/[\\/]/).pop() ?? "" : ""}
            files={files}
            history={history}
            onOpenFile={handleOpenFile}
            onOpenHistory={handleOpenHistory}
            onDeleteHistory={handleDeleteHistory}
            onClearHistory={handleClearHistory}
            onRefreshFiles={() => projectDir && refreshFiles(projectDir)}
            snippets={snippets}
            onInsertSnippet={handleInsertSnippet}
            projectDir={projectDir}
            onProjectOutput={(text) => setStatusMessage(text)}
            onAutomationOutput={(text) => setStatusMessage(text)}
            onOpenSearchHit={(path, line) => {
              void handleOpenFile(path);
              setStatusMessage(`Linia ${line}: ${path}`);
            }}
          />
        </div>
        <div
          className="resizer vertical"
          onMouseDown={(e) =>
            (dragState.current = { kind: "left", startX: e.clientX, startY: e.clientY, value: leftWidth })
          }
        />
        <main className="center-col">
          <EditorTabs
            tabs={tabs}
            activeId={activeId}
            fontSize={settings?.font_size ?? 14}
            fontFamily={settings?.font_family ?? "JetBrains Mono"}
            theme={theme}
            onSelect={setActiveId}
            onClose={handleCloseTab}
            onChange={handleCodeChange}
            onNew={handleNewTab}
            breakpoints={breakpoints}
            onToggleBreakpoint={handleToggleBreakpoint}
            diagnostics={diagnostics}
          />
          <div
            className="resizer horizontal"
            onMouseDown={(e) =>
              (dragState.current = {
                kind: "bottom",
                startX: e.clientX,
                startY: e.clientY,
                value: bottomHeight,
              })
            }
          />
          <div style={{ height: bottomHeight }} className="bottom-col">
            <BottomPanel
              result={result}
              bench={bench}
              benchRunning={benchRunning}
              onRunBenchmark={handleBenchmark}
              onExport={handleExport}
              args={args}
              stdin={stdin}
              onArgsChange={setArgs}
              onStdinChange={setStdin}
              timeoutMs={timeoutMs}
              memoryLimitMb={memoryLimitMb}
              onTimeoutChange={setTimeoutMs}
              onMemoryLimitChange={setMemoryLimitMb}
              repetitions={repetitions}
              onRepetitionsChange={setRepetitions}
              suite={suite}
              testsRunning={testsRunning}
              onRunTests={handleRunTests}
              onLoadTest={handleLoadTest}
              onExportTests={handleExportTests}
              analysis={analysis}
              analysisRunning={analysisRunning}
              onRunAnalysis={handleRunAnalysis}
              activeTab={
                activeTab
                  ? { language: activeTab.language, code: activeTab.code, title: activeTab.title }
                  : null
              }
              onStatus={(text) => setStatusMessage(text)}
              breakpoints={breakpoints}
            />
          </div>
        </main>
        <div
          className="resizer vertical"
          onMouseDown={(e) =>
            (dragState.current = {
              kind: "right",
              startX: e.clientX,
              startY: e.clientY,
              value: rightWidth,
            })
          }
        />
        <div style={{ width: rightWidth }} className="right-col">
          <RightPanel result={result} running={running} toolchains={toolchains} />
        </div>
      </div>
      {statusMessage && (
        <div className="status-bar" onClick={() => setStatusMessage(null)}>
          {statusMessage}
        </div>
      )}
      {paletteOpen && (
        <CommandPalette
          onClose={() => setPaletteOpen(false)}
          onRun={handlePaletteCommand}
        />
      )}
      {showSettings && settings && (
        <SettingsModal
          settings={settings}
          toolchains={toolchains}
          onClose={() => setShowSettings(false)}
          onSave={handleSaveSettings}
        />
      )}
    </div>
  );
}
