# Architektura RustRunner

RustRunner to lokalna aplikacja desktopowa: **Tauri 2** (Rust) + **React 19 / TypeScript** + **Monaco Editor**.
Cała logika wykonawcza, pomiarowa i bezpieczeństwa żyje w Ruście; frontend jest cienką warstwą prezentacji.

## 1. Struktura katalogów

```
src-tauri/src/
  core/        logika aplikacji: błędy, wykonawca kodu, operacje na plikach
  runners/     providerzy języków (detekcja, plan kompilacji, uruchomienie)
  process/     uruchamianie procesów potomnych, rejestr, anulowanie, kompilacja
  monitor/     próbkowanie pamięci i CPU procesu (sysinfo)
  benchmark/   wielokrotne uruchomienia, statystyki, eksport raportów
  database/    historia uruchomień (SQLite, rusqlite)
  config/      ustawienia użytkownika (JSON w katalogu konfiguracji)
  security/    warstwa sandbox (limity, profil bezpieczeństwa)
  plugins/     rejestr rozszerzeń (języki, narzędzia) — faza 10
  ui/          komendy Tauri (commands.rs) i stan aplikacji (state.rs)
src/
  lib/         typy i wywołania komend (api.ts), języki, formatowanie
  components/  TopBar, SidePanel, EditorTabs, BottomPanel, RightPanel, SettingsModal
  App.tsx      kompozycja layoutu i stanu sesji
```

Zasada: **żaden moduł nie zna UI**. Komendy Tauri w `ui/commands.rs` są jedynym miejscem, które tłumaczy
`AppError` na `String` dla frontendu.

## 2. Przepływ komunikacji

```
React (invoke)  ──►  ui::commands  ──►  core::executor  ──►  runners (plan)  ──►  process (spawn)
                        │                     │                                    │
                        │                     └──► monitor::MemoryTracker ◄──────────┘
                        ├──► benchmark (N x execute)
                        ├──► database (zapis historii)
                        └──► config (odczyt/zapis ustawień)
```

- Frontend woła komendy przez `@tauri-apps/api/core` (`invoke`).
- Komendy są asynchroniczne (`tokio`), więc nie blokują wątku UI.
- Wynik wraca jako serializowany `ExecutionResult` / `BenchmarkResult` / `RunRecord`.

## 3. Zarządzanie procesami

1. `core::executor::prepare` tworzy katalog tymczasowy (`tempfile::TempDir`), zapisuje źródło i pyta runner
   o `CompilePlan` (program kompilatora + argumenty, program uruchomieniowy + argumenty).
2. `process::compile` uruchamia kompilator z limitem czasu 120 s i zwraca `CompileOutput`.
3. `process::execute`:
   - rejestruje proces w `ProcessRegistry` (id → `RunningProcess { child, cancelled }`),
   - podłącza `stdin` (zapisywany w tle), przechwytuje `stdout`/`stderr` przez `tokio::spawn`,
   - w pętli co 5 ms sprawdza `try_wait`, próbkuje pamięć/CPU i wymusza limit RAM,
   - po upływie `timeout_ms` wysyła `start_kill()` i oznacza `timed_out`,
   - `ProcessRegistry::cancel(id)` / `cancel_all()` ustawia flagę `cancelled` i zabija proces.
4. Katalog tymczasowy jest usuwany przy dropie `ExecutionArtifacts`.

## 4. Bezpieczeństwo

- Limity: czas (`timeout_ms`), pamięć (`memory_limit_mb`), CPU (próbkowanie + ubicie po przekroczeniu limitu).
- `security::sandbox` nakłada ograniczenia zależne od platformy i **zawsze zwraca `SandboxResult`**
  z jawnym komunikatem, gdy pełna izolacja nie jest dostępna (Windows: brak Job Objects — proces działa
  z uprawnieniami użytkownika i aplikacja to komunikuje).
- Na Linuksie dostępny jest `RLIMIT_AS` (limit pamięci adresowej) przez `pre_exec`.
- Nie ma pobierania kodu z sieci; wszystko działa lokalnie.

## 5. Przenośność

| Obszar | Windows | Linux |
|---|---|---|
| Nazwy narzędzi | `python`, `gcc`, `dotnet` | `python3`, `gcc`, `dotnet` |
| Limity pamięci | próbkowanie + ubicie | `RLIMIT_AS` + próbkowanie |
| Ścieżki | `\` | `/` |
| Katalog danych | `%APPDATA%` (directories) | `~/.config` / `~/.local/share` |

## 6. Rozszerzanie

- Nowy język = nowy plik w `runners/` implementujący `LanguageRunner` + wpis w `Language::all()`.
- Docelowo (faza 3/10) rejestr providerów i pluginów ma być dynamiczny (manifest + katalog pluginów),
  bez zmian w silniku wykonawczym.
