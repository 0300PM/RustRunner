# Współpraca przy RustRunner

## Wymagania
- Rust (stable) + `cargo`
- Node.js 20+ i `npm`
- Tauri CLI 2 (`cargo install tauri-cli` lub `npm i -D @tauri-apps/cli`)

## Uruchomienie
```bash
npm install
npm run tauri dev      # tryb deweloperski
npm run tauri build    # build release
```

## Testy
```bash
cargo test --manifest-path src-tauri/Cargo.toml
npm run build
```

## Zasady
1. Jeden commit = jedna funkcjonalność lub poprawka, maks. 5 plików.
2. Brak komentarzy w kodzie — kod ma być samoopisujący, nazwy jasne.
3. Nie używaj `unwrap()` w kodzie produkcyjnym; błędy przez `AppError`.
4. Każda nowa funkcjonalność ma test (jednostkowy lub integracyjny).
5. Po zmianie uruchom `cargo test` i `npm run build`.
6. Nie dodawaj zbędnych zależności.
7. Aktualizuj `ROADMAP.md` i `CHANGELOG.md` po zakończeniu zadania.
8. Nie zostawiaj atrap przycisków ani funkcji, które nic nie robią.

## Struktura commitów
`feat(zakres): opis`, `fix(zakres): opis`, `test: opis`, `docs: opis`, `chore: opis`.
