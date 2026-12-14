# Task: 2O etap 4 — historia sesji, statystyki modeli, limity, dokładne powiadomienia, kolejni agenci
Status: DRAFT
Target Branch: feat/2o-history

## 1. Objective & Scope
- Historia sesji (kto, co, kiedy, jak długo, ile razy czekał, kod wyjścia) zapisywana lokalnie przez 2O.
- Statystyki per profil agenta: ukończone kroki, ponowne uruchomienia tego samego kroku, średni czas, ile razy czekał na człowieka
  — żeby dostroić reguły „light / medium / heavy” w instrukcji orkiestratora.
- Dokładne wykrywanie „czeka na Ciebie” zamiast heurystyki (jeśli zatwierdzone, patrz pytania).
- Szacunek zużycia limitów (jeśli zatwierdzone, patrz pytania).
- Profile kolejnych agentów: Codex, ewentualnie model lokalny.
- Poza zakresem: wysyłanie danych gdziekolwiek poza komputer użytkownika.

## 2. Architecture & Data Contracts
Pliki: `src-tauri/src/history/{mod.rs, log.rs, stats.rs}`, opcjonalnie `src-tauri/src/pty/signals.rs`, `src-tauri/src/usage/*`;
`src/lib/components/history/{HistoryView.svelte, StatsView.svelte}`, `src/lib/logic/stats.ts` + test.
```rust
pub enum HistoryEvent { Started, Waiting, Resumed, Exited }
pub struct HistoryRecord { pub ts_ms: u64, pub session_id: String, pub project_id: String, pub agent_id: Option<String>,
    pub kind: SessionKind, pub plan_slug: Option<String>, pub step: Option<u32>, pub event: HistoryEvent, pub exit_code: Option<i32> }
// zapis: <app_local_data_dir>/history/sessions-YYYY-MM.jsonl (append, rotacja miesięczna)
pub struct AgentStats { pub agent_id: String, pub sessions: u32, pub steps_done: u32, pub reruns: u32, pub avg_duration_s: u32, pub waits: u32 }
```
Kandydaci (do zatwierdzenia):
- Sygnały oczekiwania: sesja Claude startuje z `--settings '<json>'` (tylko ta sesja, nie zmienia plików użytkownika) z hookami `Notification` i `Stop`,
  które dopisują linię do `<app_local_data_dir>/signals/<session_id>.jsonl`; 2O obserwuje katalog. Dla `agy` sprawdzić, czy obsługuje hooki w `--settings`.
- Limity Claude: szacunek z lokalnych transkryptów `~/.claude/projects/**/*.jsonl` (pola usage). Dokładnych limitów planu Pro CLI nie udostępnia.
- Codex: profil `codex` po instalacji; flagi do sprawdzenia w `codex --help`.

## 3. Atomic Implementation Steps
- [ ] **Step 1:** `HistoryRecord` + zapis/odczyt JSONL z rotacją + testy (tempfile). — `src-tauri/src/history/log.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* none
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml history::log`
- [ ] **Step 2:** Podpięcie zapisu do `SessionManager` (start, Running↔Waiting, wyjście) przez dodatkowy `OutputSink`. — `src-tauri/src/history/mod.rs`, `src-tauri/src/lib.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* 1
  - *Verify:* `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings && cargo test --manifest-path src-tauri/Cargo.toml`
- [ ] **Step 3:** `AgentStats` z historii + test; komendy `history_list(filter)`, `agent_stats(range)`. — `src-tauri/src/history/stats.rs`, `src-tauri/src/commands.rs`
  - *Agent:* gemini
  - *Depends on:* 2
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml history::stats`
- [ ] **Step 4:** `HistoryView` (filtrowanie po projekcie/agencie/planie) i `StatsView` (tabela per agent). — `src/lib/components/history/*`, `src/lib/logic/stats.ts`
  - *Agent:* gemini
  - *Depends on:* 3
  - *Verify:* `npm run check && npm test && npm run build`
- [ ] **Step 5:** (po zatwierdzeniu pytania 1) sygnały z hooków Claude Code przez `--settings`, priorytet nad heurystyką. — `src-tauri/src/pty/signals.rs`, `src-tauri/src/command/build.rs`
  - *Agent:* claude-opus-high
  - *Depends on:* 2
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml pty::signals`
- [ ] **Step 6:** (po zatwierdzeniu pytania 2) szacunek zużycia Claude z lokalnych transkryptów, panel w `SummaryPanel`. — `src-tauri/src/usage/*`, `src/lib/components/summary/SummaryPanel.svelte`
  - *Agent:* claude-sonnet
  - *Depends on:* 4
  - *Verify:* `npm run verify`
- [ ] **Step 7:** Domyślne profile Codex (i ewentualnie modelu lokalnego) dodawane, gdy program jest w PATH. — `src-tauri/src/config/defaults.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* none
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml config::defaults`

## 4. Definition of Done
- `npm run verify` przechodzi; historia przetrwa restart; statystyki zgadzają się z historią w testach.

## 5. Open Questions
1. Czy sesje Claude mogą dostawać jednorazowe `--settings` z hookami powiadomień (nie zmienia to plików projektu ani ustawień użytkownika)?
2. Czy 2O może czytać lokalne transkrypty Claude Code (`~/.claude/projects`), żeby szacować zużycie? Dane nie opuszczają komputera.
3. Model lokalny: przez jakiego agenta CLI (np. narzędzie obsługujące Ollamę)? Sam model bez agenta nie wykona zadania w repozytorium.
4. Czy historia ma mieć limit przechowywania (np. 6 miesięcy)?
