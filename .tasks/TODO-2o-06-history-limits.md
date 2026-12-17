# Task: 2O etap 4 — historia sesji, statystyki agentów, dokładne „czeka na Ciebie”
Status: IN_PROGRESS
Target Branch: feat/2o-history

## 1. Objective & Scope
- Historia sesji (kto, co, kiedy, jak długo, ile razy czekał, kod wyjścia) zapisywana lokalnie przez 2O; przetrwa restart; trzymana 6 miesięcy.
- Statystyki per profil agenta: sesje, ukończone kroki, ponowne uruchomienia tego samego kroku, średni czas, ile razy czekał na człowieka
  — żeby dostroić reguły „light / medium / heavy” w instrukcji orkiestratora.
- Dokładne wykrywanie „czeka na Ciebie” w sesjach Claude z hooków Claude Code; heurystyka zostaje dla pozostałych agentów i jako zapas.
- Poza zakresem: wysyłanie danych poza komputer użytkownika; czytanie plików Claude/agy (transkrypty, tokeny, logowanie);
  szacunek zużycia z transkryptów (patrz decyzja 2); model lokalny i profil Codex (sekcja 6).

## 1a. Decyzje człowieka (2026-12-17)
1. Hooki: TAK. Sesje Claude dostają hooki w tym samym jednorazowym pliku `--settings`, który 2O już podaje dla linii statusu
   (`usage::cli::prepare`, `<app_local_data_dir>/claude-settings.json`). Nie zmienia to plików projektu ani ustawień użytkownika.
2. Transkrypty Claude: NIE. Limity 5h/tydzień i kontekst już są z linii statusu (etap 1b, `src-tauri/src/usage/`), więc dawny krok 6 odpada.
3. Model lokalny: później (potrzebny agent CLI, który go obsłuży).
4. Historia: 6 miesięcy (pliki miesięczne starsze niż 6 pełnych miesięcy usuwane przy starcie).

## 1b. Dopasowanie do kodu po etapie 3
- Status sesji: `pty/threads.rs::spawn_control` co tick pyta `AttentionDetector` (heurystyka) i woła `OutputSink::status` przy zmianie.
- `TauriSink::status` (`src-tauri/src/tauri_sink.rs`) już zapisuje `ConversationStore`; historia dołącza tak samo (state przez `try_state`).
- `SessionInfo` ma `id, project_id, agent_id, provider, kind, plan_id, step, status, exit_code, started_at_ms, title`.
- Zmienna `O2_SESSION` (`pty::SESSION_ENV`) jest ustawiana każdej sesji; program `overture-orchestra.exe` ma już tryb `--statusline`.
- Komendy Tauri są w `src-tauri/src/commands/*.rs`; identyfikatory agentów po migracji: `claude-sonnet`, `claude-opus`, `gemini-neon`.
- `agy --help` pokazuje `--settings` (JSON lub plik), ale obsługa hooków w `agy` nie jest udokumentowana — sygnały tylko dla Claude.

## 2. Architecture & Data Contracts
Pliki: `src-tauri/src/history/{mod.rs, log.rs, tracker.rs, stats.rs}`, `src-tauri/src/signals/{mod.rs, cli.rs}`,
`src-tauri/src/commands/history.rs`; front `src/lib/types-history.ts`, `src/lib/api/history.ts`, `src/lib/logic/stats.ts` + test,
`src/lib/stores/history.svelte.ts`, `src/lib/components/history/{HistoryView.svelte, StatsTable.svelte, …}`.
```rust
#[serde(rename_all = "camelCase")] pub enum HistoryEvent { Started, Waiting, Resumed, Exited }
pub struct HistoryRecord { pub ts_ms: u64, pub session_id: String, pub project_id: String, pub agent_id: Option<String>,
    pub kind: SessionKind, pub plan_id: Option<String>, pub step: Option<u32>, pub title: String,
    pub event: HistoryEvent, pub exit_code: Option<i32> }
// zapis: <app_local_data_dir>/history/sessions-YYYY-MM.jsonl (dopisywanie; uszkodzona linia jest pomijana przy odczycie)
pub struct HistoryTracker { /* Mutex<HashMap<session_id, SessionStatus>>: ostatni znany status → zdarzenie */ }
// observe(&SessionInfo, now) -> Option<HistoryRecord>: nowa sesja = Started, Running→Waiting = Waiting,
// Waiting→Running = Resumed, Exited = Exited (raz).
pub struct SessionSummary { pub session_id: String, pub project_id: String, pub agent_id: Option<String>, pub kind: SessionKind,
    pub plan_id: Option<String>, pub step: Option<u32>, pub title: String, pub started_ms: u64, pub ended_ms: Option<u64>,
    pub waits: u32, pub exit_code: Option<i32> }
pub struct AgentStats { pub agent_id: String, pub sessions: u32, pub steps_done: u32, pub reruns: u32,
    pub avg_duration_s: u32, pub waits: u32 }
// steps_done: sesje zadań (plan_id+step) zakończone kodem 0; reruns: kolejne sesje tego samego plan_id+step;
// avg_duration_s: tylko sesje zakończone.
```
Sygnały (tylko sesje Claude uruchomione przez 2O):
```
claude-settings.json += "hooks": Notification, Stop → `"<exe>" --signal "<signals dir>" waiting`
                                 UserPromptSubmit, PostToolUse → `"<exe>" --signal "<signals dir>" running`
--signal: czyta O2_SESSION, zapisuje <signals dir>/<session>.json = {"state":"waiting"|"running","atMs":…}; nic nie wypisuje, exit 0.
pub fn read_signal(dir, session_id) -> Option<Signal>   // Signal { state: SignalState, at_ms: u64 }
```
Reguła w `spawn_control`: jeśli sesja ma sygnał, jego stan wygrywa nad heurystyką; bez sygnału działa jak dziś.
Stare pliki sygnałów sprząta `prepare` (jak `store::prune`).

## 3. Atomic Implementation Steps
- [x] **Step 1:** `HistoryRecord`, zapis/odczyt JSONL z miesięcznymi plikami i usuwaniem starszych niż 6 miesięcy + testy (tempfile). — `src-tauri/src/history/{mod.rs, log.rs}`
  - *Agent:* claude-sonnet
  - *Depends on:* none
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml history::`
- [x] **Step 2:** `HistoryTracker` (zmiany statusu → zdarzenia) + test; podpięcie w `TauriSink::status` i `app.manage` w `lib.rs`. — `src-tauri/src/history/tracker.rs`, `src-tauri/src/tauri_sink.rs`, `src-tauri/src/lib.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* 1
  - *Verify:* `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings && cargo test --manifest-path src-tauri/Cargo.toml`
- [x] **Step 3:** `SessionSummary` i `AgentStats` z rekordów + testy; komendy `history_list(project_id?, from_ms)` i `agent_stats(from_ms)`. — `src-tauri/src/history/stats.rs`, `src-tauri/src/commands/history.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* 2
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml history::`
- [x] **Step 4:** Front: typy, API, `logic/stats.ts` (formatowanie czasu, filtr) + test, store. — `src/lib/types-history.ts`, `src/lib/api/history.ts`, `src/lib/logic/stats.ts`, `src/lib/stores/history.svelte.ts`
  - *Agent:* gemini-neon
  - *Depends on:* 3
  - *Verify:* `npm run check && npm test`
- [x] **Step 5:** Zakładka „History” w pasku projektu: lista sesji (filtr agent/plan, zakres 7/30/180 dni) i tabela statystyk per agent (przełącznik „this project / all projects”). — `src/lib/components/history/*`, `src/lib/components/workspace/ProjectBar.svelte`, `src/lib/stores/plans.svelte.ts`, `src/routes/+page.svelte`
  - *Agent:* gemini-neon
  - *Depends on:* 4
  - *Verify:* `npm run check && npm test && npm run build`
- [x] **Step 6:** Tryb `--signal` programu + `read_signal` + testy; hooki dopisane do `settings_json`. — `src-tauri/src/signals/*`, `src-tauri/src/usage/cli.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/main.rs`
  - *Agent:* claude-opus
  - *Depends on:* none
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml signals:: && cargo test --manifest-path src-tauri/Cargo.toml usage::`
- [x] **Step 7:** Sygnał ma pierwszeństwo nad heurystyką w `spawn_control` (czysta funkcja `pick_status(signal, heuristic)` + test). — `src-tauri/src/pty/threads.rs`, `src-tauri/src/signals/mod.rs`
  - *Agent:* claude-opus
  - *Depends on:* 6
  - *Verify:* `npm run verify`
- [x] **Step 8:** Dokumentacja (ROADMAP, AGENTS.md: nowy moduł i tryb `--signal`), pełna weryfikacja, instalator. — `.tasks/ROADMAP.md`, `AGENTS.md`
  - *Agent:* claude-sonnet
  - *Depends on:* 5, 7
  - *Verify:* `npm run verify`

### Poprawka 1 (po pierwszym teście na Party Games, 2026-12-17)
Ustalenia: hooki Claude działają (pliki sygnałów są), ale reguła „wyjście po 3 s = znów pracuje” cofała „waiting”, bo Claude
odświeża ekran po skończeniu. `agy` nie ma hooków w `--settings`, ale ma `statusLine` z polem `agent_state` (`idle`/`working`),
`tool_confirmation_pending` i `context_window.total_input_tokens/total_output_tokens` (sprawdzone na agy 1.5.32; komenda bez
cudzysłowów, bo agy źle je przekazuje do cmd). Plan `optimize-unify` nie był zacommitowany, więc worktree kroków go nie miały
i agenci nie mogli ustawić `done`. Gałęzie bez commitów (kroki w toku) nie mają w Git własnej linii.
- [x] **Step 9:** Sygnał „waiting” trwa do sygnału „running” albo do wpisania czegoś przez człowieka po sygnale (samo `ESC[…` jak focus/odpowiedź kursora się nie liczy); bez reguły wyjścia po 3 s. — `src-tauri/src/signals/mod.rs`, `src-tauri/src/pty/entry.rs`, `src-tauri/src/pty/threads.rs`
  - *Agent:* claude-opus
  - *Depends on:* none
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml signals:: && cargo test --manifest-path src-tauri/Cargo.toml pty::`
- [x] **Step 10:** `agy`: sesje dostają `--settings` z `statusLine` (`agy-settings.json`); `--statusline` z `agent_state` zapisuje sygnał (idle lub zgoda = waiting, working = running); `UsageReport` dostaje `input_tokens`/`output_tokens` (Claude i agy). — `src-tauri/src/usage/{mod.rs, cli.rs}`, `src-tauri/src/launch/mod.rs`, `src-tauri/src/lib.rs`
  - *Agent:* claude-opus
  - *Depends on:* 9
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml usage:: && cargo test --manifest-path src-tauri/Cargo.toml launch::`
- [x] **Step 11:** Git: liczba niezacommitowanych plików worktree (`WorktreeInfo.changed`), gałęzie „in progress” (bez własnych commitów) widoczne w grafie i liście. — `src-tauri/src/git/{worktrees.rs, snapshot_types.rs}`, `src/lib/types-git.ts`, `src/lib/components/git/*`
  - *Agent:* claude-sonnet
  - *Depends on:* none
  - *Verify:* `npm run verify`
- [x] **Step 12:** Mini‑Git na pasku bocznym nad limitami: gałęzie wybranego projektu (same nazwy) z kropką stanu: w toku (N plików), commit (N), konflikt, scalona; klik otwiera zakładkę Git. — `src/lib/logic/gitMini.ts` + test, `src/lib/components/layout/{GitMini.svelte, Sidebar.svelte}`
  - *Agent:* gemini-neon
  - *Depends on:* 11
  - *Verify:* `npm run check && npm test && npm run build`
- [x] **Step 13:** Tablica ostrzega, gdy plik planu nie jest zacommitowany w `targetBranch` (wtedy agenci nie mogą oznaczyć kroku). — `src-tauri/src/plan/{model.rs, list.rs}`, `src/lib/types-plans.ts`, `src/lib/components/board/PlanProblems.svelte`
  - *Agent:* claude-sonnet
  - *Depends on:* none
  - *Verify:* `npm run verify`
- [x] **Step 14:** Karta kroku: czas pracy i tokeny (wejście/wyjście) ostatniej sesji kroku — żywej z `sessionsStore` i raportów linii statusu, zakończonej z historii. — `src/lib/logic/stepRun.ts` + test, `src/lib/components/board/TaskCard.svelte`, `src/lib/stores/*`
  - *Agent:* gemini-neon
  - *Depends on:* 10
  - *Verify:* `npm run check && npm test && npm run build`
- [x] **Step 15:** Instrukcja orkiestratora: planuj tylko zależności, bez fal i limitów (2O pilnuje równoległości); zacommituj plan w `targetBranch` przed startem kroków. Stara wersja jako `orchestrator-v4.md` + migracja niezmienionych kopii. — `src-tauri/resources/*`, `src-tauri/src/config/migrate.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* none
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml config::`
- [x] **Step 16:** Dokumentacja, pełna weryfikacja, instalator. — `.tasks/ROADMAP.md`, `AGENTS.md`
  - *Agent:* claude-sonnet
  - *Depends on:* 9–15
  - *Verify:* `npm run verify`

### Poprawka 2 (scalanie i sprzątanie, 2026-12-17)
Ustalenia: człowiek nie wie, kiedy iść do orkiestratora. Krok jest gotowy do scalenia, gdy agent nie pracuje (waiting albo
zamknięty), gałąź ma własne commity, nie ma niezacommitowanych plików ani konfliktu z bazą. Scala dalej orkiestrator (punkt 8),
2O tylko wpisuje mu gotowe polecenie (człowiek wysyła Enterem). Scalone gałęzie `2o/*` 2O usuwa sam, bez pytania, ale tylko
bezpiecznie: krok oznaczony `done` w głównym planie (albo gałąź bez kroku), czysty worktree, żadna sesja w nim nie działa,
`git worktree remove` bez `--force` i `git branch -d`. Reguła w AGENTS.md zmienia się zgodnie z tym (decyzja człowieka).
- [x] **Step 17:** Karta „Ready to merge”: stan `merge-pending` także z Gita (agent nie pracuje, commity, 0 plików, bez konfliktu); wspólny store gałęzi projektu (mini‑Git i tablica); na karcie uwaga o niezacommitowanych plikach. — `src/lib/logic/stepBranch.ts` + test, `src/lib/logic/board.ts`, `src/lib/stores/branches.svelte.ts`, `src/lib/components/{layout/GitMini.svelte, board/*}`
  - *Agent:* claude-sonnet
  - *Depends on:* none
  - *Verify:* `npm run check && npm test && npm run build`
- [x] **Step 18:** Przycisk „Merge ready steps (N)” na pasku tablicy: wpisuje do terminala orkiestratora (albo nowego) polecenie scalenia z listą kroków i gałęzi; wspólna funkcja z przyciskiem cofnięcia wdrożenia. — `src/lib/logic/stepBranch.ts`, `src/lib/stores/orchestratorInput.ts`, `src/lib/stores/deploy.svelte.ts`, `src/lib/components/board/ReadyBar.svelte`
  - *Agent:* claude-sonnet
  - *Depends on:* 17
  - *Verify:* `npm run check && npm test && npm run build`
- [x] **Step 19:** Automatyczne sprzątanie: po każdym odświeżeniu gałęzi 2O usuwa scalone kroki spełniające warunki (czysta funkcja + test), Rust dalej sprawdza wszystko sam; mini‑Git pokazuje, co usunięto. — `src/lib/logic/autoClean.ts` + test, `src/lib/stores/branches.svelte.ts`, `src/lib/components/layout/GitMini.svelte`
  - *Agent:* claude-sonnet
  - *Depends on:* 17
  - *Verify:* `npm run check && npm test && npm run build`
- [x] **Step 20:** AGENTS.md (nowa reguła sprzątania), ROADMAP, pełna weryfikacja, instalator. — `AGENTS.md`, `.tasks/ROADMAP.md`
  - *Agent:* claude-sonnet
  - *Depends on:* 17–19
  - *Verify:* `npm run verify`

### Poprawka 3 („Done” bez scalenia, 2026-12-17)
Ustalenie: w Party Games agent kroku 4 ustawił `"done": true` w niezacommitowanym planie w głównym folderze projektu (poza swoim
worktree), a jego gałąź nie była scalona. Tablica pokazała „Done”, więc kroki zależne odblokowałyby się bez jego kodu.
- [x] **Step 21:** Krok `done`, którego gałąź ma commity i nie jest scalona, nie liczy się jako zrobiony (tablica, zależności): pokazuje „Ready to merge” i uwagę „Marked done, but its branch is not merged”. Polecenie kroku: `done` w planie we własnym worktree, nic poza nim (nowy szablon + migracja niezmienionych kopii). — `src/lib/logic/{stepBranch.ts, board.ts}` + test, `src-tauri/src/config/{defaults.rs, migrate.rs}`
  - *Agent:* claude-sonnet
  - *Depends on:* 17
  - *Verify:* `npm run verify`

### Poprawka 4 (test ręczny przez Claude, 2026-12-17)
Ustalenie: świeża sesja Claude bez polecenia nie wysyła żadnego sygnału, a heurystyka nie rozpoznaje nowego ekranu Claude ani
okna zaufania do folderu („Enter to confirm”), więc sesja wisi jako „running” i 2O nie wpisuje przygotowanego polecenia.
- [x] **Step 22:** Hook `SessionStart` (startup/resume/clear) = „waiting”; heurystyka rozpoznaje „Enter to confirm”. — `src-tauri/src/signals/cli.rs`, `src-tauri/src/pty/attention.rs` + testy
  - *Agent:* claude-sonnet
  - *Depends on:* 9
  - *Verify:* `npm run verify`
- [x] **Step 23:** Odpowiedź człowieka zmienia „waiting” na „running” tylko, gdy terminal potem coś pokazuje (6 s ciszy = dalej czeka; sam Enter w pustym polu nic nie zmienia); sygnał „running” przy 30 s ciszy = agent zatrzymany bez hooka (Esc). Heurystyka rozpoznaje „enter Confirm” z `agy`. — `src-tauri/src/signals/mod.rs`, `src-tauri/src/pty/{threads.rs, attention.rs}` + testy
  - *Agent:* claude-sonnet
  - *Depends on:* 22
  - *Verify:* `npm run verify`
- [x] **Step 24:** Schowek w terminalu jak w Windows Terminal: Ctrl+V wkleja tekst (bez tekstu w schowku agent dostaje Ctrl+V, czyli obraz), Ctrl+C z zaznaczeniem kopiuje, bez zaznaczenia przerywa. — `src/lib/logic/terminalKeys.ts` + test, `src/lib/components/terminal/TerminalPane.svelte`
  - *Agent:* claude-sonnet
  - *Depends on:* none
  - *Verify:* `npm run check && npm test && npm run build`
- [x] **Step 25:** Komendy planów (`plans_list`, `orchestrator_start`, `task_start`, `provider_usage`) działają poza wątkiem okna (`async`): wołają Gita i blokowały interfejs, a tablica po przełączeniu projektu długo pokazywała „No plans yet”. — `src-tauri/src/commands/plans.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* 13
  - *Verify:* `npm run verify`
- [x] **Step 26:** Tablica nie zawiesza się przy przełączaniu projektu: panele (`TaskBoard`, `SummaryPanel`) dostają plan z listy z kluczem, nie z `{#if}`, więc nie liczą stanów dla planu `null` (błąd „Cannot read properties of null (reading 'steps')” zatrzymywał tablicę). — `src/lib/components/board/BoardView.svelte`
  - *Agent:* claude-sonnet
  - *Depends on:* 17
  - *Verify:* `npm run verify`

## 4. Definition of Done
- `npm run verify` przechodzi; historia przetrwa restart; statystyki zgadzają się z historią w testach.
- Ręcznie: sesja Claude, która skończyła odpowiedź albo pyta o zgodę, od razu pokazuje „waiting”, a po odpowiedzi wraca do „running”;
  sesja `agy` po skończeniu pokazuje „waiting”, a w trakcie pracy „running”;
- Ręcznie (poprawka 1): w Git widać kroki w toku; mini‑Git nad limitami; tablica ostrzega o niezacommitowanym planie;
  karta kroku pokazuje czas i tokeny.
- Ręcznie (poprawka 2): skończony krok z commitami ma „Ready to merge”; przycisk wpisuje polecenie orkiestratorowi;
  po scaleniu i `done` folder i gałąź kroku znikają same.
Sprawdzone ręcznie przez Claude (2026-12-17, wersja z krokiem 26): Claude i `agy` pokazują „waiting” po starcie i po odpowiedzi,
„running” w trakcie pracy, pusty Enter nie zmienia stanu, Esc w Claude wraca do „waiting” po 30 s; „Ready to merge”, przycisk scalenia
i automatyczne sprzątanie na `2o-git-demo` (3 kroki scalone, gałęzie i worktree usunięte same); „Marked done, but its branch is not merged”
na Party Games; mini‑Git; historia; wklejanie Ctrl+V; przełączanie projektów bez zawieszenia tablicy.
Zostało ręcznie: czas i tokeny na karcie kroku po prawdziwym uruchomieniu kroku z tablicy.
Status zostaje IN_PROGRESS do ręcznych testów z Definition of Done.

## 5. Open Questions
Brak (rozstrzygnięte 2026-12-17, sekcja 1a).

## 6. Później (poza tym etapem)
- Profil Codex: `codex` nie jest zainstalowany, więc nie da się sprawdzić jego flag; dodać po instalacji.
- Model lokalny: po wyborze agenta CLI, który go obsłuży.
- Sygnały dla `agy`, jeśli jego `--settings` zacznie obsługiwać hooki.
