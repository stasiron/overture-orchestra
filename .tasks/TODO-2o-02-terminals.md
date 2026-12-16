# Task: 2O etap 1b — terminale, uruchamianie agentów, „czeka na Ciebie”, zasobnik, drugi monitor
Status: IN_PROGRESS
Target Branch: feat/2o-terminals

## 1. Objective & Scope
- Prawdziwe terminale (PTY) w aplikacji: sesje agentów (`claude`, `agy`) i zwykły PowerShell, w zakładkach i podziale na 2 panele.
- Ręczne uruchamianie: wybierasz projekt, profil agenta i opcjonalny prompt → terminal startuje w folderze projektu.
- Wykrywanie, że agent czeka na człowieka (pytanie/zgoda) lub skończył → podświetlenie i powiadomienie systemowe.
- Zasobnik (tray, prawy dolny róg): zamknięcie okna tylko chowa 2O, agenci pracują dalej; menu: Show, stan (running/waiting), Quit (z potwierdzeniem, gdy działają sesje).
- Drugi monitor: dok terminali można odpiąć do osobnego okna i przypiąć z powrotem; pozycja, rozmiar i monitor obu okien są zapamiętywane.
- Poza zakresem: plany, tablica, worktree, sesje typu Task (etap 1c). Wykrywanie oczekiwania jest heurystyczne; dokładne (hooki) w etapie 4.

## 2. Architecture & Data Contracts
Pliki: `src-tauri/src/command/{mod.rs, sanitize.rs, build.rs}`, `src-tauri/src/pty/{mod.rs, utf8.rs, ring.rs, attention.rs, sink.rs, session.rs, manager.rs}`,
`src-tauri/src/tauri_sink.rs`, `src-tauri/src/tray.rs`, `src-tauri/src/windows.rs`, zmiany `state.rs`, `commands.rs`, `lib.rs`, `capabilities/default.json`;
`src/routes/terminals/+page.svelte`, `src/lib/api/sessions.ts`, `src/lib/stores/sessions.svelte.ts`,
`src/lib/logic/{notify.ts, sessions.ts}` + testy, `src/lib/components/terminal/{TerminalPane.svelte, TerminalDock.svelte, NewSessionMenu.svelte, SessionTab.svelte}`.

Rust:
```rust
// command
pub fn sanitize_prompt(s: &str) -> String;   // \r\n\t -> spacja; usuwa " ^ & | < > % ! `; zwija spacje; trim; max 2000 znaków
pub struct Vars { pub prompt: Option<String>, pub file: Option<String> }
pub struct CommandSpec { pub program: PathBuf, pub args: Vec<String>, pub cwd: PathBuf }
pub fn build(p: &AgentProfile, v: &Vars, cwd: &Path) -> Result<CommandSpec, CommandError>;
pub fn build_with(p: &AgentProfile, v: &Vars, cwd: &Path, resolve: &dyn Fn(&str) -> Option<PathBuf>) -> Result<CommandSpec, CommandError>;
//  - "{prompt}": podstawia sanitize_prompt; gdy prompt = None, argument z "{prompt}" jest pomijany w całości
//  - gdy v.file = Some i p.instructions_args = Some → doklejane na końcu z podstawionym "{file}"
//  - program rozwiązywany przez `which`, ale tylko pliki z rozszerzeniem z PATHEXT (w npm obok `claude.cmd` leży skrypt sh `claude` bez rozszerzenia — pominąć); test na to; rozszerzenie .cmd/.bat → program "cmd.exe", args ["/d","/s","/c", "<linia z cudzysłowami>"]
//  - brak programu → CommandError::NotFound(nazwa) z komunikatem "Program not found: …"
// pty
pub struct Utf8Chunker { /* trzyma niepełny ogon */ }  impl { pub fn push(&mut self, b: &[u8]) -> String }
pub struct Ring { cap: usize /* 512 KiB */ }  impl { pub fn push(&mut self, s: &str); pub fn snapshot(&self) -> String }
pub struct AttentionDetector { .. } impl {
    pub fn on_output(&mut self, text: &str, now_ms: u64);   // tail = ostatnie 4000 znaków bez ANSI (strip-ansi-escapes)
    pub fn is_waiting(&self, now_ms: u64) -> bool;
}
//  waiting gdy: cisza >= 2500 ms ORAZ ostatnie 600 znaków pasuje do (?i)\(y/n\) | (?i)do you want | (?i)\ballow\b |
//  (?i)approve | (?i)continue\? | ❯\s*\d\. | (?i)press enter | (?i)waiting for (your )?input
//  LUB cisza >= 20000 ms i ostatnia niepusta linia kończy się na ? > ❯
pub enum SessionKind { Orchestrator, Task, Manual, Shell }          // serde lowercase
pub enum SessionStatus { Running, Waiting, Exited }                 // serde lowercase
pub struct SessionInfo { pub id: String, pub project_id: String, pub agent_id: Option<String>, pub provider: Option<Provider>, pub kind: SessionKind,
    pub plan_slug: Option<String>, pub step: Option<u32>, pub cwd: String, pub branch: Option<String>,
    pub status: SessionStatus, pub exit_code: Option<i32>, pub started_at_ms: u64, pub title: String }
pub trait OutputSink: Send + Sync { fn output(&self, id: &str, data: &str); fn status(&self, info: &SessionInfo); }
pub struct SessionManager;  impl {
    pub fn new(sink: Arc<dyn OutputSink>) -> Self;
    pub fn start(&self, spec: CommandSpec, meta: SessionInfo, cols: u16, rows: u16, limit: Option<u32>) -> Result<SessionInfo, PtyError>;
    //  limit dotyczy tylko kind Task i liczy działające Task tego samego `provider`; None = bez limitu (override „Run anyway”)
    pub fn write(&self, id: &str, data: &str) -> Result<(), PtyError>;
    pub fn resize(&self, id: &str, cols: u16, rows: u16) -> Result<(), PtyError>;
    pub fn kill(&self, id: &str) -> Result<(), PtyError>;   pub fn kill_all(&self);
    pub fn list(&self) -> Vec<SessionInfo>;   pub fn snapshot(&self, id: &str) -> Option<String>;
    pub fn running_tasks(&self, provider: &Provider) -> usize;
    pub fn summary(&self) -> (usize, usize);   // (running, waiting) — do menu zasobnika
}
//  start: env TERM=xterm-256color; wątek czytający (bufor 8 KiB) → Utf8Chunker → Ring → AttentionDetector → sink.output;
//  wątek kontrolny co 500 ms: zmiana Running↔Waiting lub wyjście procesu → sink.status. Task ponad limit → PtyError::Limit { provider, limit }.
```
Komendy Tauri: `session_start_manual(project_id, agent_id: Option<String>, prompt: Option<String>, cols, rows) -> SessionInfo`
(agent_id None = PowerShell `powershell.exe -NoLogo`, kind Shell; inaczej kind Manual), `session_write(id, data)`, `session_resize(id, cols, rows)`,
`session_kill(id)`, `sessions_list()`, `session_snapshot(id) -> Option<String>`, `app_quit(force: bool)`, `terminals_window_set(detached: bool)`.
Zdarzenia: `session-output` `{ id, data }`, `session-status` `SessionInfo`, `confirm-quit` `{ running: number }`, `terminals-detached` `{ detached: bool }`.
Zdarzenia sesji są globalne (`emit`), więc odbierają je oba okna; każde okno inicjuje własny store sesji z `sessions_list`.

Zasobnik (`tray.rs`, feature `tray-icon`): ikona 2O; tooltip `2O — N running, M waiting`; menu: `Show 2O`, `Now: N running, M waiting` (nieaktywne, odświeżane przy `session-status`),
`Detach terminals` / `Attach terminals`, `Quit`. Lewy klik = pokaż i aktywuj okno główne. `CloseRequested` okna głównego przy `ui.close_to_tray` → `prevent_close` + `hide`.
`Quit` przy działających sesjach → pokaż okno + `confirm-quit`; front pyta; `app_quit(true)` → `kill_all` + `exit(0)`. Kliknięcie powiadomienia pokazuje okno.
Okna (`windows.rs`): okno `terminals` (URL `/terminals`) tworzone/zamykane przez `terminals_window_set`; stan zapisany w `ui.terminals_detached` i odtwarzany przy starcie;
zamknięcie okna `terminals` = przypięcie z powrotem. `tauri-plugin-window-state` zapamiętuje pozycję, rozmiar i monitor obu okien.

TS: `shouldNotify(prev?: SessionStatus, next: SessionStatus): 'waiting'|'exited'|null`, `sessionsByProject(list)`, `waitingCount(list, projectId)`.

Nowe zależności: `portable-pty`, `which`, `regex`, `strip-ansi-escapes`, `tauri-plugin-window-state`, feature `tray-icon` w `tauri`; npm `@xterm/xterm`, `@xterm/addon-fit`.

## 3. Atomic Implementation Steps
- [x] **Step 1:** `sanitize_prompt` i `build_with`/`build` + testy (podstawienie, pominięcie `{prompt}`, `{file}`, `.cmd` → `cmd.exe`, NotFound). — `src-tauri/src/command/*`
  - *Agent:* claude-sonnet
  - *Depends on:* none
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml command::`
- [x] **Step 2:** `Utf8Chunker` (znak wielobajtowy rozcięty między paczki, np. „ł” i emoji) i `Ring` (przycinanie do pojemności na granicy znaku) + testy. — `src-tauri/src/pty/utf8.rs`, `src-tauri/src/pty/ring.rs`
  - *Agent:* gemini
  - *Depends on:* none
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml -- pty::utf8 pty::ring`
- [x] **Step 3:** `AttentionDetector` + testy na próbkach: pytanie o zgodę Claude Code, `(y/n)`, długa cisza po `?`, aktywny output (nie waiting), sekwencje ANSI w ogonie. — `src-tauri/src/pty/attention.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* none
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml pty::attention`
- [x] **Step 4:** Typy `SessionKind`, `SessionStatus`, `SessionInfo`, trait `OutputSink`. — `src-tauri/src/pty/session.rs`, `src-tauri/src/pty/sink.rs`, `src-tauri/src/pty/mod.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* none
  - *Verify:* `cargo check --manifest-path src-tauri/Cargo.toml`
- [x] **Step 5:** `SessionManager` + test integracyjny `#[cfg(windows)]` z ujściem na kanale: `cmd.exe /d /c echo 2o-test` → output zawiera `2o-test`, status `Exited` w ≤10 s; limit Task liczony per `provider` (Claude pełny nie blokuje Antigravity), `None` omija limit; `kill` kończy `ping -t 127.0.0.1`. — `src-tauri/src/pty/manager.rs`, `src-tauri/tests/pty_manager.rs`
  - *Agent:* claude-opus-high
  - *Depends on:* 1, 2, 3, 4
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml --test pty_manager`
- [x] **Step 6:** `TauriSink` (emit zdarzeń), `SessionManager` w `AppState`, komendy z sekcji 2. — `src-tauri/src/tauri_sink.rs`, `src-tauri/src/state.rs`, `src-tauri/src/commands.rs`, `src-tauri/src/lib.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* 5
  - *Verify:* `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings && cargo test --manifest-path src-tauri/Cargo.toml`
- [x] **Step 7:** Typy TS, API, store sesji (lista aktualizowana zdarzeniem `session-status`), `logic/notify.ts`, `logic/sessions.ts` + testy. — `src/lib/types.ts`, `src/lib/api/sessions.ts`, `src/lib/stores/sessions.svelte.ts`, `src/lib/logic/notify.ts`, `src/lib/logic/sessions.ts`
  - *Agent:* gemini
  - *Depends on:* 6
  - *Verify:* `npm run check && npm test`
- [x] **Step 8:** `TerminalPane`: xterm + fit, przy montowaniu wczytuje `session_snapshot`, potem `session-output` filtrowane po id; `onData` → `session_write`; `ResizeObserver` → fit → `session_resize`; ramka w kolorze projektu; ciemny motyw. — `src/lib/components/terminal/TerminalPane.svelte`
  - *Agent:* claude-sonnet
  - *Depends on:* 7
  - *Verify:* `npm run check && npm run build`
- [x] **Step 9:** `TerminalDock` w dolnym doku `AppShell`: zakładki (`SessionTab`: kropka w kolorze projektu, etykieta agenta, ikona statusu, pulsowanie gdy Waiting), tryb 1 lub 2 panele obok siebie, zamknięcie zakładki działającej sesji = potwierdzenie + `session_kill`; `NewSessionMenu`: profil agenta lub PowerShell, opcjonalny prompt, start w folderze wybranego projektu. — `src/lib/components/terminal/*`, `src/lib/components/layout/AppShell.svelte`
  - *Agent:* claude-sonnet
  - *Depends on:* 8
  - *Verify:* `npm run check && npm run build`
- [x] **Step 10:** Powiadomienia systemowe (`@tauri-apps/plugin-notification`) według `shouldNotify` — treść „<project>: <agent> is waiting for you” / „<project>: <agent> finished”; licznik oczekujących sesji przy projekcie w `ProjectList`. — `src/lib/stores/sessions.svelte.ts`, `src/lib/components/projects/ProjectList.svelte`
  - *Agent:* gemini
  - *Depends on:* 9
  - *Verify:* `npm run check && npm run build`
- [x] **Step 11:** Zasobnik według sekcji 2: ikona, tooltip, menu, chowanie przy zamknięciu, `Quit` z `confirm-quit` i `app_quit`; dialog potwierdzenia w oknie głównym. — `src-tauri/src/tray.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/commands.rs`, `src/routes/+page.svelte`
  - *Agent:* claude-sonnet
  - *Depends on:* 10
  - *Verify:* `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings && npm run check && npm run build`
- [x] **Step 12:** Odpinane okno terminali: trasa `/terminals` z pełnoekranowym `TerminalDock`, `terminals_window_set`, przycisk „Detach / Attach” w doku i w menu zasobnika, ukrycie doku w oknie głównym gdy odpięty, odtwarzanie stanu przy starcie, `tauri-plugin-window-state`, uprawnienia dla okna `terminals` w capabilities. — `src-tauri/src/windows.rs`, `src-tauri/capabilities/default.json`, `src/routes/terminals/+page.svelte`, `src/lib/components/terminal/TerminalDock.svelte`, `src/lib/components/layout/AppShell.svelte`
  - *Agent:* claude-opus-high
  - *Depends on:* 11
  - *Verify:* `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings && npm run check && npm run build`
- [x] **Step 13:** Pełna weryfikacja. — całe repo
  - *Agent:* claude-sonnet
  - *Depends on:* 12
  - *Verify:* `npm run verify`

## 4. Definition of Done
- `npm run verify` przechodzi (w tym test integracyjny PTY na Windows).
- Testy: sanityzacja i budowanie komend, UTF-8 na granicach paczek, ring, heurystyka oczekiwania (pozytywne i negatywne), limit zadań.
- Ręcznie: w jednym projekcie działają naraz `claude`, `agy` i PowerShell; kolory i polskie znaki poprawne; zmiana rozmiaru okna nie psuje terminala;
  pytanie o zgodę w Claude Code wywołuje powiadomienie; przełączenie zakładek nie gubi historii;
  zamknięcie okna chowa 2O do zasobnika, a agenci dalej pracują; `Quit` przy działających sesjach pyta o potwierdzenie;
  odpięcie terminali do osobnego okna i przeniesienie go na inny monitor przetrwa restart aplikacji.

## 5. Open Questions
- (none) — progi heurystyki (2500 ms / 20000 ms) dostroić po pierwszych dniach używania.

## Handoff
Kroki 1–13 zrobione na `feat/2o-terminals` (gałąź od `feat/2o-foundation`, niescalona). `npm run verify` przechodzi.
Status zostaje IN_PROGRESS do ręcznych testów z Definition of Done.

Odstępstwa od planu (świadome):
- `SessionManager` jest osobnym stanem Tauri (`app.manage`), nie polem `AppState` — `AppState::load` zostaje testowalne bez sinka.
- `.cmd`/`.bat`: `cmd.exe /d /s /c call <ścieżka> <arg>...` jako osobne argumenty zamiast jednej linii w cudzysłowach.
  portable-pty cytuje argumenty regułami MSVC (`\"`), których cmd.exe nie rozumie; `call` chroni przed zdejmowaniem cudzysłowów.
- Bez promptu pomijany jest też flag tuż przed `{prompt}` (np. `-i` w profilu agy), żeby nie został bez wartości.
- ConPTY na starcie pyta o pozycję kursora (`ESC[6n`) i czeka. Backend odpowiada sam i usuwa zapytanie z historii,
  więc sesja ruszy bez otwartego terminala, a odtworzenie historii nie wyśle odpowiedzi drugi raz.
- Dodatkowe pliki (limit 150 linii): `launch.rs`, `pty/entry.rs`, `pty/threads.rs`, `*_tests.rs`, `TerminalPanels.svelte`,
  `api/{notify,app,windows,dialog}.ts`; `routes/terminals/+page.ts` z `prerender = true` (powstaje `terminals.html` w paczce).
- Menu „+ New” ma wybór projektu (potrzebny w odpiętym oknie, które nie ma paska projektów).
- Kliknięcie powiadomienia nie pokazuje okna: plugin notification na Windows nie daje zdarzenia kliknięcia. Okno pokazuje ikona w zasobniku.
