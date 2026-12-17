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

## 4. Definition of Done
- `npm run verify` przechodzi; historia przetrwa restart; statystyki zgadzają się z historią w testach.
- Ręcznie: sesja Claude, która skończyła odpowiedź albo pyta o zgodę, od razu pokazuje „waiting”, a po odpowiedzi wraca do „running”;
  sesja `agy` działa jak dotąd (heurystyka).
Status zostaje IN_PROGRESS do ręcznych testów z Definition of Done.

## 5. Open Questions
Brak (rozstrzygnięte 2026-12-17, sekcja 1a).

## 6. Później (poza tym etapem)
- Profil Codex: `codex` nie jest zainstalowany, więc nie da się sprawdzić jego flag; dodać po instalacji.
- Model lokalny: po wyborze agenta CLI, który go obsłuży.
- Sygnały dla `agy`, jeśli jego `--settings` zacznie obsługiwać hooki.
