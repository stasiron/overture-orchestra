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

### Rewizja 2 (2026-12-16) — plan w JSON, drzewo zależności, profile z modelem i poziomem myślenia
Powód: plan z orkiestratora trafił do submodułu (`party-games/.tasks/`), więc tablica była pusta; parser Markdown pomija błędy po cichu;
profile agentów nie pozwalają wybrać modelu i poziomu myślenia; tablica nie pokazuje drzewa zależności.
**Ta rewizja zastępuje format Markdown z sekcji 2.** 2O czyta wyłącznie plany JSON; `parser.rs` i fixtury `plan_*.md` znikają.

**Plan (umowa, czytana bez AI):** plik `.tasks/<slug>.plan.json` w repozytorium git, w którym zmienia się kod —
w katalogu projektu albo w jego submodule (ścieżki z `<projekt>/.gitmodules`, linie `path = …`). Jeden plan = jedno repo.
`<slug>` = `[a-z0-9-]+`. Nieznane pola to błąd (`deny_unknown_fields`), żeby literówki nie znikały po cichu.
```json
{
  "version": 1,
  "title": "Naprawa błędów i ujednolicenie lintera",
  "status": "ready",
  "targetBranch": "refactor/optimize-unify",
  "goal": "Co i po co, 1–5 zdań.",
  "steps": [
    {
      "id": 1,
      "title": "Przywrócić talię „Kto najprędzej?”",
      "task": "Pełne polecenie dla agenta: co, gdzie, jak sprawdzić.",
      "agent": "claude-sonnet",
      "effort": "medium",
      "dependsOn": [],
      "files": ["src/data/games/kto-najpredzej.json"],
      "verify": "npm test",
      "done": false
    }
  ],
  "notes": ""
}
```
Wymagane: `version` (=1), `title`, `steps`, w kroku `id`, `title`, `task`, `agent`, `dependsOn`, `files`.
Opcjonalne: `status` (`draft|ready|in_progress|done`, domyślnie `draft`), `targetBranch` (brak = bieżąca gałąź + ostrzeżenie),
`goal`, `notes`, `effort` (brak = domyślny poziom profilu), `verify`, `done` (domyślnie `false`).

Rust (`plan/model.rs`):
```rust
pub struct Plan { pub id: String /* "optimize-unify" albo "party-games/optimize-unify" */, pub slug: String,
    pub repo: String /* "" = katalog projektu, inaczej ścieżka submodułu */, pub file: String /* względem projektu */,
    pub title: String, pub status: String, pub target_branch: Option<String>, pub goal: String, pub notes: String,
    pub steps: Vec<PlanStep>, pub errors: Vec<String>, pub warnings: Vec<String>, pub modified_ms: u64 }
pub struct PlanStep { pub id: u32, pub title: String, pub task: String, pub agent_id: String, pub effort: Option<String>,
    pub depends_on: Vec<u32>, pub files: Vec<String>, pub verify: Option<String>, pub done: bool, pub done_in_branch: bool }
```
- **Błędy** (blokują Run, plan widać na tablicy z listą błędów): zły JSON (z linią i kolumną), nieznane/brakujące pole, `version` ≠ 1,
  zły slug, zduplikowane `id`, zależność od siebie lub od nieistniejącego kroku, cykl, nieznany agent, `effort` spoza poziomów profilu.
- **Ostrzeżenia:** kroki mogące iść równolegle (żaden nie zależy pośrednio od drugiego) zmieniają ten sam plik; krok bez `files`;
  brak `targetBranch`.

**Profile agentów** (`config/model.rs`): nowe pola `model: Option<String>`, `efforts: Vec<String>`, `default_effort: Option<String>`,
`use_for: String` (opis „do czego”, trafia do instrukcji orkiestratora); pole `tier` znika. `args` mogą zawierać `{model}` i `{effort}`.
`OrchestratorConfig` dostaje `effort: Option<String>`. Walidacja: jeśli `args` zawiera `{effort}`, to `efforts` niepuste i `default_effort` ∈ `efforts`.
Domyślny katalog (sprawdzone `claude --help`, `agy --help`, `agy models` 2026-12-16):

| id | dostawca | args | model | efforts | domyślny |
|---|---|---|---|---|---|
| `claude-sonnet` | claude | `--model {model} --effort {effort} {prompt}` | `sonnet` | low, medium, high, xhigh, max | medium |
| `claude-opus` | claude | jw. | `opus` | low, medium, high, xhigh, max | high |
| `gemini-neon` | antigravity | `--model {model}-{effort} -i {prompt}` | `gemini-4-neon` | low, medium, high, xhigh | medium |
| `gemini-carbon` | antigravity | jw. | `gemini-4-carbon` | low, medium, high | medium |
| `gemini-hydrogen` | antigravity | jw. | `gemini-4-hydrogen` | low, medium, high, xhigh | medium |

Migracja: `claude-opus-high` → `claude-opus`, `gemini` → `gemini-neon` (także w `orchestrator.agent_id`, z `effort` = high dla Opusa);
profile domyślne bez nowych pól dostają je z katalogu; brakujące profile z katalogu są dopisywane; profile użytkownika zostają bez zmian.

**Sprawdzanie planu bez AI:** `overture-orchestra.exe --check-plan <plik> --config <config.json>` (ten sam tryb co `--statusline`,
przed startem Tauri): wypisuje `OK: <n> steps` i kończy z kodem 0 albo listę błędów i ostrzeżeń z kodem 1. Orkiestrator uruchamia to sam po zapisaniu planu.

**Drzewo na tablicy (liczone w TS, bez AI):** warstwa kroku = 0 bez zależności, inaczej 1 + max(warstwa zależności).
Kolumny = warstwy; u góry pasek „Ready now” z krokami do puszczenia; karta pokazuje agenta z poziomem, „needs: …” i „unlocks: …”;
najechanie/zaznaczenie podświetla zależności i zależne; strzałki SVG między kartami. „Unlocks” = zależne, którym po scaleniu tego kroku nie zostaje nic do czekania.
Zależne startują dopiero po scaleniu (stan „Done”) — inaczej pracowałyby na kodzie bez zmian, na których się opierają.

- [x] **Step 13:** Profile z modelem i poziomem: nowe pola, `{model}`/`{effort}` w budowaniu komendy, katalog domyślny, migracja, walidacja, `effort` w `StartRequest` i orkiestratorze. — `src-tauri/src/config/{model.rs, defaults.rs, migrate.rs, validate.rs}`, `src-tauri/src/command/build.rs`, `src-tauri/src/launch/plan.rs`, `src/lib/types.ts`
  - *Agent:* claude-opus-high
  - *Depends on:* 12
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml config:: command:: launch::`
- [x] **Step 14:** UI profili: edycja modelu, poziomów, domyślnego poziomu i „Use for” w ustawieniach; poziom orkiestratora; wybór poziomu w Launcherze. — `src/lib/components/settings/{AgentSettings.svelte, OrchestratorSettings.svelte}`, `src/lib/components/workspace/LauncherAgents.svelte`, `src/lib/logic/agents.ts`
  - *Agent:* claude-sonnet
  - *Depends on:* 13
  - *Verify:* `npm run check && npm test`
- [x] **Step 15:** Plan JSON: model, wczytanie z błędami (linia/kolumna), kontrole błędów i ostrzeżeń (w tym równoległe kroki na tych samych plikach); usunięcie parsera Markdown. — `src-tauri/src/plan/{model.rs, load.rs, checks.rs}`, `src-tauri/tests/fixtures/*.plan.json`
  - *Agent:* claude-opus-high
  - *Depends on:* 13
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml plan::`
- [x] **Step 16:** Repozytoria planów: projekt + submoduły z `.gitmodules`; lista `*.plan.json` ze wszystkich, `id` planu, „do scalenia” z kopii JSON w worktree; watcher obserwuje `.tasks` submodułów; rejestr worktree zapisuje `plan_id` i `repo`. — `src-tauri/src/plan/{repos.rs, list.rs, watcher.rs}`, `src-tauri/src/worktree/registry.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* 15
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml plan:: worktree::`
- [x] **Step 17:** Start kroku z planu JSON: `plan_id` zamiast `plan_slug` (Rust i TS), worktree w repo planu, `effort` kroku w komendzie, nowy domyślny prompt zadania („ustaw `\"done\": true` przy kroku {step}”) z migracją, plan z błędami nie startuje. — `src-tauri/src/plan/{task.rs, task_tests.rs, start.rs}`, `src-tauri/src/pty/session.rs`, `src-tauri/src/config/defaults.rs`
  - *Agent:* claude-opus-high
  - *Depends on:* 16
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml plan::task`
- [x] **Step 18:** Tryb `--check-plan <plik> --config <config.json>` (kody wyjścia 0/1, czytelne komunikaty). — `src-tauri/src/plan/check_cli.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/main.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* 15
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml plan::check_cli`
- [x] **Step 19:** Nowa instrukcja orkiestratora: rodzaj prośby (pytanie/przegląd → odpowiedź lub raport `.tasks/<slug>.report.md`, mała zmiana → 1 krok, większa praca → plan), rozmiar kroku = jeden sprawdzalny commit, tylko prawdziwe zależności i maksymalna równoległość, kroki równoległe nie dzielą plików, tabela agentów z poziomami i „Use for”, wzór JSON, lista repozytoriów (`{repos}` z pełnymi ścieżkami), komenda sprawdzająca (`{check_command}`); migracja niezmienionego starego szablonu. — `src-tauri/resources/orchestrator-default.md`, `src-tauri/src/plan/{instructions.rs, orchestrator.rs}`, `src-tauri/src/config/migrate.rs`
  - *Agent:* claude-opus-high
  - *Depends on:* 13, 16, 18
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml plan::orchestrator config::`
- [x] **Step 20:** Front: typy planu JSON, `board.ts` (stany po `id`, warstwy, zależne, „unlocks”, „ready now”) + testy; store/API na `plan_id`. — `src/lib/types-plans.ts`, `src/lib/logic/board.ts`, `src/lib/logic/board.test.ts`, `src/lib/stores/plans.svelte.ts`, `src/lib/api/plans.ts`
  - *Agent:* claude-sonnet
  - *Depends on:* 17
  - *Verify:* `npm test`
- [x] **Step 21:** Widok drzewa: kolumny = warstwy, pasek „Ready now”, karta z agentem i poziomem, „needs/unlocks”, podświetlanie, panel błędów planu (Run wyłączony), liczniki dostawców w nagłówku; `AgentColumn` znika; podsumowanie i „Now” na nowym modelu. — `src/lib/components/board/{TaskBoard.svelte, TreeLayer.svelte, ReadyBar.svelte, TaskCard.svelte, PlanErrors.svelte, PlanSelector.svelte}`, `src/lib/components/summary/SummaryPanel.svelte`, `src/lib/components/overview/NowPlans.svelte`
  - *Agent:* claude-sonnet
  - *Depends on:* 20
  - *Verify:* `npm run check && npm test`
- [x] **Step 22:** Strzałki zależności (SVG) między kartami w widoku drzewa, przeliczane przy zmianie rozmiaru i przewijaniu. — `src/lib/components/board/DependencyLines.svelte`, `src/lib/logic/lines.ts` + test
  - *Agent:* claude-sonnet
  - *Depends on:* 21
  - *Verify:* `npm run check && npm test`
- [x] **Step 23:** Dokumentacja (format planu JSON w AGENTS.md i ROADMAP), pełna weryfikacja. — `AGENTS.md`, `.tasks/ROADMAP.md`
  - *Agent:* claude-sonnet
  - *Depends on:* 14, 19, 22
  - *Verify:* `npm run verify`

### Rewizja 3 (po pierwszym planie JSON w Paty Games)
Orkiestrator podzielił jedno zlecenie na 3 plany („etapy”); etap 3 (`draft`) pokazywał krok „Ready” z aktywnym Run,
kafelki planów miały identyczne ucięte tytuły, na start otwierał się najnowszy plik, a rozwinięta karta rozciągała kolumnę.

- [x] **Step 24:** Plan w statusie `draft` nie pozwala uruchomić kroków: w `deriveStates` gotowe kroki szkicu są „blocked”, `readyNow` pusty,
  pasek „This plan is a draft” w `PlanProblems`; `can_start` w Rust odmawia. — `src/lib/logic/board.ts`, `src/lib/components/board/PlanProblems.svelte`, `src-tauri/src/plan/start.rs` + testy
  - *Agent:* claude-sonnet
  - *Depends on:* 23
  - *Verify:* `npm test && cargo test --manifest-path src-tauri/Cargo.toml plan::start`
- [x] **Step 25:** Kafelki planów: pełny tytuł (2 linie), repozytorium (submoduł), kolejność in_progress → ready → draft → done, na start otwiera się pierwszy z nich.
  — `src/lib/logic/plans.ts` + test, `src/lib/stores/plans.svelte.ts`, `src/lib/components/board/PlanSelector.svelte`
  - *Agent:* claude-sonnet
  - *Depends on:* 24
  - *Verify:* `npm run check && npm test`
- [x] **Step 26:** Szczegóły kroku (pełne polecenie, verify, pliki, needs/unlocks) w prawym panelu zamiast rozwijania karty; wybór kroku w `plansStore`.
  — `src/lib/components/summary/StepDetails.svelte`, `SummaryPanel.svelte`, `src/lib/components/board/{TaskBoard,TaskCard,CardDetails}.svelte`, `src/lib/stores/plans.svelte.ts`
  - *Agent:* claude-sonnet
  - *Depends on:* 25
  - *Verify:* `npm run check && npm test`
- [x] **Step 27:** Instrukcja orkiestratora: jedno zlecenie = jeden plan bez limitu kroków; osobne plany tylko dla innego repozytorium lub gałęzi, kolejne jako `draft`
  z informacją w `notes`; migracja niezmienionego szablonu z rewizji 2 (`orchestrator-v2.md`). — `src-tauri/resources/orchestrator-{default,v2}.md`, `src-tauri/src/config/migrate.rs` + test
  - *Agent:* claude-sonnet
  - *Depends on:* 23
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml config::`

### Rewizja 4 (dwie ikony w zasobniku, zależności po najechaniu, skille)
Skrót na pulpicie przy 2O schowanym w zasobniku uruchamiał drugą kopię (dwie ikony). Człowiek zgodził się na `tauri-plugin-single-instance`.

- [ ] **Step 28:** Jedna instancja: `tauri-plugin-single-instance` (pierwszy plugin), druga kopia pokazuje okno pierwszej i kończy się; wpis w zatwierdzonych zależnościach.
  — `src-tauri/Cargo.toml`, `src-tauri/src/lib.rs`, `.tasks/ROADMAP.md`
  - *Agent:* claude-sonnet
  - *Depends on:* 27
  - *Verify:* `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`
- [ ] **Step 29:** Najechanie na krok podświetla kroki, które muszą być zrobione przed nim (i strzałki między nimi); najechanie na nagłówek fali — kroki tej fali i ich poprzedników.
  Kliknięcie dalej pokazuje całą ścieżkę i szczegóły. — `src/lib/logic/tree.ts` + test, `src/lib/components/board/{TaskBoard,TaskCard}.svelte`
  - *Agent:* claude-sonnet
  - *Depends on:* 26
  - *Verify:* `npm run check && npm test`
- [ ] **Step 30:** Katalog skilli: 2O czyta nazwy i opisy z `SKILL.md` (Claude: `~/.claude/skills`, `<repo>/.claude/skills`; Antigravity: `~/.gemini/config/skills`,
  `~/.gemini/skills`, `<repo>/.agent/skills`) i wstawia je do instrukcji orkiestratora (`{skills}`); szablon z rewizji 3 migruje się (`orchestrator-v3.md`).
  — `src-tauri/src/skills/{mod,scan}.rs` + testy, `src-tauri/src/plan/instructions.rs`, `src-tauri/resources/orchestrator-default.md`, `src-tauri/src/config/migrate.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* 27
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml`
- [ ] **Step 31:** Pole kroku `skills` (opcjonalne): ostrzeżenie, gdy dostawca agenta nie ma skilla; polecenie kroku dostaje `{skills}` („Użyj skilli: …”);
  skille na karcie i w szczegółach kroku. — `src-tauri/src/plan/{model,checks,prompt}.rs`, `src-tauri/src/config/{defaults,migrate}.rs`, `src/lib/types-plans.ts`, komponenty tablicy
  - *Agent:* claude-sonnet
  - *Depends on:* 30
  - *Verify:* `npm run verify`

## 4. Definition of Done
- `npm run verify` przechodzi.
- Testy: parser (wszystkie warianty), kontrole planu, `can_start`, worktree na prawdziwym tymczasowym repo, `render_instructions`, `board.ts`.
- Ręcznie: orkiestrator w projekcie testowym pisze plan → tablica pojawia się sama; „Run” dla dwóch niezależnych kroków (Claude i Gemini) → dwa worktree, dwa terminale;
  agent odhacza krok w worktree → karta „do scalenia”; po scaleniu przez orkiestratora → „zrobione”, zależne kroki stają się „gotowe”.

- Rewizja 2, testy: wczytanie JSON (poprawny, zły JSON z linią, nieznane pole, cykl, nieznany agent i poziom, równoległe kroki na tym samym pliku),
  plany w submodule, start kroku w repo submodułu z poziomem z planu, `--check-plan`, warstwy i „unlocks” w `board.ts`, migracja profili i szablonu.
- Rewizja 2, ręcznie: orkiestrator w Paty Games zapisuje plan JSON w `party-games/.tasks/`, sam go sprawdza `--check-plan`, tablica pokazuje drzewo;
  Run dla kroku Gemini Neon (high) startuje `agy --model gemini-4-neon-high`; po scaleniu kroku jego zależne trafiają do „Ready now”.

## 5. Open Questions
- Rewizja 2: opis „Use for” dla Gemini Neon / Carbon / Hydrogen — uzupełnia człowiek w ustawieniach (domyślnie pusty, orkiestrator widzi tylko nazwę i poziomy).
- (none) — `claude --append-system-prompt-file` sprawdzone 2026-12-14 (Claude Code 2.1.332).
