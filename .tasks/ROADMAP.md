# OvertureOrchestra (2O) — plan całego projektu

## 1. Cel
Jedno okno, w którym prowadzisz pracę wielu agentów kodujących nad wieloma projektami:
1. Uruchamiasz orkiestratora (domyślnie Claude Opus, wysoki wysiłek) i ustalacie plan.
2. Orkiestrator zapisuje plan w `.tasks/<slug>.plan.json` (repo projektu albo jego submoduł), przy każdym kroku
   wskazuje agenta, poziom myślenia, zależności i pliki; sprawdza go bez AI komendą `overture-orchestra.exe --check-plan`.
3. 2O pokazuje zadania pogrupowane według agenta: ile jest gotowych do startu, ile w toku, ile czeka.
4. Klikasz „Run” — 2O tworzy osobny worktree i otwiera terminal z właściwym agentem i promptem.
5. Widzisz wszystkie terminale, podsumowanie, drzewo gałęzi i wdrożenia każdego projektu.

## 2. Zasady nadrzędne
- **Człowiek uruchamia.** Żadna sesja agenta nie startuje bez kliknięcia.
- **Oficjalne programy.** 2O uruchamia `claude`, `agy` (później `codex`) w terminalu, bez modyfikacji, bez dotykania tokenów.
- **Agenci nie rozmawiają ze sobą.** Każdy dostaje całe zadanie. Orkiestrator przydziela, nie odpytuje.
- **2O nie narzuca zasad modelom.** Jedyna umowa: instrukcja orkiestratora + format planu (etap 1c).
- **2O obserwuje, nie wdraża.** Wdrożenia robi orkiestrator w swoim terminalu; 2O je pokazuje z gita/GitHuba.
- **Źródło prawdy to repozytorium** (git + `.tasks/`). Stan aplikacji to tylko konfiguracja i historia sesji.
- **Zawsze w tle.** Zamknięcie okna chowa 2O do zasobnika (prawy dolny róg); agenci pracują dalej. Wyjście tylko z menu zasobnika.
- **1 lub 2 monitory.** Terminal można przenieść do Windows Terminal (okno „2O”, ta sama rozmowa agenta) i postawić na drugim monitorze; pozycja i rozmiar okna 2O są zapamiętywane.
- **Limity równoległości per dostawca:** domyślnie 3 dla Claude, 3 dla Antigravity, 3 dla Codex, 3 dla pozostałych.
  Chronią limity subskrypcji, RAM/CPU (każdy agent i jego testy/buildy w osobnym worktree) i Twoją uwagę (więcej zadań = więcej przeglądów i konfliktów).
  Pojedyncze zadanie można uruchomić ponad limit przyciskiem „Run anyway” z potwierdzeniem.
- **Interfejs po angielsku, tylko ciemny motyw.** Instrukcje i prompty dla modeli (edytowalne w ustawieniach) mogą być po polsku.

## 2a. Tryb budowy
Etapy 1a–1c buduje w całości Claude Opus (effort high) w osobnej sesji, niezależnie od linii `*Agent:*` przy krokach.
Te linie to docelowy podział (Sonnet / Opus / Gemini), używany od etapu 2, gdy 2O już działa.

## 3. Etapy i pliki zadań
| Etap | Plik | Zakres | Status |
|---|---|---|---|
| 1a | `TODO-2o-01-foundation.md` | szkielet Tauri, konfiguracja, projekty z kolorami, profile agentów | COMPLETED |
| 1b | `TODO-2o-02-terminals.md` | terminale PTY, uruchamianie agentów, wykrywanie „czeka na Ciebie” | IN_PROGRESS |
| 1c | `TODO-2o-03-plans-board.md` | instrukcja orkiestratora, plany JSON, drzewo zależności, worktree, profile z poziomami, podsumowanie | IN_PROGRESS |
| 2 | `TODO-2o-04-git-tree.md` | drzewo gałęzi, zależności, commity, CI, konflikty, sprzątanie | COMPLETED |
| 3 | `TODO-2o-05-deployments.md` | mapa środowisk i historia wdrożeń (tylko odczyt) | IN_PROGRESS |
| 4 | `TODO-2o-06-history-limits.md` | historia sesji (6 mies.), statystyki agentów, dokładne „czeka na Ciebie” (hooki Claude, linia statusu agy), „Ready to merge” i sprzątanie scalonych kroków | IN_PROGRESS |
| 5 | `TODO-2o-07-settings-restore.md` | przywracanie sesji po wyjściu (jednym kliknięciem), włączanie dostawców, wybór orkiestratora przy starcie | IN_PROGRESS |
| 6 | `TODO-2o-08-local-model.md` | model lokalny (Ollama): wykrywanie karty i dobór modelu, instalacja i pobieranie kliknięciem, streszczenia gałęzi, lokalny agent kodu dla mocnych modeli; plan `local-model.plan.json` (po etapie 8) | COMPLETED |
| 7 | `TODO-2o-09-checks-visuals.md` | testy ręczne do odhaczania (zakładka Checks, pole `checks` w planie), graficzny mini‑Git, słowniczek w panelu z grupami, tokeny per projekt i model w History; plan dla 2O: `checks-visuals.plan.json` | COMPLETED |
| 8 | `TODO-2o-10-polish.md` | Antigravity: zaufanie raz na projekt; mini‑Git Graph/Tree; Checks: kolejność i filtr; History: tokeny według modeli; plan `polish.plan.json` | COMPLETED |
| 9 | `TODO-2o-12-skills-map.md` | włączniki modeli i poziomów, graf commitów w mini‑Git, menedżer skilli (Skills CLI + wtyczki), mapa kodu (Understand‑Anything); plan `skills-map.plan.json` | COMPLETED |
| 10 | `TODO-2o-13-team-git.md` | projekty ludzi: ukryte AI, gałęzie z serwera i automatyczny fetch, przyciski Gita ze stałymi opisami, clone, ekran Skills; plan `team-git.plan.json` | COMPLETED |
| — | `summary-chat.plan.json` | streszczenia przy terminalu, commicie i scaleniu, czat z modelem lokalnym; gałąź `feat/2o-summary-chat` | COMPLETED |
| — | `programs-cost.plan.json` | brakujące programy, Settings → Programs z automatyczną aktualizacją, koszt sesji i ponytail w terminalu Claude; gałąź `feat/missing-programs-and-cost` | COMPLETED |
| — | `local-coder-live-usage.plan.json` | role i suwak kontekstu modeli lokalnych (warianty `-2o-<N>k`), lokalny model w Launcherze i Mapie, zużycie GPU/VRAM/CPU/RAM na żywo w pasku bocznym i w Now; gałąź `feat/local-coder-live-usage` | COMPLETED |
| — | `skill-control.plan.json` | reguły skilli (globalne, model, projekt, krok/fala), krótsza instrukcja orkiestratora, przegląd kodu przy zamykaniu fali i prawdziwy koszt sesji w History (`cost.total_cost_usd`); gałąź `feat/skill-control` | IN_PROGRESS |
| 11 | (do zaplanowania) | zakładka People, „co nowego”, ostrzeżenia o tych samych plikach, wyjaśnienia modelu lokalnego, pytanie o pliki mapy, ręczne Checks | — |
| 12 | (do zaplanowania) | pełna obsługa Pull Requestów (tworzenie, komentarze, zatwierdzanie, scalanie) | — |
| 12 (edukacyjny) | `educational-mode.plan.json` | tryb edukacyjny, część 1: kolorowe paski (`markers`) na tablicy, pakiet `learning-pack/` i moduł `learning`, robocik Bit, ekran Learn, ustawienia i checkbox w instalatorze `.exe`, dane i logika kreatora promptu; gałąź `feat/educational-mode` | IN_PROGRESS |
| — | `TODO-2o-11-release.md` | wydanie 0.7.0: README, publiczne repo bez licencji, Release z jednym `setup.exe` | READY |

Kolejność: 01 → 02 → 03 → 04 → 05 → 06 → 07 → 08; etap 7 (09) można zbudować przed etapem 6 (08). Dalej: wydanie (11) → etap 8 (10) → etap 6 (08). Każdy plik to osobna gałąź `feat/...`, scalana do `main` przed kolejnym.
Po etapie 1c aplikacja nadaje się do codziennej pracy; dalsze etapy można budować już w niej samej.

## 4. Architektura (docelowa)
```
src-tauri/src/
  lib.rs, main.rs, commands.rs, state.rs, tray.rs, windows.rs   (tray/windows: 1b)
  config/   model.rs, defaults.rs, store.rs        (1a)
  command/  build.rs, sanitize.rs                  (1b)
  pty/      manager.rs, session.rs, utf8.rs, ring.rs, attention.rs, sink.rs   (1b)
  plan/     model.rs, load.rs, checks.rs, graph.rs, repos.rs, watcher.rs, orchestrator.rs, check_cli.rs (1c)
  checks/   store.rs (odhaczenia testów ręcznych w checks.json)   (7)
  worktree/ create.rs, registry.rs                 (1c)
  git/      run.rs, branches.rs, worktrees.rs, candidates.rs, base.rs, commits.rs, conflicts.rs, link.rs,
            github.rs, snapshot.rs, project.rs, cleanup.rs  (2)
  deploy/   model.rs, tags.rs, github.rs, github_json.rs, notes.rs, aggregate.rs, load.rs  (3)
  history/  log.rs, tracker.rs, stats.rs, tokens.rs   signals/ mod.rs, cli.rs   (4)
  hardware/ nvidia.rs, registry.rs, ram.rs   summary/ ollama.rs, input.rs, runner.rs, cache.rs, queue.rs, catalog.rs   (6)
  skills/   mod.rs, scan.rs, overview.rs, lock.rs   codemap/ status.rs, viewer.rs   (9)
src/
  routes/+layout.ts, +page.svelte
  lib/types.ts, lib/api/*.ts, lib/logic/*.ts, lib/stores/*.svelte.ts, lib/components/**
```

## 5. Zatwierdzone zależności
- Rust: `tauri` 2 (z feature `tray-icon`), `tauri-plugin-dialog`, `tauri-plugin-notification`, `tauri-plugin-window-state`, `tauri-plugin-single-instance`, `serde`, `serde_json`, `thiserror`,
  `portable-pty`, `which`, `notify`, `regex`, `strip-ansi-escapes`, `uuid` (v4), `tempfile` (tylko dev).
- npm: `@tauri-apps/api`, `@tauri-apps/cli`, `@tauri-apps/plugin-dialog`, `@tauri-apps/plugin-notification`,
  `@xterm/xterm`, `@xterm/addon-fit`, `vitest`, `prettier`, `prettier-plugin-svelte`
  + to, co instaluje szablon `create-tauri-app` (svelte-ts).
- Inne tylko po zgodzie człowieka.

## 6. Środowisko (sprawdzone 2026-12-14)
git 2.56, node 24.15, npm 11.12, rustc/cargo 1.99.1, Claude Code 2.1.332, agy 1.5.30, gh 2.92, WebView2 obecny, MSVC (VS 18 Community) + Windows SDK 10.0.26100, ~134 GB wolnego. Brak: pnpm, codex.
- Dwie instalacje `claude`: npm (`%APPDATA%\npm\claude.cmd`, 2.1.332, pierwsza w PATH, obok niej skrypt `sh` bez rozszerzenia `claude`)
  i natywna (`%USERPROFILE%\.local\bin\claude.exe`, 2.1.331). Rozwiązywanie programu musi brać tylko pliki z rozszerzeniem z PATHEXT.
- Ryzyko na etap 2+: każdy worktree ma własne `node_modules` i `src-tauri/target` (kilka GB, pierwszy build trwa minuty).
- `claude`: interaktywnie z promptem `claude --model <m> --effort <e> "<prompt>"`; `--append-system-prompt-file <plik>` działa (sprawdzone).
  Zainstalowany przez npm (`%APPDATA%\npm\claude.cmd`), więc w praktyce startuje przez `cmd.exe /d /s /c` — ścieżka `.cmd` w `command::build` jest krytyczna.
- `agy`: plik `agy.exe` (start bezpośredni); interaktywnie z promptem `agy --model <m> --effort <e> -i "<prompt>"`; `--add-dir <dir>`.

## 7. Poza zakresem (świadomie)
- Wdrażanie przez 2O, automatyczne kolejki, przekazywanie odpowiedzi między agentami.
- Wersja webowa, synchronizacja w chmurze, wielu użytkowników.
- macOS/Linux — możliwe później, ale testujemy tylko Windows.
- Tryb edukacyjny (na później): model lokalny z czatem i wskazywaniem miejsc w oknie, quizy i powtórki, integracja ze StudyFlow, angielska wersja pakietu.
