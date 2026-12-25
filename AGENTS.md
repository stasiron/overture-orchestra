# OvertureOrchestra (2O) — zasady dla agentów

Desktopowa aplikacja (Windows first) do prowadzenia pracy wielu agentów kodujących
(Claude Code, Antigravity CLI `agy`, później Codex) nad wieloma projektami naraz.
Plan rozwoju: `.tasks/ROADMAP.md`. Zadania: `.tasks/TODO-*.md`.

## Stos
- Tauri 2 (Rust, edition 2021) + SvelteKit (Svelte 5, runes) + TypeScript, adapter-static, SPA (`ssr = false`).
- Terminale: `@xterm/xterm` + `@xterm/addon-fit` (front), `portable-pty` (Rust).
- Git wyłącznie przez CLI `git` (i opcjonalnie `gh`), bez libgit2.
- Menedżer pakietów: npm.

## Układ katalogów
- `src/lib/types.ts` — typy TS lustrzane do typów Rust (serde `camelCase`).
- `src/lib/api/` — jedyne miejsce wywołań `invoke`/`listen` z `@tauri-apps/api`.
- `src/lib/logic/` — czysta logika TS (bez Svelte, bez Tauri), testowana Vitestem.
- `src/lib/stores/` — stan (`*.svelte.ts`, runes). `src/lib/components/` — komponenty.
- `src-tauri/src/<moduł>/` — moduły Rust: `config`, `restore`, `pty`, `command`, `plan`, `worktree`, `git`, `deploy`, `history`, `usage`, `signals`, `checks`, `hardware`, `summary`, `skills`, `codemap`, `monitor`, `learning`.
- `src-tauri/src/commands/` — wyłącznie cienkie `#[tauri::command]` delegujące do modułów (`mod.rs`, `sessions.rs`, `plans.rs`, `git*.rs`, `deploy.rs`, `history.rs`, `skills.rs`, `codemap.rs`, `learning.rs`).
- Git dla ludzi (etap 10): Rust `git/` (`remote`, `fetch`, `file_diff`, `status`, `clone_target`), komendy
  `commands/git_remote.rs` i `git_work.rs`; typy `types-git-remote.ts`, `types-git-work.ts` (`UiConfig` w `types-config.ts`);
  `api/gitRemote.ts`, `gitWork.ts`; logika `gitQuote`, `gitCommands`, `gitLessons(+Server)`, `gitActions`,
  `gitTerminal`, `autoFetch`, `remoteBranches`, `workFiles`, `cloneName`, `projectAi`; ekran Skills w `components/skills/`.
- Czat z modelem lokalnym: `components/chat/`, `stores/chat.svelte.ts`, `logic/chat.ts`, komendy `commands/local_chat.rs`.
- Zużycie na żywo: `components/monitor/`, `stores/monitor.svelte.ts`, `logic/monitor.ts`, `api/monitor.ts`, `types-monitor.ts`, komenda `commands/monitor.rs`.
- Tryb edukacyjny (etap 12): Rust `learning/` (`mod`, `pack`, `pack_types`, `pack_wizard`, `progress`), `config/learning.rs`, `commands/learning.rs`, `plan/markers.rs`, `src-tauri/nsis/learning-hooks.nsh`; źródła pakietu `learning-pack/` (`pack.json`, `wizard.json`, `buddy/`, `concepts/`, `reactions/`) i skrypt `scripts/build-learning-pack.mjs`; front `types-learning.ts`, `api/learning.ts`, `logic/` (`learnEngine`, `learnEvents`, `learnView`, `learningDownload`, `learnBubbles`, `buddyPosition`, `buddyScene`, `buddySpots`, `promptWizard`, `wizardFlow`, `markers`), `stores/` (`learning.svelte.ts`, `buddy.svelte.ts`, `buddy-watch.svelte.ts`), `components/buddy/` (`BuddyLayer`, `Buddy`, `BuddyStack`, `BuddyBubble`, `BuddyMenu`, `AnchorGlow`, `buddy-scene.ts`, `buddy-stage.svelte.ts`, `buddy-timers.svelte.ts`; kreator promptu: `PromptWizard`, `Wizard*`, `PromptHelp`, `prompt-wizard.svelte.ts`), `components/learn/` (`LearnView`, `LearnTopics`, `ConceptRow`, `LearnLog`), `components/settings/` (`LearningSettings`, `LearningControls`), `components/board/WaveMarker.svelte`.
- Reguły skilli, przegląd fali i koszt: Rust `skills/` (`policy`, `effective`, `inventory`, `plugins`, `step_choices`), `launch/` (`settings`, `session_skills`), `config/skill_rules.rs`, `plan/instructions_glossary.rs`, `history/` (`cost`, `cost_plans`, `cost_skills`, `bugs`); front `types-skills.ts`, `logic/skillRules.ts`, `logic/stepSkills.ts`, `logic/cost.ts`, `stores/stepSkills.svelte.ts`, `components/skills/` (`SkillRules`, `SkillStates`, `SkillStateRow`), `components/board/` (`StepSkillsDialog`, `WaveHeader`), `components/history/CostPanel.svelte`, `components/settings/ReviewSettings.svelte`.

## Reguły architektury
- Max 150 linii na plik (Rust, TS, Svelte). Większe dziel na moduły.
- Logika w Rust nie zależy od `tauri::AppHandle`; zdarzenia idą przez trait (np. `OutputSink`), żeby dało się testować bez GUI.
- Każda nowa logika ma test: Rust `#[cfg(test)]` w tym samym pliku lub `tests/`, TS w `src/lib/logic/*.test.ts`.
- Cały tekst UI po angielsku (etykiety, błędy pokazywane w UI, powiadomienia). Identyfikatory po angielsku.
- Słowniczek: nowe pojęcie w UI albo w planach (np. „Close wave”, „Hide idle”) dopisz do sekcji „Słowniczek”
  w `src-tauri/resources/orchestrator-default.md` (jedno źródło; okno „Glossary” w 2O czyta ją z bieżącej instrukcji).
- Tylko ciemny motyw; kolory jako zmienne CSS w `src/app.css`, bez kolorów wpisanych w komponenty.
- Zamknięcie okna chowa aplikację do zasobnika (tray). Wyjście tylko z menu zasobnika.
- Układ działa na 1 i 2 monitorach: dowolny terminal można przenieść do Windows Terminal (ta sama rozmowa agenta), które stoi na drugim monitorze.
- Błędy Rust: `thiserror`, do frontu jako `String`. Bez `unwrap()` poza testami.

## Komendy (nieinteraktywne, exit 0 = OK)
- Instalacja: `npm ci`
- Typy front: `npm run check`
- Format front: `npm run lint`
- Testy front: `npm test`
- Build front: `npm run build`
- Format Rust: `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check`
- Lint Rust: `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`
- Testy Rust: `cargo test --manifest-path src-tauri/Cargo.toml`
- Pakiet edukacyjny: `npm run pack:learning` (łączy `learning-pack/` w `src-tauri/target/learning-pack.json`)
- Wszystko naraz: `npm run verify`
- NIGDY w weryfikacji: `npm run tauri dev`, `npm run dev`, tryby watch.

## Granice prawne i produktowe (nie łamać)
- Aplikacja uruchamia wyłącznie oficjalne, niezmodyfikowane programy agentów (`claude`, `agy`, `codex`).
- Aplikacja nigdy nie czyta, nie przechowuje ani nie przekazuje tokenów, haseł ani plików logowania agentów.
- Każdą sesję agenta uruchamia człowiek kliknięciem. Żadnych kolejek automatycznie startujących zadania.
- Aplikacja nie wywołuje `claude -p` ani `agy -p` w tle i nie przekazuje odpowiedzi jednego agenta drugiemu.
  Wyjątek (decyzje człowieka, 2026-12-17 i 2026-12-21): rola modelu lokalnego (Ollama) zależy od jego mocy.
  Mały model: 2O uruchamia go przez `ollama run` wyłącznie po to, by streścić człowiekowi gałęzie (treść kroku, opisy
  commitów, lista plików); wynik trafia tylko do UI, nigdy do agenta ani do sieci; domyślnie wyłączone w ustawieniach.
  Mocny model: może być też agentem kodującym, uruchamianym kliknięciem człowieka przez oficjalny, niezmodyfikowany
  program agenta (np. `ollama launch claude`, `codex --oss`), jak każdy inny agent. Modeli w chmurze do tego nie używamy.
  Instalacja Ollamy i pobranie modelu to zwykłe terminale uruchamiane kliknięciem.
  Mały model może też (decyzja człowieka, 2026-12-22, budowa w etapie 11) wyjaśniać człowiekowi wynik komendy Gita i zmiany w kodzie
  kolegów. Te same granice: przez `ollama run`, wynik tylko do UI, nigdy do agenta ani do sieci.
  Mały model może też (decyzja człowieka, 2026-12-22) dostać: fragmenty zmienionego kodu commita lub scalenia, tekst z terminala 2O
  po kliknięciu „Summary” oraz rozmowę człowieka z modelem w oknie czatu 2O (czat to rola modelu lokalnego, nie agenta).
  Granice: tylko przez `ollama run`, tylko po kliknięciu, wynik tylko do UI, nigdy do agenta ani do sieci; tekst terminala
  i czat nie są zapisywane na dysku; modele chmurowe Ollamy (tag `cloud` albo kończący się na `-cloud`) są odrzucane.
  Wyjątek (decyzja człowieka, 2026-12-25): mały model może bez kliknięcia ocenić, czy agent po skończonej turze czeka na
  odpowiedź człowieka (koniec tekstu terminala). Tylko `ollama run`, wynik zmienia wyłącznie stan „Needs you” / „Finished”
  w UI; tekstu nie zapisujemy, nic nie trafia do agenta ani do sieci.
  Wyjątek (decyzja człowieka, 2026-12-24): po kliknięciu człowieka 2O może otworzyć zwykłą rozmowę z modelem lokalnym
  w widocznym terminalu (`ollama run`) oraz utworzyć wariant modelu z większym kontekstem (`ollama create`, też
  w widocznym terminalu).
  Skille i przegląd (decyzja człowieka, 2026-12-24): reguły skilli wybiera człowiek; 2O przekazuje je sesji Claude w jednorazowym pliku `--settings`
  (`enabledPlugins`, `skillOverrides`, `env`) bez zmiany plików użytkownika. Orkiestrator może przy zamykaniu fali użyć
  skilla przeglądu kodu w swojej sesji.
  Wyjątek (decyzja człowieka, 2026-12-21): skille i wtyczki instalują, aktualizują i usuwają oficjalne programy
  (`npx skills`, `claude plugin`, `agy plugin`) w widocznym terminalu po kliknięciu człowieka; 2O samo tylko czyta foldery
  skilli i `~/.agents/.skill-lock.json` (`src-tauri/src/skills/`). Komendy składa `logic/skillCommands.ts` (ścisły wzorzec,
  nigdy `-y`, `--bypass-audit` ani `DISABLE_TELEMETRY`).
  Mapa kodu (`src-tauri/src/codemap/`): graf buduje agent (`/understand`), 2O tylko czyta `.understand-anything/` lub `.ua/`;
  przypięty podgląd Understand‑Anything (`npx`, tylko `127.0.0.1`, token) rusza w terminalu 2O po kliknięciu „Open map”.
- Agent dostaje całe zadanie do wykonania; aplikacja nie używa żadnego agenta jako „modelu do pytań”.
- W nazwie, ikonie i logo aplikacji nie ma „Claude”, „Anthropic”, „Gemini” ani „Google”.
- Aplikacja nie narzuca modelom zasad pracy. Jedyna umowa to instrukcja orkiestratora i format planu.
- Plany projektów użytkownika: `.tasks/<slug>.plan.json` (wersja 1) w repo projektu lub submodułu, czytane bez AI
  (`src-tauri/src/plan/`); wzór w `src-tauri/resources/orchestrator-default.md`, kontrola: `overture-orchestra.exe --check-plan`.
- Sesje Claude uruchomione przez 2O dostają jednorazowy plik `--settings` (`usage/cli.rs`): linia statusu (`--statusline`)
  i hooki `Notification`/`Stop`/`UserPromptSubmit`/`PostToolUse` (`--signal`, `src-tauri/src/signals/`). Nie zmieniamy plików użytkownika.
  Sesje `agy` dostają `--settings` tylko z linią statusu; jej `agent_state` (`idle`/`working`) daje ten sam sygnał.
  Zaufanie folderów (`usage/agy_trust.rs`): tylko dla sesji w worktree kroków 2O i tylko za zgodą zapisaną w projekcie
  (`trust_agy_worktrees`) sesja dostaje własny plik `<app_local_data_dir>/agy-settings/<id>.json` (linia statusu +
  `trustedWorkspaces` z jej folderem), usuwany przy starcie 2O. Plików agy (`~/.gemini`) nie czytamy ani nie zmieniamy.
- Historia sesji: `<app_local_data_dir>/history/sessions-YYYY-MM.jsonl`, 6 miesięcy (`src-tauri/src/history/`).
  Rekordy mają `costUsd` (dla Claude z `cost.total_cost_usd`, bo tokeny w linii statusu to tylko ostatnia odpowiedź),
  tokeny (wysłane/odebrane) i model z linii statusu sesji; `history/tokens.rs` i `history/cost.rs` liczą je na projekt, model i plan.
  Plany rozwoju samej aplikacji 2O zostają w `.tasks/TODO-*.md` (dla skilli), aplikacja ich nie czyta.

## Zakazy
- Żadnych zależności spoza listy w `.tasks/ROADMAP.md` bez zgody człowieka.
- Żadnych sekretów w kodzie, nie commitować `.env`.
- Nie dotykać plików poza repozytorium tej aplikacji (repozytoria projektów użytkownika tylko czytamy, poza `git worktree`).
  Wyjątek (decyzja człowieka, 2026-12-22): przyciski Gita. Komendę zmieniającą repozytorium projektu uruchamia tylko kliknięcie
  człowieka, w widocznym terminalu 2O; składa ją `logic/gitCommands.ts` (ścisła lista dozwolonych znaków, bo nazwy gałęzi i plików
  pochodzą od innych ludzi). Nigdy `--force`, `reset --hard`, `clean`, `rebase` ani `branch -D`. Komendy kasujące pracę zawsze pytają.
  Bez kliknięcia 2O robi tylko `git fetch` otwartego projektu (`auto_fetch`): zmienia wyłącznie `refs/remotes`, nie pyta o hasło.
  Drugi wyjątek (decyzja człowieka, 2026-12-23): `ui.auto_update` raz dziennie po starcie, gdy żadna sesja nie działa, uruchamia
  w widocznym terminalu 2O `winget upgrade` znanych programów i `claude plugin update` znanych wtyczek (`stores/programs.svelte.ts`,
  komendy w `logic/programs.ts`). Nowy program: wpis w `PROGRAMS`; nowa wtyczka: wpis w `agent-plugins.json`. Nigdy `-y` ani `--accept-*`.
  Clone: 2O tworzy pusty folder wskazany przez człowieka i dodaje go jako projekt; niepustych folderów nie rusza.
- Operacje usuwające (worktree, gałęzie) tylko po potwierdzeniu w UI i tylko bezpieczne (`git branch -d`, nie `-D`).
  Wyjątek (decyzja człowieka, 2026-12-17): gałęzie kroków `2o/*` scalone do bazy, z krokiem `done` w głównym planie,
  czystym worktree i bez działającej sesji 2O usuwa sam (`git worktree remove` bez `--force`, `git branch -d`).

## Etap 12 (tryb edukacyjny)
- Kontrakt: `.tasks/educational-mode.contract.md`. Decyzje człowieka (2026-12-24):
  - Wyjątek od „Cały tekst UI po angielsku”: mowa robocika, lekcje i kreator promptu są po polsku. Te teksty są w pakiecie
    (`learning-pack/`), nie w kodzie; reszta aplikacji zostaje po angielsku.
  - Pakiet jest pobierany z wydania 2O na GitHubie po kliknięciu człowieka (checkbox w instalatorze `.exe` albo ustawienia,
    w widocznym terminalu). Przy każdym wydaniu 2O na GitHubie trzeba dołączyć `learning-pack.json` tej samej wersji
    (zbudowany przez `npm run pack:learning`). To dane, nie kod: bez `{@html}`, SVG tylko jako `<img>`.
  - Postęp nauki i teksty robocika są zapisywane w `<app_local_data_dir>/learning/`; tekst terminala i prompty człowieka nie.
  - W kolejnej części robocik może mówić sam, bez kliknięcia, i czytać terminal, prompty i zmiany w kodzie, ale wyłącznie
    modelem lokalnym (`ollama run`); nigdy przez Claude, Antigravity ani Codex. Wynik nadal nie trafia do agenta ani do sieci.
- Robocik uczy i ostrzega; nigdy nie wykonuje komend i niczego nie blokuje.

## Etap 10 (projekty ludzi, Git)
- `hide_ai` w projekcie tylko ukrywa w UI elementy agentów; backend niczego nie blokuje. Mapa kodu zostaje, także „Build map”.
- Opisy komend Gita są stałe (`logic/gitLessons.ts`), nie z modelu; muszą zgadzać się z dokładną komendą i jej flagami.

## Etap 7 (testy ręczne, wizualizacje)
- Plan może mieć pole `checks` (`id`, `text`, `expect`, `group`): testy ręczne dla człowieka, kontrola w `plan/checks.rs`.
  Zakładka „Checks” je pokazuje; odhaczenia i notatki trzyma moduł `checks` w `<app_local_data_dir>/checks.json`,
  nigdy w repozytorium. Zmieniony `text` testu = znowu do zrobienia („changed”).

## Etap 5 (przywracanie, dostawcy, fale)
- Przywracanie sesji (`src-tauri/src/restore/`): dziennik otwartych terminali w `<app_local_data_dir>/open-sessions.json`;
  zamknięcie terminalu przez człowieka usuwa wpis, Quit z zasobnika go zamraża. Po starcie baner „Restore sessions”
  (przełącznik `ui.restore_sessions`) otwiera te same rozmowy kliknięciem — nic nie startuje samo.
- Wyłączeni dostawcy: `disabled_providers` w konfiguracji (Settings → General). Ich agentów nie ma w Launcherze, limitach
  ani instrukcji orkiestratora, `check_plan` zgłasza błąd, a start odmawia.
- Fale: 2O liczy je z `dependsOn`; „Close wave N” otwiera nowego orkiestratora z poleceniem scalenia fali. Dopóki
  orkiestrator projektu pracuje (`running`), kroków nie da się uruchomić.
- Słowniczek: nowe pojęcie UI/planów dopisz do sekcji „Słowniczek” w `src-tauri/resources/orchestrator-default.md`.

## Etap 6 (model lokalny)
- `hardware/`: karta graficzna i RAM z `nvidia-smi`, a gdy go brak z rejestru (`qwMemorySize`); karty bez pamięci pomijamy. Komenda `hardware_info`.
- Katalog modeli: `src-tauri/resources/local-models.json` (wbudowany, dane ze stron ollama.com/library); dobór (Fits/Tight/Too big, Recommended)
  liczy `src/lib/logic/localModels.ts`. Ollamę instaluje i modele pobiera zwykły terminal uruchomiony kliknięciem (`winget`, `ollama pull`).
- `summary/`: streszczenia gałęzi (`ollama run`, wynik tylko do UI) w `<app_local_data_dir>/summaries.json` (klucz `repo|branch|head_sha`, ≤ 500),
  kolejka po jednym zadaniu, nic gdy `local_model.enabled = false`; zdarzenie `summary-updated`; tokeny trafiają do historii jako model lokalny.
  Po kliknięciu: commit i scalenie (`commit.rs`, dane z `git/commit_changes.rs`; ten sam `summaries.json`, `branch = ""`),
  tekst terminala (`terminal.rs`) i czat (`chat.rs`, `chat_context.rs`). Terminal i czat idą przez `answer.rs`
  (zdarzenie `local-answer`, tylko pamięć, w historii sam tytuł, tokeny i model). Kliknięcia są w kolejce przed automatycznymi.
- `local-coder` (`config/local_coder.rs`): profile agentów kodujących na modelach lokalnych (`ollama launch claude`),
  po jednym na każdy model z rolą `coding` i gotowym wariantem `-2o-<N>k` (id `local-…`).
- Konfiguracja: `local_model` w `AppConfig` (`enabled`, `command`, `summary_model`, `roles`, `contexts`, `language`).
