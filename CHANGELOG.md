# Changelog

Format: [Keep a Changelog](https://keepachangelog.com/pl/1.1.0/), wersjonowanie semantyczne.

## [0.1.0] — 2026-12-29

### Dodane
- Szkielet aplikacji Tauri 2 + React 19 + TypeScript + Monaco Editor.
- 10 języków: Rust, C, C++, Python, JavaScript, TypeScript, Java, Go, C#, Kotlin.
- Wykrywanie kompilatorów/interpreterów, wersji i brakujących narzędzi.
- Wykonawca kodu: kompilacja, uruchomienie w osobnym procesie, stdin/args, stdout/stderr, kod wyjścia.
- Limity czasu i pamięci, anulowanie procesu (STOP), pomiar peak RAM i średniego CPU.
- Benchmark: N powtórzeń, średnia/min/max/mediana/odchylenie std., czas kompilacji, wykres, eksport CSV/JSON/HTML.
- Historia uruchomień w SQLite (filtrowanie, usuwanie, czyszczenie).
- Interfejs: pasek górny, panel plików i historii, edytor z kartami, dolny panel (Console/Errors/Build/Benchmark/Performance/Input), prawy panel statystyk i środowisk, modal ustawień, przeciągane panele, skróty klawiszowe.
- Warstwa sandbox z jawnym komunikatem o braku pełnej izolacji na Windowsie; `RLIMIT_AS` na Linuksie.
- Testy: 17 jednostkowych + 6 integracyjnych.
- Dokumentacja: ARCHITECTURE.md, ROADMAP.md, CONTRIBUTING.md.

### Znane ograniczenia
- Brak pełnej izolacji procesu na Windowsie (Job Objects).
- Eksplorator nie rozwija podkatalogów.
- Brak przykładów kodu, szablonów projektów i systemu pluginów.
