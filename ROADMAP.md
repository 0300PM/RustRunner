# Roadmap RustRunner

Statusy: `TODO` · `IN_PROGRESS` · `TESTING` · `COMPLETED` · `BLOCKED`

Stan na teraz: fundament (faza 1) i większość fazy 2 działają. Kolejne fazy są zaplanowane, ale
niezaimplementowane — poniżej uczciwy stan każdego zadania.

## FAZA 1 — Stabilny fundament

| Zadanie | Status | Uwagi |
|---|---|---|
| Edytor Monaco (kolorowanie, numery linii, wcięcia, podpowiedzi) | COMPLETED | `EditorTabs.tsx` |
| Obsługa plików (otwórz/zapisz) i projektów (katalog) | COMPLETED | `core/files.rs` |
| Podstawowe wykonywanie kodu | COMPLETED | `core/executor.rs` |
| Rust, Python, C++, JavaScript | COMPLETED | + 6 innych języków |
| Konsola / terminal (stdout, stderr) | COMPLETED | panel Console/Errors |
| Przechwytywanie stdout i stderr | COMPLETED | `process/mod.rs` |
| Pomiar czasu wykonania | COMPLETED | |
| Podstawowe monitorowanie RAM | COMPLETED | `monitor/mod.rs` |
| Obsługa błędów | COMPLETED | `core/error.rs` |
| Historia uruchomień (SQLite) | COMPLETED | `database/mod.rs` |

## FAZA 2 — Zaawansowany benchmarking

| Zadanie | Status | Uwagi |
|---|---|---|
| Wielokrotne wykonywanie benchmarków | COMPLETED | `benchmark/mod.rs` |
| Rozgrzewka programu (warmup) | COMPLETED | `warmup_runs`, `delay_ms` |
| Mediana, średnia, odchylenie standardowe | COMPLETED | |
| Peak RAM, CPU | COMPLETED | |
| Porównywanie implementacji w różnych językach | COMPLETED | tabela, wykres, zapis zestawów |
| Wykrywanie anomalii w wynikach | COMPLETED | `benchmark/anomaly.rs` |
| Wykresy wydajności | COMPLETED | wykres słupkowy w panelu Benchmark |
| Eksport raportów (CSV/JSON/HTML) | COMPLETED | |
| Zapisywanie zestawów benchmarków | COMPLETED | tabela `benchmark_sets` |
| Tryb Advanced Benchmark (konfiguracja) | COMPLETED | powtórzenia, warmup, delay, limity, stdin, profil |
| Trendy wydajności | COMPLETED | `benchmark/trend.rs`, zakładka Trendy |

## FAZA 3 — Rozbudowa języków

| Zadanie | Status | Uwagi |
|---|---|---|
| Go, Java, Kotlin, C# | COMPLETED | |
| PHP, Ruby, Lua, Bash, PowerShell | COMPLETED | 15 języków łącznie |
| Swift, Zig | COMPLETED | `runners/swift.rs`, `runners/zig.rs` |
| System Language Providers (detect/validate/build/run/terminate/get_version) | COMPLETED | trait `LanguageProvider` + `StaticProvider`, walidacja i wersje |

## FAZA 4 — System projektów i workspace

| Zadanie | Status | Uwagi |
|---|---|---|
| Workspace i eksplorator (rozwijanie katalogów) | COMPLETED | rekurencyjne listowanie z limitem głębokości |
| Projekty wieloplikowe | COMPLETED | `project/mod.rs` — skanowanie źródeł, listy języków |
| Profile kompilacji / konfiguracja projektu | COMPLETED | `rustrunner.project.json` |
| Wykrywanie systemów budowania (Cargo, CMake, npm, Maven, Gradle, Go) | COMPLETED | `detect_build_system` |
| Własne polecenia build/run | COMPLETED | zakładka Projekt w panelu bocznym |

## FAZA 5 — Advanced Process Monitor

| Zadanie | Status | Uwagi |
|---|---|---|
| CPU/RAM/peak w czasie rzeczywistym | COMPLETED | panel Monitor procesu odświeżany co 300 ms |
| Threads, procesy potomne, dysk, I/O | COMPLETED | `monitor/procmon.rs` |
| Alerty po przekroczeniu limitów | COMPLETED | alerty pamięci i CPU |

## FAZA 6 — Bezpieczeństwo i Sandbox

| Zadanie | Status | Uwagi |
|---|---|---|
| Limity czasu, RAM, CPU | COMPLETED | |
| Izolacja systemu plików / sieci / uprawnień | BLOCKED | brak wymuszenia na poziomie OS; profil jawnie to raportuje |
| Profile bezpieczeństwa (Trusted/Restricted/Sandbox/Benchmark) | COMPLETED | `security/profile.rs` + wybór w ustawieniach |
| Izolacja na Windows (Job Objects) | BLOCKED | wymaga warstwy Win32 |
| `RLIMIT_AS` na Linuksie | COMPLETED | `security/sandbox.rs` |

## FAZA 7 — Test Lab

| Zadanie | Status | Uwagi |
|---|---|---|
| Przypadki testowe (input, expected, timeout, memory, args) | COMPLETED | `testlab/mod.rs` |
| Uruchamianie całego zestawu jednym przyciskiem | COMPLETED | zakładka Test Lab |
| Porównywanie oczekiwanego i rzeczywistego wyniku | COMPLETED | normalizacja CRLF |
| Raport testowy HTML | COMPLETED | eksport z zakładki Test Lab |
| Testy wydajnościowe / obciążeniowe / regresyjne | COMPLETED | `testlab/load.rs` (percentyle), `reports/mod.rs` |

## FAZA 8 — Debugger

| Zadanie | Status | Uwagi |
|---|---|---|
| Klient DAP (ramki Content-Length, stdio) | COMPLETED | `debugger/dap.rs` |
| Sesja debugowania Python (debugpy) | COMPLETED | `debugger/session.rs` |
| Breakpointy | COMPLETED | `setBreakpoints`, weryfikacja przez adapter |
| Step over/into/out | COMPLETED | komendy `next`/`stepIn`/`stepOut` |
| Stos wywołań | COMPLETED | `stackTrace` |
| Podgląd zmiennych | COMPLETED | `scopes` + `variables` |
| Zakładka Debugger | COMPLETED | `DebugPanel.tsx` |
| Adaptery DAP dla C/C++, Rust (lldb-dap) i Go (delve) | COMPLETED | `debugger/native.rs`; brak narzędzia = jawny komunikat |
| Adaptery DAP dla pozostałych języków | TODO | `debug_capability` jawnie raportuje brak |
| Edytor: klikalne breakpointy w Monaco | COMPLETED | gutter + `DebugPanel` |

## FAZA 9 — Code Analyzer

| Zadanie | Status | Uwagi |
|---|---|---|
| Reguły heurystyczne (unwrap, TODO, debug print, panic) | COMPLETED | `analyzer/mod.rs` — jawnie oznaczona jako heurystyka |
| Uruchamianie narzędzi zewnętrznych (cargo clippy, eslint, py_compile) | COMPLETED | `analyzer/tools.rs` |
| Panel Code Quality | COMPLETED | zakładka w dolnym panelu |
| Pełna integracja diagnostyki w edytorze | COMPLETED | `core/diagnostics.rs`, markery Monaco |

## FAZA 10 — Plugin System

| Zadanie | Status | Uwagi |
|---|---|---|
| Manifest pluginu (id, wersja, języki, narzędzia) | COMPLETED | `plugins/mod.rs` |
| Walidacja uprawnień (whitelist) | COMPLETED | `ALLOWED_PERMISSIONS` |
| Wykrywanie pluginów z katalogu danych | COMPLETED | `plugins::discover` |
| Instalacja manifestu z sanityzacją nazwy | COMPLETED | `plugins/loader.rs` |
| Hooki pre-run (blokujące / nieblokujące) | COMPLETED | `plugins/hooks.rs` |
| UI listy pluginów | COMPLETED | sekcja w ustawieniach |
| Dynamiczna rejestracja nowych języków przez plugin | COMPLETED | `plugins/language.rs`, `PluginLanguageProvider`, `run_plugin` |

## FAZA 11 — Advanced UI/UX

| Zadanie | Status | Uwagi |
|---|---|---|
| Layout, przeciągane panele, zakładki, motywy | COMPLETED | |
| Command Palette | COMPLETED | `ui/palette.rs`, Ctrl+P |
| Globalne wyszukiwanie w projekcie | COMPLETED | `core/search.rs`, zakładka Szukaj |
| Skróty klawiszowe | COMPLETED | Ctrl+P/Shift+B/Shift+A/Shift+T |
| Dashboard wydajności | COMPLETED | `monitor/dashboard.rs`, zakładka Dashboard |
| Własne skróty (konfigurowalne) | COMPLETED | `config/shortcuts.rs`, sekcja w ustawieniach |

## FAZA 12 — Raportowanie i eksport

| Zadanie | Status | Uwagi |
|---|---|---|
| Eksport CSV/JSON/HTML | COMPLETED | `benchmark/mod.rs` |
| Porównywanie historycznych benchmarków | COMPLETED | `reports/mod.rs`, zakładka Regresje |
| Wykrywanie regresji (próg 10%) | COMPLETED | `compare_runs` |
| Raport testów HTML | COMPLETED | `testlab::export_report` |

## FAZA 13 — Automation Engine

| Zadanie | Status | Uwagi |
|---|---|---|
| Pipeline kroków | COMPLETED | `automation/mod.rs`, zakładka Pipeline |
| Watch mode (wykrywanie zmian) | COMPLETED | `watch_once` + pętla w `AutomationPanel` (1,5 s) |
| Harmonogram | COMPLETED | `automation/schedule.rs`, „Uruchom zaległe” w panelu |

## FAZA 14 — Advanced Performance Lab

| Zadanie | Status | Uwagi |
|---|---|---|
| Porównywanie kompilatorów i flag | COMPLETED | `perflab/mod.rs`, zakładka Perf Lab |
| Regresje wydajności | COMPLETED | `reports/mod.rs` |

## FAZA 15 — Stabilizacja

| Zadanie | Status | Uwagi |
|---|---|---|
| Testy jednostkowe i integracyjne | COMPLETED | 80+ testów |
| Wersjonowanie schematu bazy | COMPLETED | `schema_migrations` |
| Kopie zapasowe konfiguracji | COMPLETED | `config/backup.rs`, sekcja w ustawieniach |
| Instalatory | BLOCKED | wymaga podpisu kodu i środowiska CI — poza zakresem kodu |
| Dokumentacja użytkownika | COMPLETED | `ARCHITECTURE.md`, `ROADMAP.md`, `CHANGELOG.md` |

## Znane problemy

- Windows: brak pełnej izolacji procesu (brak Job Objects) — aplikacja to komunikuje.
- Brak gotowych przykładów kodu i szablonów projektów.
- Debugger działa tylko dla Pythona i wymaga pakietu `debugpy` w środowisku użytkownika (brak → czytelny błąd).

## Plan kolejnych aktualizacji

1. Adaptery DAP dla kolejnych języków (lldb-dap, delve).
2. Klikalne breakpointy w edytorze Monaco.
3. Faza 10: dynamiczna rejestracja języków z pluginów.
4. Faza 13: pętla watch-mode w tle.
