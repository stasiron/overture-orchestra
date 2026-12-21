# Task: 2O wydanie 0.7.0 — publiczne repozytorium, README, instalator do pobrania
Status: READY
Target Branch: main (fast-forward z `feat/2o-checks-visuals`)

Robi Claude w sesji z człowiekiem (nie agenci przez 2O): kroki 4–6 zmieniają GitHub, więc każdy potwierdza człowiek.

## 1. Objective & Scope
- Na https://github.com/stasiron/overture-orchestra: czytelne README (co to jest, czego wymaga, jak pobrać i uruchomić)
  i Release `v0.7.0` z jednym plikiem do pobrania: `OvertureOrchestra_0.7.0_x64-setup.exe`.
- Na `main` cała praca etapów 1a–7 (dziś `main` ma 2 commity, wszystko jest na gałęziach `feat/2o-*`, ułożonych jedna na drugiej).
- Repozytorium publiczne, bez licencji (kod widoczny, prawa zastrzeżone).
- Poza zakresem: podpis cyfrowy instalatora (płatny certyfikat), automatyczne aktualizacje, budowanie w GitHub Actions.

## 1a. Decyzje człowieka (2026-12-21)
1. Repozytorium publiczne, bez licencji (README: „All rights reserved”).
2. Jeden plik do pobrania z Releases.

## 1b. Stan sprawdzony (2026-12-21)
- `main` jest przodkiem `feat/2o-checks-visuals` → fast-forward, bez scalania.
- Brak sekretów i prywatnych ścieżek w plikach (`git grep`); `.gitignore` ma `.env*`, `node_modules`, `src-tauri/target`.
- Wszystkie 226 commitów mają autora `Stanislaw Zelasko <stasiron9102@gmail.com>`: po upublicznieniu adres jest widoczny.
  Zmiana wymaga przepisania historii (decyzja człowieka; domyślnie zostaje).
- Instalator NSIS i MSI budują się (`npm run tauri build`, 2026-12-21). Instalator jest bez podpisu cyfrowego, więc Windows SmartScreen
  pokaże „Windows protected your PC” → „More info” → „Run anyway”.
- Ikony aplikacji własne (`src-tauri/icons/app-icon.svg`), bez nazw dostawców.

## 2. Co musi mieć README (po angielsku)
- Jednym akapitem, czym jest 2O. Zrzut ekranu tablicy (`docs/screenshot.png`, robi człowiek).
- **Download:** link do najnowszego Release, nazwa pliku, ostrzeżenie SmartScreen i jak je przejść.
- **Requirements:** Windows 10/11 x64, WebView2 (jest w Windows 11; instalator pobierze go w razie braku), Git,
  co najmniej jeden agent zainstalowany i zalogowany: Claude Code (`claude`) lub Antigravity CLI (`agy`);
  opcjonalnie GitHub CLI (`gh`, zalogowany) dla PR/CI/wdrożeń; opcjonalnie Ollama (etap 6).
- **First run:** dodaj projekt (folder z gitem), Orchestrator → plan → Run; gdzie są dane (`%APPDATA%\app.overture.orchestra`,
  `%LOCALAPPDATA%\app.overture.orchestra`), że konfiguracja nie przenosi się między komputerami (projekty dodaje się od nowa).
- **Build from source:** `npm ci`, `npm run tauri build`; wymagane Node, Rust (MSVC), Windows SDK.
- **Legal:** 2O uruchamia oficjalne programy agentów bez zmian i nie czyta ich tokenów; nie jest powiązane z Anthropic ani Google;
  „All rights reserved” (brak licencji).

## 3. Atomic Implementation Steps
- [ ] **Step 1:** README.md (sekcja 2) + `docs/` na zrzut ekranu; wersja `0.7.0` w `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` (+ `Cargo.lock`).
  - *Verify:* `npm run verify`
- [ ] **Step 2:** Audyt przed publikacją: `git grep` sekretów i ścieżek prywatnych na całej historii (`git log -p`), `.gitignore` (+ `.claude/settings.local.json`).
  - *Verify:* brak trafień poza testami z przykładowymi ścieżkami
- [ ] **Step 3:** `npm run tauri build`; sprawdzenie, że `bundle/nsis/OvertureOrchestra_0.7.0_x64-setup.exe` instaluje się i startuje, a `--check-plan` przyjmuje plany z `checks`.
  - *Verify:* instalacja ręczna na tym komputerze
- [ ] **Step 4 (GitHub, potwierdza człowiek):** `main` ← fast-forward z `feat/2o-checks-visuals`, `git push origin main`, tag `v0.7.0`, `git push origin v0.7.0`.
- [ ] **Step 5 (GitHub, potwierdza człowiek):** `gh release create v0.7.0 <setup.exe> --title "2O 0.7.0" --notes-file <notatki>` (notatki: co jest w etapach 1a–7, SmartScreen, wymagania).
- [ ] **Step 6 (GitHub, potwierdza człowiek):** `gh repo edit --visibility public --accept-visibility-change-consequences`; opis repo i tematy (`tauri`, `svelte`, `coding-agents`).
- [ ] **Step 7:** Sprawdzenie w przeglądarce bez logowania: README się wyświetla, plik z Release się pobiera; wpis w ROADMAP.

## 4. Definition of Done
- Na drugim komputerze: wejście na stronę repo → Releases → pobranie jednego pliku → instalacja → 2O startuje
  i po dodaniu projektu pokazuje tablicę (wymagania z README spełnione).
