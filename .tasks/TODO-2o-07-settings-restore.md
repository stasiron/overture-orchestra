# Task: 2O etap 5 — przywracanie sesji, włączanie dostawców, wybór orkiestratora przy starcie
Status: IN_PROGRESS
Target Branch: feat/2o-settings

## 1. Objective & Scope
- Po pełnym wyjściu z 2O (Quit, restart komputera, awaria) da się jednym kliknięciem otworzyć z powrotem terminale,
  które były otwarte — z tą samą rozmową agenta, w tym samym folderze, z tym samym krokiem planu.
- W ustawieniach można wyłączyć całego dostawcę (Claude, Antigravity/Gemini, Codex): jego agenci nie są nigdzie proponowani
  ani uruchamiani.
- Okno „Start orchestrator” pozwala wybrać agenta orkiestratora (i poziom) na ten start, z opcją „ustaw jako domyślny”.
- Poza zakresem: agenci żyjący niezależnie od 2O (osobny proces w tle — wariant B, odrzucony); model decyzyjny (sekcja 6).

## 1a. Decyzje człowieka (2026-12-17)
1. Sesje po wyjściu: wariant A — przywracanie rozmów jednym kliknięciem; bez automatycznego startu
   (zasada: każdą sesję uruchamia człowiek). Przełącznik w ustawieniach.
2. Dostawcy: przełączniki Claude / Antigravity / Codex w ustawieniach.
3. Orkiestrator: wybór agenta i poziomu w oknie startu (wybór w Settings → Orchestrator już istnieje i zostaje).
4. Model decyzyjny: tylko zapis w planie (sekcja 6), bez kodu. Nie łamie zasad, jeśli nie idzie przez `claude -p`/`agy -p`.
5. Dodatkowa rzecz od człowieka (model lokalny do streszczeń) to osobny etap 6: `TODO-2o-08-local-model.md`.
6. Etap budujemy w samym 2O: plan dla 2O w `.tasks/settings-restore.plan.json`, najwyżej 2–3 agentów naraz (kompilacja Rust
   w każdym worktree), nową wersję instalujemy dopiero po scaleniu całej fali (instalacja zamyka sesje).
7. Fale (2026-12-17, po pierwszej fali): przycisk „Close wave N” otwiera nowego orkiestratora z gotowym poleceniem;
   2O sam pokazuje, że fala jest zamknięta; słowniczek w instrukcji orkiestratora i „?” na tablicy dla człowieka.
8. Błąd z pierwszej fali: orkiestrator scalił krok 1 (fast-forward) i od razu odblokowała się fala 2, choć dopiero potem
   uruchomił testy i zrobił commit. Póki orkiestrator projektu pracuje („running”), nowych kroków nie da się uruchomić.
9. Błąd z drugiej fali: 4 agentów (3× Claude, 1× Gemini) kodowało, a 2O pokazywało „Needs you”. Pliki sygnałów miały `running`;
   stan zmieniała reguła z etapu 4 (krok 23): „running” + 30 s ciszy w terminalu = przerwany Esc. Długie `cargo build/test`
   i terminale bez fokusu są ciche przez minuty. Poprawka: krok 14.
10. Po drugiej fali (2026-12-17), kroki 15–19 (dopisane, gdy fala 2 jeszcze pracowała — tylko fala 2 i wyższe):
   - „Ready to merge” przy pracującym agencie: krok z `done: true` w swojej gałęzi od razu był „Ready to merge”, choć agent
     (Gemini) po commicie dalej pracował (testy). „Ready to merge” dopiero, gdy sesja kroku nie ma statusu `running`.
   - Limit równoległych kroków liczy każdą otwartą sesję kroku, także skończoną. Ma liczyć tylko pracujące (`running`).
   - Aktywna fala (pierwsza niezamknięta) ma być widoczna: tablica przewija się tak, że widać połowę poprzedniej fali,
     całą aktywną, całą następną i połowę kolejnej; tylko przy zmianie aktywnej fali.
   - Kolejne fale NIE używają starych terminali: rozmowa jest przypięta do worktree kroku, stary kontekst kosztuje,
     a rozmów nie da się scalić (i nie wolno przekazywać odpowiedzi jednego agenta drugiemu). Wiedza przechodzi przez git,
     treść kroku i `notes`. Wyjątek: poprawki w tym samym kroku → „Continue step N conversation” na karcie.
   - Sprzątanie terminali: „Hide idle” (chowa, nie zamyka) i „Close merged (N)” (zamyka sesje scalonych kroków po
     potwierdzeniu; rozmowy zostają w Historii). Otwarta sesja w worktree blokuje automatyczne sprzątanie po scaleniu.
11. Słowniczek (2026-12-17): ma być do przejrzenia w aplikacji i zawsze aktualny. Jedno źródło: sekcja „Słowniczek”
   w instrukcji orkiestratora (krok 10); okno „Glossary” (krok 13) czyta ją z bieżącej instrukcji. Nowe pojęcie w UI
   albo w planach = wpis w słowniczku (zasada w `AGENTS.md`).

## 1b. Dopasowanie do kodu po etapie 4
- Wznowienie rozmowy już istnieje: `launch::reopen_mode(info)` (Claude po id, nowa rozmowa bez wiadomości pod tym samym id,
  Antigravity „ostatnia” w folderze) i `launch::pop_out` (id Claude z linii statusu: `usage::store::read`).
- Start w innym folderze: `launch::folder::start_in_folder` (bez wyboru trybu rozmowy — do rozszerzenia).
- Wyjście: `tray::request_quit` → `sessions.kill_all()`; zamknięcie okna chowa do zasobnika (`ui.close_to_tray`).
- Konfiguracja: `config/model.rs` (`AppConfig`, `UiConfig`, `Provider`, `OrchestratorConfig {agent_id, effort, ...}`),
  migracje `config/migrate.rs`, walidacja `config/validate.rs`; front `src/lib/components/settings/*`.
- Kontrola planu: `plan/checks.rs::check_plan(plan, agents)` (nieznany agent = błąd); instrukcja orkiestratora:
  `plan/orchestrator.rs` (lista agentów z `cfg.agents`), `plan/instructions.rs::agent_line`.
- Start orkiestratora: `plan/orchestrator_args.rs::OrchestratorRequest {project_id, prompt, cols, rows}`,
  okno `src/lib/components/board/OrchestratorDialog.svelte`.
- Limity: `plan/limits.rs::provider_usage`, front `components/layout/LimitRings.svelte`, `stores/usage.svelte.ts` (`agy usage`).

## 2. Architecture & Data Contracts
**Konfiguracja** (`config/model.rs`, migracja przez `#[serde(default)]`, bez zmiany wersji):
```rust
pub struct UiConfig {
    pub close_to_tray: bool,
    /// Offer to reopen the terminals that were open when 2O last closed.
    #[serde(default = "yes")] pub restore_sessions: bool,
}
pub struct AppConfig { ...,
    /// Providers turned off in Settings: their agents are hidden and cannot start.
    #[serde(default)] pub disabled_providers: Vec<Provider>,
}
```
`AppConfig::provider_enabled(&Provider) -> bool`; `enabled_agents(&self) -> impl Iterator<Item=&AgentProfile>`.

**Dziennik otwartych sesji** — `src-tauri/src/restore/{mod.rs, journal.rs}` + testy, plik `<app_local_data_dir>/open-sessions.json`:
```rust
pub struct OpenSession {           // serde camelCase
    pub project_id: String, pub agent_id: Option<String>, pub provider: Option<Provider>,
    pub kind: SessionKind, pub plan_id: Option<String>, pub step: Option<u32>,
    pub cwd: String, pub branch: Option<String>, pub title: String,
    /// Claude: id rozmowy (z SessionInfo albo z linii statusu); None = „ostatnia w folderze”.
    pub conversation_id: Option<String>, pub has_history: bool, pub effort: Option<String>,
    pub closed_at_ms: u64,
}
pub struct Journal { path, items: Mutex<Vec<OpenSession>>, frozen: AtomicBool }
impl Journal {
    fn on_status(&self, info: &SessionInfo);   // start/zmiana → upsert; exited (zamknięte przez człowieka) → usuń
    fn freeze(&self);                          // przed kill_all przy Quit: późniejsze „exited” nie czyszczą wpisów
    fn take(&self) -> Vec<OpenSession>;        // przy starcie: odczyt i wyczyszczenie pliku
}
```
- Zapis na każdą zmianę (atomowo: plik tymczasowy + rename), więc restart komputera/awaria też zostawia listę.
- Sesje PowerShell (`agent_id = None`) i `kind = shell` są zapisywane, ale przywracane jako zwykły nowy terminal w tym folderze.

**Przywracanie** — `restore/start.rs`:
`restore_one(cfg, sessions, usage, s: &OpenSession, cols, rows) -> Result<SessionInfo, String>` — `reopen_mode` dla trybu rozmowy,
`cwd` i `branch` z wpisu, `kind/plan_id/step` zachowane (karta kroku i historia wiedzą, że to ten sam krok).
Pomija (z powodem): folder nie istnieje (worktree usunięty po scaleniu), dostawca wyłączony, agent usunięty z ustawień.
Komendy: `restore_pending() -> Vec<OpenSession>`, `restore_sessions(items) -> Vec<RestoreResult {title, ok, message}>`,
`restore_dismiss()` (w `commands/restore.rs`).

**Front**: `src/lib/types-restore.ts`, `src/lib/api/restore.ts`, `src/lib/logic/restore.ts` (+ test: grupowanie per projekt,
tekst „5 sessions in 2 projects”), `components/layout/RestoreBanner.svelte`: „N sessions were open when 2O closed.
[Restore all] [Choose…] [Dismiss]”; „Choose…” = lista z checkboxami. Wynik: krótka lista pominiętych z powodem.

**Dostawcy wyłączeni**:
- `config/validate.rs`: orkiestrator z wyłączonym dostawcą = ostrzeżenie; wszystkie wyłączone = błąd.
- `plan/checks.rs`: krok z agentem wyłączonego dostawcy = błąd „Agent X is turned off in Settings”.
- `plan/orchestrator.rs`: instrukcja dostaje tylko włączonych agentów (i ich skille).
- `launch/plan.rs::find`: start agenta wyłączonego dostawcy = błąd (obrona po stronie Rust).
- Front: Launcher, Settings → Orchestrator, okno startu orkiestratora pokazują tylko włączonych; `LimitRings` i odpytywanie
  `agy usage` pomijają wyłączonych.

**Blokada na czas pracy orkiestratora**: `plan/start.rs::can_start` dostaje listę sesji orkiestratora projektu ze statusem;
gdy któraś ma `running` → błąd „The orchestrator is still working; wait until it finishes”. Front: `src/lib/logic/runHold.ts`
`runHold(sessions, projectId) -> string | null` (+ test); `TaskActions` i „Run ready steps” w `ReadyBar` wyłączone z tym tekstem.

**Fale**: fala = kolumna z `logic/tree.ts::layers(plan)` (kroki, których zależności są w poprzednich falach).
`src/lib/logic/waves.ts` (+ test): `waveStatus(plan, states, branches) -> WaveStatus[]`
`{ index, stepIds, finished /* każdy krok done albo Ready to merge, żaden nie pracuje */, closed /* każdy done i scalony */ }`;
`closeWavePrompt(plan, wave, branches) -> string` (po polsku, jedna linia): scal gałęzie kroków fali do `targetBranch`,
rozwiąż konflikty, uruchom `verify` kroków i testy projektu, porównaj wynik z celem planu i treścią kroków, ustaw `done`,
commit; na początku `notes` jedno zdanie „Fala N: …” i które kroki są teraz gotowe; nie uruchamiaj agentów, nie usuwaj
gałęzi ani worktree. `components/board/WaveBar.svelte`: „Wave N finished · Close wave N” → zawsze nowa sesja
`orchestratorStart({ prompt })`; zamknięta fala → ✓ w nagłówku kolumny, komunikat + powiadomienie Windows
„Wave N closed: steps … merged into <targetBranch>. Ready now: …” i pierwsze zdanie `notes`; orkiestrator z „Close wave”
czeka na człowieka, a fala nie jest zamknięta → „Orchestrator stopped, but wave N is not closed — check its terminal”.

**Słowniczek**: sekcja „Słowniczek” w `resources/orchestrator-default.md` (projekt, plan, krok, fala, gałąź kroku
`2o/<slug>/step-N`, worktree, gałąź planu `targetBranch`, „Ready to merge”, scalenie, `done`, agent, profil, poziom);
fala = kroki, których zależności są już zrobione — liczy ją 2O z `dependsOn`, orkiestrator jej nie planuje.
Dotychczasowy tekst → `resources/orchestrator-v5.md` + `V5_TEMPLATE` w `config/migrate.rs` (jak V1–V4).
Dla człowieka: okno „Glossary” czyta tę samą sekcję z bieżącej instrukcji orkiestratora (`src/lib/logic/glossary.ts::parseGlossary`,
`components/layout/GlossaryDialog.svelte`; przycisk w pasku bocznym i „?” na tablicy) — bez osobnej kopii.

**Orkiestrator w oknie startu**: `OrchestratorRequest` + `agent_id: Option<String>`, `effort: Option<String>` (None = z ustawień);
okno: lista agentów (włączonych), poziomy tego agenta, checkbox „Use as default” (zapis do `orchestrator.agent_id/effort`).

## 3. Atomic Implementation Steps
- [x] **Step 1:** Konfiguracja: `ui.restore_sessions`, `disabled_providers`, `provider_enabled`, `enabled_agents` + walidacja + testy; typy TS. — `src-tauri/src/config/{model.rs, validate.rs, validate_tests.rs}`, `src/lib/types.ts`
  - *Agent:* claude-sonnet
  - *Depends on:* none
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml config::`
- [x] **Step 2:** Wyłączeni dostawcy w Rust: błąd w `check_plan`, instrukcja orkiestratora tylko z włączonymi, `find` odmawia startu + testy. — `src-tauri/src/plan/{checks.rs, checks_tests.rs, orchestrator.rs}`, `src-tauri/src/launch/plan.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* 1
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml plan:: && cargo test --manifest-path src-tauri/Cargo.toml launch::`
- [x] **Step 3:** Ustawienia → nowa zakładka „General”: przełączniki dostawców i „Restore sessions on start”; Launcher, limity, `agy usage` i lista orkiestratora pomijają wyłączonych (czysta funkcja `enabledAgents` + test). — `src/lib/logic/agents.ts`, `src/lib/components/settings/{SettingsView.svelte, GeneralSettings.svelte}`, `src/lib/components/workspace/LauncherAgents.svelte`, `src/lib/components/layout/LimitRings.svelte`, `src/lib/stores/usage.svelte.ts`
  - *Agent:* gemini-neon
  - *Depends on:* 1
  - *Verify:* `npm run check && npm test && npm run build`
- [x] **Step 4:** Okno „Start orchestrator”: wybór agenta i poziomu, „Use as default”; `OrchestratorRequest` z `agent_id`/`effort` + test argumentów. — `src-tauri/src/plan/{orchestrator_args.rs, orchestrator.rs, orchestrator_tests.rs}`, `src/lib/types-plans.ts`, `src/lib/components/board/OrchestratorDialog.svelte`, `src/lib/stores/plans.svelte.ts`
  - *Agent:* claude-sonnet
  - *Depends on:* 2
  - *Verify:* `npm run verify`
- [x] **Step 5:** Dziennik otwartych sesji (`restore/journal.rs`): upsert/usuń/zamroź/odczytaj, zapis atomowy + testy (tempfile); podpięcie w `TauriSink::status` i `freeze()` w `tray::request_quit` przed `kill_all`. — `src-tauri/src/restore/{mod.rs, journal.rs, journal_tests.rs}`, `src-tauri/src/tauri_sink.rs`, `src-tauri/src/tray.rs`, `src-tauri/src/lib.rs`
  - *Agent:* claude-opus
  - *Depends on:* 1
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml restore::`
- [x] **Step 6:** `restore_one` (tryb rozmowy z `reopen_mode`, folder, krok planu; pomijanie z powodem) + testy; komendy `restore_pending/restore_sessions/restore_dismiss`. — `src-tauri/src/restore/{start.rs, start_tests.rs}`, `src-tauri/src/launch/folder.rs`, `src-tauri/src/commands/restore.rs`, `src-tauri/src/lib.rs`
  - *Agent:* claude-opus
  - *Depends on:* 2, 5
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml restore:: && cargo test --manifest-path src-tauri/Cargo.toml launch::`
- [x] **Step 7:** Front przywracania: typy, API, `logic/restore.ts` + test, `RestoreBanner` (Restore all / Choose… / Dismiss, lista pominiętych); baner tylko gdy `ui.restore_sessions`. — `src/lib/types-restore.ts`, `src/lib/api/restore.ts`, `src/lib/logic/restore.ts`, `src/lib/components/layout/{RestoreBanner.svelte, AppShell.svelte}`
  - *Agent:* gemini-neon
  - *Depends on:* 6
  - *Verify:* `npm run check && npm test && npm run build`
- [x] **Step 9:** Blokada uruchamiania kroków, gdy orkiestrator projektu pracuje: `can_start` w Rust + `runHold` w TS, wyłączone „Run” i „Run ready steps” z wyjaśnieniem; testy. — `src-tauri/src/plan/start.rs`, `src-tauri/src/commands/plans.rs`, `src/lib/logic/{runHold.ts, runHold.test.ts}`, `src/lib/components/board/{TaskActions.svelte, ReadyBar.svelte}`
  - *Agent:* claude-sonnet
  - *Depends on:* 1
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml plan:: && npm run check && npm test`
- [x] **Step 10:** Słowniczek w instrukcji orkiestratora (v5) + migracja z dotychczasowej wersji + test migracji. — `src-tauri/resources/{orchestrator-default.md, orchestrator-v5.md}`, `src-tauri/src/config/migrate.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* 1
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml config::`
- [x] **Step 11:** Logika fal: `waveStatus` i `closeWavePrompt` + testy (fala skończona, zamknięta, krok „Marked done” bez scalenia, plan szkic). — `src/lib/logic/{waves.ts, waves.test.ts}`
  - *Agent:* claude-sonnet
  - *Depends on:* 1
  - *Verify:* `npm run check && npm test`
- [x] **Step 12:** `WaveBar`: „Close wave N” (nowy orkiestrator z poleceniem), ✓ zamkniętej fali, komunikat i powiadomienie, ostrzeżenie o niezamkniętej fali. — `src/lib/components/board/{WaveBar.svelte, TaskBoard.svelte}`, `src/lib/stores/plans.svelte.ts`, `src/lib/api/plans.ts`
  - *Agent:* claude-opus
  - *Depends on:* 4, 9, 11
  - *Verify:* `npm run verify`
- [x] **Step 13:** Słowniczek do przejrzenia w aplikacji, z jednego źródła: sekcja „Słowniczek” z instrukcji orkiestratora, której 2O naprawdę używa (`config.orchestrator.instructionsTemplate`) — bez osobnej kopii, więc nowe pojęcie dopisane do instrukcji (w kodzie albo w Settings → Orchestrator) od razu widać w aplikacji. Parser `parseGlossary(text)` w `src/lib/logic/glossary.ts` + test (linia zaczynająca się od „Słowniczek”, potem wiersze „- pojęcie — opis;”; brak sekcji = pusta lista); okno „Glossary” z wyszukiwarką; otwierane przyciskiem „Glossary” w pasku bocznym obok Settings i „?” na tablicy. — `src/lib/logic/{glossary.ts, glossary.test.ts}`, `src/lib/components/layout/{GlossaryDialog.svelte, Sidebar.svelte}`, `src/lib/components/board/BoardView.svelte`
  - *Agent:* gemini-neon
  - *Depends on:* 10
  - *Verify:* `npm run check && npm test && npm run build`
- [x] **Step 14:** Stan „running” bez reguły ciszy: trwa do sygnału „waiting” (hook `Stop`/`Notification`, `idle` z linii statusu `agy`); przerwanie wykrywa wejście człowieka — sam Esc (`"\x1b"`) albo Ctrl+C (`"\x03"`) wysłany po ostatnim „running”, a przez 3 s brak nowego „running” → „waiting”. Usunąć `RUNNING_QUIET_MS`; `Activity` dostaje `last_interrupt_ms` (zapis w `pty/entry.rs` obok `last_answer_ms`). Testy: długa cicha komenda zostaje „running”, Esc → „waiting”, Esc i dalsza praca agenta → „running”, Ctrl+C → „waiting”. — `src-tauri/src/signals/{mod.rs, tests.rs}`, `src-tauri/src/pty/{entry.rs, threads.rs}`
  - *Agent:* claude-opus
  - *Depends on:* 1
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml signals:: && cargo test --manifest-path src-tauri/Cargo.toml pty::`

- [x] **Step 15:** „Ready to merge” tylko, gdy sesja kroku nie pracuje: w `deriveStates` krok z `doneInBranch` i sesją `running` ma stan „running” (nie „merge-pending”); test. — `src/lib/logic/{board.ts, board.test.ts}`
  - *Agent:* claude-sonnet
  - *Depends on:* 1
  - *Verify:* `npm run check && npm test`
- [x] **Step 16:** Limit równoległych kroków liczy tylko sesje `running` (`pty/manager.rs::is_live_task` → status `Running`); blokada „Step N is already running” (`plan::limits::running_steps`) dalej liczy każdą otwartą sesję; test. — `src-tauri/src/pty/manager.rs`, `src-tauri/src/plan/limits.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* 14
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml pty:: && cargo test --manifest-path src-tauri/Cargo.toml plan::`
- [x] **Step 17:** Tablica przewija się do aktywnej fali (pierwszej niezamkniętej z `waveStatus`): `scrollLeftFor(columnLefts, columnWidth, active)` w `src/lib/logic/boardScroll.ts` + test (½ poprzedniej, aktywna, następna, ½ kolejnej; pierwsza fala od lewej krawędzi); przewinięcie tylko przy zmianie aktywnej fali. — `src/lib/logic/{boardScroll.ts, boardScroll.test.ts}`, `src/lib/components/board/TaskBoard.svelte`
  - *Agent:* claude-sonnet
  - *Depends on:* 11, 12
  - *Verify:* `npm run check && npm test && npm run build`
- [x] **Step 18:** „Continue step N conversation” na karcie kroku, gdy jego worktree istnieje: historia zapisuje `conversation_id` i `cwd` (`#[serde(default)]`); komenda szuka ostatniej rozmowy kroku i otwiera ją w worktree kroku (`reopen_mode`, start w folderze z kroku 6); testy. — `src-tauri/src/history/{mod.rs, tracker.rs}`, `src-tauri/src/plan/continue_step.rs`, `src-tauri/src/commands/plans.rs`, `src/lib/api/stepConversation.ts`, `src/lib/components/board/TaskActions.svelte`
  - *Agent:* claude-opus
  - *Depends on:* 6, 9
  - *Verify:* `npm run verify`
- [x] **Step 19:** Sprzątanie terminali w widoku Terminals: „Hide idle” (chowa sesje bez `running`, licznik „Hidden (N)” pokazuje je z powrotem) i „Close merged (N)” (po potwierdzeniu zamyka sesje kroków z `done` w planie); czysta logika `src/lib/logic/terminalsTidy.ts` + test. — `src/lib/logic/{terminalsTidy.ts, terminalsTidy.test.ts}`, `src/lib/stores/sessions.svelte.ts`, `src/lib/components/workspace/{TerminalWorkspace.svelte, ProjectBar.svelte}`
  - *Agent:* gemini-neon
  - *Depends on:* 14
  - *Verify:* `npm run check && npm test && npm run build`

- [x] **Step 8:** Dokumentacja (też fale, blokada i słowniczek) (ROADMAP, AGENTS.md: moduł `restore`, plik `open-sessions.json`, wyłączeni dostawcy), pełna weryfikacja, instalator. — `.tasks/ROADMAP.md`, `AGENTS.md`
  - *Agent:* claude-sonnet
  - *Depends on:* 3, 4, 7, 12, 13, 14, 15, 16, 17, 18, 19
  - *Verify:* `npm run verify`

## 4. Definition of Done
- `npm run verify` przechodzi.
- Testy: dziennik (start, zmiana, zamknięcie przez człowieka usuwa, Quit zamraża, odczyt czyści), `restore_one` (Claude po id,
  Claude bez wiadomości, Antigravity „ostatnia”, brak folderu, wyłączony dostawca), kontrola planu z wyłączonym dostawcą,
  instrukcja bez wyłączonych agentów, argumenty orkiestratora z wybranym agentem.
- Ręcznie: 3 sesje (Claude, Gemini, krok planu w worktree) → Quit → start 2O → baner → „Restore all” otwiera te same rozmowy
  w tych samych folderach, karta kroku znów jest „running/waiting”; po restarcie komputera tak samo; zamknięty przez człowieka
  terminal nie wraca; przełącznik wyłączony = brak banera.
- Ręcznie: wyłączony Claude → brak agentów Claude w „New terminal”, w liście orkiestratora i w limitach; krok Claude w planie ma błąd.
- Ręcznie: start orkiestratora z innym agentem niż domyślny; „Use as default” zmienia ustawienie.
- Ręcznie: koniec fali → „Close wave N” otwiera nowego orkiestratora z poleceniem; w trakcie jego pracy kroki następnej fali
  mają wyłączone „Run”; po commicie orkiestratora ✓, komunikat „Wave N closed … Ready now: …” i powiadomienie;
  „?” na tablicy pokazuje słowniczek; nowa instrukcja orkiestratora ma „Słowniczek” (stara wersja zmigrowana).
- Ręcznie: agent kodujący z długim `cargo test` zostaje „running”; Esc → „Needs you” po ~3 s; krok z commitem i pracującym
  agentem nie jest „Ready to merge”; skończone sesje nie blokują limitu; tablica pokazuje aktywną falę; „Continue step N
  conversation” otwiera tę samą rozmowę w worktree kroku; „Hide idle” i „Close merged” działają, a po „Close merged”
  2O usuwa scalone worktree.

Sprawdzone przez Claude (2026-12-18): wszystkie 19 kroków scalone do `feat/2o-settings`, `npm run verify` przechodzi,
żaden plik ponad 150 linii, `invoke` tylko w `src/lib/api/`, migracja instrukcji v5→v6 zgodna z wersją zainstalowaną po fali 2.
Zostają testy ręczne z listy wyżej — do tego czasu Status: IN_PROGRESS.

## 5. Open Questions
- Brak.

## 6. Później (poza tym etapem)
- **Model decyzyjny** (pomysł człowieka, 2026-12-17): orkiestrator pisze plan i kroki, osobny model (nie agent CLI)
  podpowiada przy każdym kroku, któremu agentowi go dać; człowiek akceptuje i klika „Run”. Warunki: model lokalny albo własny
  klucz API dostawcy — nigdy przez `claude -p`/`agy -p` (subskrypcje); nic nie startuje samo; w chmurze = treść kroków trafia
  do kolejnej firmy (prywatność). Do ustalenia: który model (nazwa/link od człowieka).
- **Statystyki dla orkiestratora**: tabelka z historii (np. „Sonnet: 90% kroków bez poprawek, średnio 12 min”) wstawiana
  do instrukcji, żeby wybierał agentów na podstawie danych — bez dodatkowego modelu.
- **Profil Codex**: po instalacji `codex` (sprawdzić flagi, `--settings`/hooki, wznawianie rozmów).
- **Agenci niezależni od 2O** (wariant B): osobny proces trzymający terminale po wyjściu z 2O — tylko jeśli wariant A nie wystarczy.
