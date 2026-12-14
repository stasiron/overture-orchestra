# Task: 2O etap 1a — szkielet aplikacji, konfiguracja, projekty z kolorami, profile agentów
Status: IN_PROGRESS
Target Branch: feat/2o-foundation

## 1. Objective & Scope
- Działająca aplikacja Tauri 2 + SvelteKit (Svelte 5) z oknem „2O — OvertureOrchestra”.
- Trwała konfiguracja (JSON w katalogu konfiguracyjnym aplikacji): projekty, profile agentów, orkiestrator.
- Lista projektów w pasku bocznym, każdy z własnym kolorem; ekran ustawień (projekty, agenci, orkiestrator).
- Komenda `npm run verify` uruchamiająca wszystkie testy i linty.
- Interfejs po angielsku, tylko ciemny motyw (zmienne CSS w `src/app.css`).
- Poza zakresem: terminale (etap 1b), plany i tablica (1c), git (2). Nie tworzyć tych modułów.

## 2. Architecture & Data Contracts
Pliki do utworzenia:
- `package.json` (skrypty), `.prettierrc`, `vitest.config.ts`, `.gitignore`
- `src-tauri/src/config/{mod.rs, model.rs, defaults.rs, store.rs, validate.rs}`
- `src-tauri/src/{state.rs, commands.rs}`, zmiany w `src-tauri/src/lib.rs`, `src-tauri/tauri.conf.json`, `src-tauri/capabilities/default.json`
- `src/lib/types.ts`, `src/lib/api/config.ts`, `src/lib/logic/{color.ts, args.ts, projects.ts}` + `*.test.ts`
- `src/lib/stores/config.svelte.ts`
- `src/lib/components/layout/AppShell.svelte`, `src/lib/components/projects/ProjectList.svelte`
- `src/lib/components/settings/{SettingsView.svelte, ProjectSettings.svelte, AgentSettings.svelte, OrchestratorSettings.svelte}`
- `src/routes/+page.svelte`

Typy Rust (`config/model.rs`, wszystkie `#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]`, `#[serde(rename_all = "camelCase")]`):
```rust
pub struct AppConfig {
    pub version: u32,                     // = 1
    pub projects: Vec<Project>,
    pub agents: Vec<AgentProfile>,
    pub orchestrator: OrchestratorConfig,
    pub task_prompt_template: String,     // jedna linia, placeholdery: {step} {plan_path} {plan_title} {project_name} {branch}
    pub parallel_limits: ParallelLimits,  // limity równoległych sesji Task per dostawca
    pub worktree_root: Option<String>,    // None = <app_local_data_dir>/worktrees
    pub ui: UiConfig,
}
pub struct ParallelLimits { pub claude: u32, pub antigravity: u32, pub codex: u32, pub custom: u32 } // domyślnie 3, zakres 1..=20
pub struct UiConfig {
    pub close_to_tray: bool,        // domyślnie true: zamknięcie okna chowa do zasobnika
    pub terminals_detached: bool,   // domyślnie false: dok terminali w osobnym oknie (drugi monitor)
}
pub struct Project { pub id: String, pub name: String, pub path: String, pub color: String, pub github_enabled: bool }
pub enum Provider { Claude, Antigravity, Codex, Custom }          // serde lowercase
pub enum Tier { Light, Medium, Heavy }                            // serde lowercase
pub struct AgentProfile {
    pub id: String,              // kebab-case, unikalny, np. "claude-sonnet"
    pub label: String,           // np. "Claude Sonnet"
    pub provider: Provider,
    pub command: String,         // "claude" | "agy" | ścieżka
    pub args: Vec<String>,       // może zawierać "{prompt}"
    pub instructions_args: Option<Vec<String>>, // może zawierać "{file}", np. ["--append-system-prompt-file","{file}"]
    pub color: String,           // "#RRGGBB"
    pub tier: Tier,
}
pub struct OrchestratorConfig { pub agent_id: String, pub instructions_template: String }
```
Domyślni agenci (`config/defaults.rs`):
- `claude-sonnet`: `claude ["--model","sonnet","--effort","medium","{prompt}"]`, instructions_args `["--append-system-prompt-file","{file}"]`, tier light, `#D97757`
- `claude-opus-high`: `claude ["--model","opus","--effort","high","{prompt}"]`, te same instructions_args, tier heavy, `#B4532A`
- `gemini`: `agy ["--effort","medium","-i","{prompt}"]`, instructions_args `None`, tier medium, `#4285F4`
- orkiestrator: `agent_id = "claude-opus-high"`, `instructions_template` = tymczasowo `"TODO: szablon w etapie 1c"`.
- `task_prompt_template`: `Wykonaj Krok {step} z planu {plan_path} ("{plan_title}", projekt {project_name}). Pracujesz w osobnym worktree na gałęzi {branch}. Po zakończeniu odhacz krok w pliku planu i zrób commit.`
- Paleta projektów (10 kolorów): `#E4572E #29B6F6 #66BB6A #FFCA28 #AB47BC #26A69A #EF5350 #8D6E63 #5C6BC0 #EC407A`.

Funkcje Rust:
- `config::defaults::default_config() -> AppConfig`, `next_project_color(used: &[String]) -> String` (pierwszy nieużyty, potem cyklicznie).
- `config::validate::validate(cfg: &AppConfig) -> Vec<String>` — błędy po angielsku: duplikaty id, zły hex, id agenta nie kebab-case, `orchestrator.agent_id` nie istnieje, limit w `parallel_limits` poza 1..=20, `{prompt}` brak w args agenta.
- `ParallelLimits::for_provider(&self, p: &Provider) -> u32` (Custom → `custom`).
- `config::store::load(path: &Path) -> (AppConfig, Vec<String>)` — brak pliku → domyślne; uszkodzony → kopia `config.broken-<unix_ts>.json` + domyślne + ostrzeżenie.
- `config::store::save(path: &Path, cfg: &AppConfig) -> Result<(), ConfigError>` — zapis atomowy (plik tymczasowy w tym samym katalogu + rename).

Komendy Tauri (`commands.rs`): `config_get() -> AppConfig`, `config_save(cfg) -> Result<(), String>` (odrzuca, gdy `validate` niepusty),
`project_check(path) -> ProjectCheck { exists: bool, is_git_repo: bool }`, `project_add(path) -> Result<Project, String>` (id = uuid v4, name = nazwa folderu, kolor z palety),
`project_update(project) -> Result<(), String>`, `project_remove(id) -> Result<(), String>`, `config_warnings() -> Vec<String>`.

TS (`src/lib/logic`): `isHexColor(s)`, `readableTextColor(hex) -> '#000000'|'#ffffff'` (luminancja WCAG), `parseArgs(line) -> string[]` (spacje, cudzysłowy `"..."`), `formatArgs(args) -> string` (odwrotność, cudzysłowy gdy spacja), `sortProjects(projects)` (alfabetycznie, `localeCompare(b, undefined, { sensitivity: 'base' })`).

Nowe zależności: `tauri-plugin-dialog`, `tauri-plugin-notification`, `serde`, `serde_json`, `thiserror`, `uuid`, `tempfile` (dev), npm: `@tauri-apps/plugin-dialog`, `@tauri-apps/plugin-notification`, `vitest`, `prettier`, `prettier-plugin-svelte`.

## 3. Atomic Implementation Steps
- [x] **Step 1:** `git init`, szkielet `create-tauri-app` (szablon `svelte-ts`, npm) wygenerowany w `_scaffold/` nieinteraktywnie (flagi sprawdź w `npm create tauri-app@latest -- --help`), przeniesiony do katalogu głównego bez nadpisywania `AGENTS.md`, `CLAUDE.md`, `.tasks/`; `_scaffold/` usunięty. `tauri.conf.json`: productName `OvertureOrchestra`, identifier `app.overture.orchestra`, tytuł okna `2O — OvertureOrchestra`, 1600×1000. `.gitignore`: `node_modules`, `build`, `.svelte-kit`, `src-tauri/target`, `.env*`. `npm install` tworzy `package-lock.json` (commitowany; bez niego `npm ci` nie działa). — `package.json`, `src-tauri/tauri.conf.json`, `.gitignore`
  - *Agent:* claude-sonnet
  - *Depends on:* none
  - *Verify:* `npm ci && npm run build && cargo check --manifest-path src-tauri/Cargo.toml`
- [x] **Step 2:** Skrypty `check`, `lint` (`prettier --check .`), `format`, `test` (`vitest run`), `verify` (wszystkie komendy z AGENTS.md po kolei); `.prettierrc` z `prettier-plugin-svelte`; `.prettierignore` (`.tasks/`, `AGENTS.md`, `CLAUDE.md`, `package-lock.json`, `src-tauri/`, `build`, `.svelte-kit`) — inaczej `prettier --check .` padnie na istniejących plikach; `vitest.config.ts` (środowisko node, `src/lib/logic/**/*.test.ts`); `logic/color.ts` + test. — `package.json`, `.prettierrc`, `vitest.config.ts`, `src/lib/logic/color.ts`, `src/lib/logic/color.test.ts`
  - *Agent:* claude-sonnet
  - *Depends on:* 1
  - *Verify:* `npm run verify`
- [x] **Step 3:** Typy konfiguracji i `validate` z testami (każdy rodzaj błędu osobno + poprawna konfiguracja bez błędów). — `src-tauri/src/config/model.rs`, `src-tauri/src/config/validate.rs`, `src-tauri/src/config/mod.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* 1
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml config::`
- [x] **Step 4:** Wartości domyślne i paleta; test: `validate(&default_config())` jest puste, `next_project_color` cykliczny. — `src-tauri/src/config/defaults.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* 3
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml config::defaults`
- [x] **Step 5:** `store::load`/`save` z testami na `tempfile`: brak pliku, zapis i odczyt, uszkodzony JSON (powstaje kopia `config.broken-*`). — `src-tauri/src/config/store.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* 4
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml config::store`
- [x] **Step 6:** `AppState { config: Mutex<AppConfig>, config_path: PathBuf, warnings: Vec<String> }`, komendy z sekcji 2, rejestracja pluginów dialog i notification w `lib.rs`, uprawnienia w `capabilities/default.json`. — `src-tauri/src/state.rs`, `src-tauri/src/commands.rs`, `src-tauri/src/lib.rs`, `src-tauri/capabilities/default.json`
  - *Agent:* claude-sonnet
  - *Depends on:* 5
  - *Verify:* `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings && cargo test --manifest-path src-tauri/Cargo.toml`
- [x] **Step 7:** Typy TS lustrzane i wrappery `invoke`; `logic/args.ts` i `logic/projects.ts` z testami (`parseArgs(formatArgs(x))` == x dla argumentów ze spacjami). — `src/lib/types.ts`, `src/lib/api/config.ts`, `src/lib/logic/args.ts`, `src/lib/logic/projects.ts`, testy
  - *Agent:* gemini
  - *Depends on:* 2, 3
  - *Verify:* `npm run check && npm test`
- [x] **Step 8:** Store konfiguracji (runes) + `AppShell` (pasek boczny 260 px, obszar główny, dolny dok — na razie pusty) + `ProjectList` (pasek w kolorze projektu, nazwa, zaznaczenie). Wybrany projekt ustawia zmienną CSS `--project-color` i kolorowy nagłówek. Ostrzeżenia z `config_warnings` jako baner. Ciemny motyw: paleta jako zmienne CSS w `src/app.css`. — `src/app.css`, `src/lib/stores/config.svelte.ts`, `src/lib/components/layout/AppShell.svelte`, `src/lib/components/projects/ProjectList.svelte`, `src/routes/+page.svelte`
  - *Agent:* claude-sonnet
  - *Depends on:* 6, 7
  - *Verify:* `npm run check && npm run build`
- [x] **Step 9:** Ustawienia projektów: dodawanie przez okno wyboru folderu (`@tauri-apps/plugin-dialog`), ostrzeżenie gdy nie repo git, zmiana nazwy, `<input type="color">`, przełącznik GitHub, usuwanie z potwierdzeniem (usuwa tylko z listy, nie z dysku). — `src/lib/components/settings/SettingsView.svelte`, `src/lib/components/settings/ProjectSettings.svelte`
  - *Agent:* gemini
  - *Depends on:* 8
  - *Verify:* `npm run check && npm run build`
- [x] **Step 10:** Ustawienia agentów i orkiestratora: lista profili (id, etykieta, dostawca, komenda, argumenty jako jedna linia przez `parseArgs`/`formatArgs`, kolor, tier), dodaj/usuń; orkiestrator (wybór agenta, pole szablonu instrukcji, szablon promptu zadania, limity równoległości per dostawca — 4 pola liczbowe z opisem: chronią limity subskrypcji, RAM/CPU i Twoją uwagę; przełączniki `closeToTray`). Błędy `config_save` wyświetlane przy formularzu. — `src/lib/components/settings/AgentSettings.svelte`, `src/lib/components/settings/OrchestratorSettings.svelte`
  - *Agent:* gemini
  - *Depends on:* 8
  - *Verify:* `npm run check && npm run build`
- [x] **Step 11:** Pełna weryfikacja i formatowanie całości. — całe repo
  - *Agent:* claude-sonnet
  - *Depends on:* 9, 10
  - *Verify:* `npm run verify`

## 4. Definition of Done
- `npm run verify` przechodzi.
- Testy: walidacja (każdy błąd), domyślna konfiguracja poprawna, zapis/odczyt/uszkodzony plik, `parseArgs`/`formatArgs` w obie strony, `readableTextColor`.
- Ręcznie (człowiek, `npm run tauri dev`): dodanie 2 projektów → różne kolory; restart → konfiguracja zachowana; zmiana koloru działa w nagłówku.

## 5. Open Questions
- (none)

## Handoff
- Kroki 1–11 zrobione na `feat/2o-foundation`; `npm run verify` przechodzi (Vitest 13 testów, Rust 24 testy: 19 jednostkowych + 5 integracyjnych `tests/state.rs`).
- Do zrobienia przez człowieka (DoD, ręcznie, `npm run tauri dev`): dodać 2 projekty → różne kolory; restart → konfiguracja zachowana; zmiana koloru widoczna w nagłówku. Potem `Status: COMPLETED` i scalenie do `main`.
- Odstępstwa od listy plików: `src-tauri/src/config/validate_tests.rs` (testy wydzielone przez limit 150 linii), `src-tauri/tests/state.rs` (testy `AppState`), `+page.svelte` zmieniany w kroku 9 (przycisk Settings). Logika projektów (`add/update/remove`) siedzi w `state.rs`, komendy są cienkie.
- `config::store::load` dodatkowo zwraca błędy `validate` wczytanego pliku jako ostrzeżenia (baner).
- `npm audit`: 3 zgłoszenia w `cookie` przez `@sveltejs/kit` — dotyczą SSR, aplikacja jest SPA bez serwera; poprawka wymaga major bump kit, pominięta.
