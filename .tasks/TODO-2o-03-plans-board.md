# Task: 2O etap 1c — orkiestrator, plany, tablica zadań, worktree, podsumowanie
Status: IN_PROGRESS
Target Branch: feat/2o-plans-board

## 1. Objective & Scope
- Przycisk „Orchestrator”: uruchamia agenta orkiestratora z instrukcją (jedyna umowa z modelami, sekcja 2).
- Odczyt planów `.tasks/TODO-*.md` z projektów, odświeżanie na żywo przy zmianie plików.
- Tablica: kolumny według profilu agenta, liczniki (gotowe / w toku / czeka / zablokowane / do scalenia / zrobione), ostrzeżenia o konfliktach plików.
- „Run” przy zadaniu: worktree `2o/<slug>/step-<n>` + terminal z agentem i promptem. Limit równoległych zadań per dostawca;
  po jego osiągnięciu przycisk zmienia się na „Run anyway” z oknem potwierdzenia (wyjaśnia ryzyko: limity subskrypcji, RAM/CPU, więcej przeglądów i konfliktów).
- Panel podsumowania i widok „Now” ze wszystkich projektów.
- Etykiety UI po angielsku (stany: Ready / Running / Waiting / Blocked / To merge / Done / Unassigned).
- Poza zakresem: scalanie gałęzi (robi orkiestrator), drzewo gita (etap 2), wdrożenia (etap 3).

## 2. Architecture & Data Contracts
Pliki: `src-tauri/resources/orchestrator-default.md`, `src-tauri/src/plan/{mod.rs, model.rs, parser.rs, checks.rs, watcher.rs, orchestrator.rs, start.rs}`,
`src-tauri/src/git/{mod.rs, run.rs}`, `src-tauri/src/worktree/{mod.rs, create.rs, registry.rs}`, `src-tauri/tests/fixtures/plan_*.md`, `src-tauri/tests/worktree.rs`,
zmiany `config/defaults.rs`, `config/store.rs`, `commands.rs`, `state.rs`; `src/lib/api/plans.ts`, `src/lib/logic/board.ts` + test, `src/lib/stores/plans.svelte.ts`,
`src/lib/components/board/{PlanSelector.svelte, TaskBoard.svelte, AgentColumn.svelte, TaskCard.svelte}`, `src/lib/components/summary/SummaryPanel.svelte`,
`src/lib/components/overview/NowView.svelte`, `src/lib/components/projects/ProjectView.svelte`.

**Format planu (umowa, czytana przez parser):**
```markdown
# Task: <tytuł>
Status: DRAFT|READY|IN_PROGRESS|BLOCKED|COMPLETED
Target Branch: feat/<slug>
## 3. Atomic Implementation Steps
- [x] **Step 1:** <opis> — `ścieżka/pliku`
  - *Agent:* <id profilu agenta>
  - *Depends on:* none | 1, 2
  - *Verify:* `<komenda>`
## Handoff
<dowolny tekst podsumowania>
```
Parser jest tolerancyjny: akceptuje też `Krok`, `*Zależy od:*`, `brak`; brak `*Agent:*` = zadanie bez przypisania; nieznane linie ignoruje.

Rust:
```rust
pub struct Plan { pub slug: String, pub file: String /* ".tasks/TODO-<slug>.md" */, pub title: String, pub status: String,
    pub target_branch: Option<String>, pub steps: Vec<PlanStep>, pub handoff: Option<String>, pub warnings: Vec<String>, pub modified_ms: u64 }
pub struct PlanStep { pub number: u32, pub title: String, pub done: bool, pub done_in_branch: bool, pub agent_id: Option<String>,
    pub depends_on: Vec<u32>, pub verify: Option<String>, pub files: Vec<String> /* ścieżki w `` z linii kroku */ }
pub fn parse_plan(content: &str, slug: &str, file: &str) -> Plan;
pub fn check_plan(plan: &mut Plan, known_agents: &[String]);   // ostrzeżenia EN: nieznany agent, zależność od nieistniejącego kroku, cykl
pub fn list_plans(project_path: &Path, known_agents: &[String]) -> Vec<Plan>;   // tylko .tasks/TODO-*.md, bez podkatalogów
pub fn can_start(plan: &Plan, step: u32, running: &[(String, u32)]) -> Result<(), String>;
//  błąd gdy: krok zrobiony, brak agenta, już działa, zależność nie ma done == true (done_in_branch NIE wystarcza)
pub fn run_git(cwd: &Path, args: &[&str]) -> Result<String, GitError>;   // git/run.rs, stdout trim, stderr w błędzie
pub fn branch_name(slug: &str, step: u32) -> String;                    // "2o/<slug>/step-<n>"
pub fn ensure_worktree(repo: &Path, root: &Path, project_id: &str, plan: &Plan, step: u32) -> Result<(WorktreeRecord, Vec<String>), WorktreeError>;
//  baza = target_branch jeśli istnieje lokalnie, inaczej bieżąca gałąź + ostrzeżenie; istniejący wpis → ponowne użycie
pub struct WorktreeRecord { pub project_id: String, pub plan_slug: String, pub step: u32, pub branch: String, pub base: String, pub path: String, pub created_at_ms: u64 }
pub fn render_instructions(template: &str, agents: &[AgentProfile], project_name: &str, today: &str) -> String;
//  placeholdery: {agents_table} (linie "- `id` — label — tier"), {project_name}, {today}
```
Rejestr worktree: `<app_local_data_dir>/worktrees.json`. Instrukcje orkiestratora: `<app_local_data_dir>/orchestrator/<project_id>.md`.
`done_in_branch` = krok odhaczony w kopii planu w worktree tego kroku. Watcher (`notify`, debounce 300 ms) obserwuje `.tasks/` projektów i ich worktree.

Komendy: `plans_list(project_id) -> Vec<Plan>`, `orchestrator_start(project_id, prompt: Option<String>, cols, rows) -> SessionInfo`
(kind Orchestrator, bez limitu; gdy profil nie ma `instructions_args` → prompt startowy „Przeczytaj i stosuj instrukcje z pliku <ścieżka>”, a dla dostawcy Antigravity dodatkowo `--add-dir <katalog instrukcji>`),
`task_start(project_id, plan_slug, step, cols, rows, override_limit: bool) -> SessionInfo` (`can_start` → limit `parallel_limits.for_provider(agent.provider)`, pomijany gdy `override_limit` → `ensure_worktree` → prompt z `task_prompt_template` → kind Task, `branch` i `provider` ustawione).
`provider_usage() -> Vec<{ provider, running, limit }>` — do liczników przy kolumnach i decyzji „Run” / „Run anyway”.
Zdarzenie: `plans-changed` `{ projectId }`.

TS (`logic/board.ts`):
```ts
type TaskState = 'done' | 'merge-pending' | 'running' | 'waiting' | 'ready' | 'blocked' | 'unassigned';
deriveStates(plan: Plan, sessions: SessionInfo[]): Record<number, TaskState>;
groupByAgent(plan: Plan, states: Record<number, TaskState>, agents: AgentProfile[]):
  { agentId: string | null; counts: Record<TaskState, number>; steps: PlanStep[] }[];
fileConflicts(plan: Plan, states: Record<number, TaskState>): Record<number, number[]>; // gotowy krok → kroki w toku z tymi samymi plikami
```

**Domyślna instrukcja orkiestratora** (`src-tauri/resources/orchestrator-default.md`, `include_str!` w `defaults.rs`; przy wczytaniu konfiguracji szablon równy `"TODO: szablon w etapie 1c"` zamieniany na ten):
```markdown
Jesteś orkiestratorem projektu {project_name} (data: {today}). Pracujesz z człowiekiem w aplikacji 2O.
1. Najpierw rozmawiasz: ustal cel, zakres, ograniczenia. Zadaj pytania, zanim zaczniesz planować. Nie pisz kodu, dopóki człowiek o to nie poprosi.
2. Plan zapisz w `.tasks/TODO-<slug>.md` w formacie:
   nagłówek `# Task:`, linie `Status:` i `Target Branch:`, sekcja `## 3. Atomic Implementation Steps`,
   kroki `- [ ] **Step N:** opis — \`ścieżki plików\``, pod każdym `*Agent:*`, `*Depends on:*` (none albo numery), `*Verify:*`.
3. Każdy krok przydziel jednemu agentowi z listy:
{agents_table}
   light: proste, mechaniczne zmiany; medium: typowe funkcje, UI, dokumentacja; heavy: architektura, bezpieczeństwo, migracje danych, trudne błędy.
   Wybieraj najtańszego agenta, który zrobi krok dobrze. Kroki niezależne oznacz `none`, żeby mogły iść równolegle.
   Kroki zmieniające te same pliki uczyń zależnymi.
4. Kroki uruchamia człowiek w 2O. Każdy krok dostaje worktree na gałęzi `2o/<slug>/step-N` od `Target Branch`. Nie uruchamiaj innych agentów sam.
   Nigdy nie wywołuj `claude -p`, `agy -p` ani innych agentów, żeby o coś zapytać.
5. Gdy kroki są gotowe, na prośbę człowieka przejrzyj gałęzie `2o/<slug>/step-*`, scal je do `Target Branch`, rozwiąż konflikty i odhacz kroki w głównym planie.
6. Wdrożenia wykonujesz według zasad danego projektu, tylko na prośbę człowieka. Co i gdzie wdrożyłeś, zapisz w sekcji `## Handoff`.
7. Utrzymuj `## Handoff` na końcu planu: stan, co zrobione, co dalej, ryzyka. Krótko.
```

## 3. Atomic Implementation Steps
- [x] **Step 1:** Plik domyślnej instrukcji, podpięcie w `defaults.rs`, migracja starego szablonu w `store::load`; testy: domyślny szablon zawiera `{agents_table}`, migracja działa. — `src-tauri/resources/orchestrator-default.md`, `src-tauri/src/config/defaults.rs`, `src-tauri/src/config/store.rs`
  - *Agent:* claude-opus-high
  - *Depends on:* none
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml config::`
- [x] **Step 2:** `Plan`/`PlanStep` + `parse_plan` z testami na fixture'ach: plan kompletny, plan bez agentów, polskie słowa kluczowe, `[x]`/`[X]`, sekcja Handoff, ścieżki w backtickach. — `src-tauri/src/plan/model.rs`, `src-tauri/src/plan/parser.rs`, `src-tauri/tests/fixtures/plan_*.md`
  - *Agent:* claude-sonnet
  - *Depends on:* none
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml plan::parser`
- [x] **Step 3:** `check_plan` (nieznany agent, brakujący krok, cykl) i `can_start` + testy każdego przypadku. — `src-tauri/src/plan/checks.rs`, `src-tauri/src/plan/start.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* 2
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml -- plan::checks plan::start`
- [x] **Step 4:** `run_git`, `branch_name`, `ensure_worktree`, rejestr JSON; test integracyjny na tymczasowym repo (`git init`, commit, worktree powstaje, ponowne wywołanie używa istniejącego, brak target branch → baza z bieżącej + ostrzeżenie). — `src-tauri/src/git/run.rs`, `src-tauri/src/worktree/*`, `src-tauri/tests/worktree.rs`
  - *Agent:* claude-opus-high
  - *Depends on:* 2
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml --test worktree`
- [x] **Step 5:** `list_plans` z ustawianiem `done_in_branch` z kopii planu w worktree; `PlanWatcher` (sync listy katalogów przy zmianie projektów/worktree); komenda `plans_list`, zdarzenie `plans-changed`. — `src-tauri/src/plan/mod.rs`, `src-tauri/src/plan/watcher.rs`, `src-tauri/src/commands.rs`, `src-tauri/src/state.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* 3, 4
  - *Verify:* `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings && cargo test --manifest-path src-tauri/Cargo.toml`
- [x] **Step 6:** `render_instructions` + test; komenda `orchestrator_start` (zapis pliku instrukcji, budowa komendy, sesja Orchestrator). — `src-tauri/src/plan/orchestrator.rs`, `src-tauri/src/commands.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* 1, 5
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml plan::orchestrator`
- [x] **Step 7:** Komendy `task_start` (kolejność: `can_start` → limit per dostawca lub `override_limit` → `ensure_worktree` → prompt → sesja Task) i `provider_usage`; testy: wypełnianie `task_prompt_template`, limit osiągnięty → błąd `limit reached`, `override_limit` → start. — `src-tauri/src/plan/start.rs`, `src-tauri/src/commands.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* 6
  - *Verify:* `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings && cargo test --manifest-path src-tauri/Cargo.toml`
- [x] **Step 8:** Typy TS, `api/plans.ts`, store planów (odświeżanie po `plans-changed`), `logic/board.ts` + testy (każdy stan, `merge-pending` blokuje zależne, grupowanie, konflikty plików). — `src/lib/types.ts`, `src/lib/api/plans.ts`, `src/lib/stores/plans.svelte.ts`, `src/lib/logic/board.ts`, `src/lib/logic/board.test.ts`
  - *Agent:* gemini
  - *Depends on:* 7
  - *Verify:* `npm run check && npm test`
- [x] **Step 9:** Tablica: `PlanSelector` (tytuł, status, postęp x/y), `TaskBoard` z `AgentColumn` (nagłówek w kolorze agenta, liczniki), `TaskCard` (numer, tytuł, pliki, zależności, stan, ostrzeżenie konfliktu, „Run” aktywne tylko dla `ready`; przy osiągniętym limicie dostawcy „Run anyway” z oknem potwierdzenia, „Show terminal” dla running/waiting). Nagłówek kolumny pokazuje też `running/limit` dostawcy. — `src/lib/components/board/*`
  - *Agent:* claude-sonnet
  - *Depends on:* 8
  - *Verify:* `npm run check && npm run build`
- [x] **Step 10:** `ProjectView` (nagłówek w kolorze projektu z przyciskiem „Orchestrator” i polem opcjonalnego promptu, tablica po lewej, `SummaryPanel` 340 px po prawej, terminale w doku); `SummaryPanel`: status planu, pasek postępu, liczniki per agent, ostrzeżenia, tekst Handoff (`white-space: pre-wrap`), lista oczekujących sesji z przejściem do terminala. — `src/lib/components/projects/ProjectView.svelte`, `src/lib/components/summary/SummaryPanel.svelte`, `src/routes/+page.svelte`
  - *Agent:* gemini
  - *Depends on:* 9
  - *Verify:* `npm run check && npm run build`
- [x] **Step 11:** `NowView` (pozycja „Now” na górze paska bocznego; działa też w odpiętym oknie terminali jako lista zakładek): wszystkie sesje running/waiting pogrupowane po projekcie (kolor), plany w toku z postępem, kliknięcie przenosi do projektu i terminala. — `src/lib/components/overview/NowView.svelte`, `src/lib/components/projects/ProjectList.svelte`
  - *Agent:* gemini
  - *Depends on:* 10
  - *Verify:* `npm run check && npm run build`
- [x] **Step 12:** Pełna weryfikacja. — całe repo
  - *Agent:* claude-sonnet
  - *Depends on:* 11
  - *Verify:* `npm run verify`

### Rewizja 1 (2026-12-16) — zgodność z przebudową terminali (etap 1b, rewizje 1–2)
- Nie ma doku terminali ani odpinanego okna. Pasek projektu (`workspace/ProjectBar.svelte`) dostaje przełącznik
  „Board | Terminals” i przycisk „Orchestrator” (z polem opcjonalnego promptu w małym oknie).
  Widok Board = `TaskBoard` + `SummaryPanel` 340 px; widok Terminals = istniejący `TerminalWorkspace`.
  „Run” i „Show terminal” przełączają na Terminals i ustawiają fokus na karcie sesji.
- Krok 10: zamiast `projects/ProjectView.svelte` → `board/BoardView.svelte`, zmiany `ProjectBar.svelte`, `+page.svelte`.
- Krok 11: `NowView` jako pozycja „Now” na górze paska bocznego (bez odpiętego okna).
- Sesje orkiestratora i zadań Claude dostają ten sam status line (`--settings`) co sesje ręczne, więc mają licznik kontekstu.
- Gałąź `feat/2o-plans-board` wychodzi z `feat/2o-terminals` (poprzednie etapy jeszcze nie w `main`).

### Odstępstwa od planu (implementacja)
- `ensure_worktree(repo, root, registry, project_id, plan, step)` — dodatkowo rejestr worktree (`data/worktrees.json`), z którego liczone jest „do scalenia”.
- `commands.rs` przekroczył 150 linii → moduł `src-tauri/src/commands/` (`mod.rs`, `sessions.rs`, `plans.rs`).
- `{today}` w instrukcji orkiestratora to data UTC (bez zależności od strefy czasowej).
- Logika limitów dostawców w `plan/limits.rs`, start kroku w `plan/task.rs`, treść instrukcji w `plan/instructions.rs`;
  typy planów TS w `src/lib/types-plans.ts` (re-eksport z `types.ts`); pasek boczny wydzielony do `layout/Sidebar.svelte`.
- „Now” ładuje plany wszystkich projektów przy wejściu (bez stałego odświeżania).

## 4. Definition of Done
- `npm run verify` przechodzi.
- Testy: parser (wszystkie warianty), kontrole planu, `can_start`, worktree na prawdziwym tymczasowym repo, `render_instructions`, `board.ts`.
- Ręcznie: orkiestrator w projekcie testowym pisze plan → tablica pojawia się sama; „Run” dla dwóch niezależnych kroków (Claude i Gemini) → dwa worktree, dwa terminale;
  agent odhacza krok w worktree → karta „do scalenia”; po scaleniu przez orkiestratora → „zrobione”, zależne kroki stają się „gotowe”.

## 5. Open Questions
- (none) — `claude --append-system-prompt-file` sprawdzone 2026-12-14 (Claude Code 2.1.332).
