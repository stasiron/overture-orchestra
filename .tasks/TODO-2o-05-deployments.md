# Task: 2O etap 3 — mapa środowisk i historia wdrożeń (tylko odczyt)
Status: READY
Target Branch: feat/2o-deployments

## 1. Objective & Scope
- Zakładka „Deployments”: karty środowisk (produkcja, staging, preview, …) z ostatnim wdrożeniem: stan, gałąź/ref, commit, czas, link.
- Historia wdrożeń na osi czasu i macierz „gałąź × środowisko” (czy głowa gałęzi jest już w danym środowisku) — obsługa wdrożeń z wielu gałęzi.
- Źródła wyłącznie istniejące: GitHub Deployments (Vercel, Actions), GitHub Releases, tagi git, wzmianki o wdrożeniach w sekcjach `## Handoff` planów.
- Przycisk „Prepare command for orchestrator” (np. cofnięcie środowiska do commita): wpisuje tekst do terminala orkiestratora **bez wysyłania**; Enter naciska człowiek.
- Poza zakresem: wykonywanie wdrożeń przez 2O, integracje z API Vercel/OVH/Docker, wymaganie od projektów plików konfiguracyjnych.

## 2. Architecture & Data Contracts
Pliki: `src-tauri/src/deploy/{mod.rs, model.rs, tags.rs, github.rs, notes.rs, aggregate.rs}`, `src-tauri/tests/fixtures/gh_{deployments,statuses,releases}.json`,
`src-tauri/tests/deploy.rs`, zmiany `commands.rs`; `src/lib/api/deploy.ts`, `src/lib/logic/deploy.ts` + test, `src/lib/stores/deploy.svelte.ts`,
`src/lib/components/deploy/{DeploymentsView.svelte, EnvironmentCard.svelte, DeployTimeline.svelte, DeployMatrix.svelte, OrchestratorNotes.svelte, PreparePromptButton.svelte}`.

Rust:
```rust
pub enum DeploySource { GitHub, Release, Tag, Note }                        // serde lowercase
pub struct Deployment { pub source: DeploySource, pub environment: String, pub git_ref: Option<String>, pub sha: Option<String>,
    pub state: String /* success|failure|pending|inactive|unknown */, pub url: Option<String>, pub created_ms: u64, pub description: Option<String> }
pub struct EnvironmentView { pub name: String, pub latest: Deployment, pub history: Vec<Deployment>, pub branches_containing: Vec<String> }
pub struct MatrixRow { pub branch: String, pub envs: Vec<(String, bool)> }  // true = głowa gałęzi jest przodkiem sha środowiska
pub struct NoteExcerpt { pub plan_slug: String, pub line: String }
pub struct DeployOverview { pub environments: Vec<EnvironmentView>, pub releases: Vec<Deployment>, pub tags: Vec<Deployment>,
    pub matrix: Vec<MatrixRow>, pub notes: Vec<NoteExcerpt>, pub warnings: Vec<String>, pub taken_at_ms: u64 }
pub fn parse_gh_deployments(json: &str) -> Vec<Deployment>;              // stan uzupełniany z ostatniego statusu
pub fn parse_gh_releases(json: &str) -> Vec<Deployment>;
pub fn list_tags(repo: &Path, limit: usize) -> Result<Vec<Deployment>, GitError>;  // for-each-ref refs/tags --sort=-creatordate
pub fn extract_notes(plans: &[Plan]) -> Vec<NoteExcerpt>;               // linie Handoff pasujące do (?i)(wdro|deploy|release|produkc|staging|rollback)
pub fn build_overview(..) -> DeployOverview;                            // max 20 gałęzi w macierzy, historia max 30 na środowisko
```
Źródła GitHub (gdy `github_enabled` i `gh` działa): `gh repo view --json nameWithOwner`,
`gh api repos/{o}/{r}/deployments?per_page=50`, dla najnowszego wdrożenia każdego środowiska `gh api repos/{o}/{r}/deployments/{id}/statuses?per_page=1`,
`gh release list --limit 20 --json tagName,name,publishedAt,isLatest,isPrerelease`. Brak `gh` → tylko tagi i notatki + ostrzeżenie.
`branches_containing`: `git branch --contains <sha> --format=%(refname:short)` (gdy sha jest lokalnie). Cache wyniku 60 s.

Komendy: `deploy_overview(project_id, force: bool) -> DeployOverview`, `orchestrator_prepare_input(project_id, text) -> Result<(), String>`
(pisze `sanitize_prompt(text)` do działającej sesji Orchestrator projektu **bez** `\r`; brak sesji → błąd „Start the orchestrator first”).

TS: `timeAgo(ms, now)` (po angielsku: „just now”, „5 min ago”, „yesterday”…), `stateColor(state)`, `rollbackPrompt(env, deployment)` → tekst polecenia
(polecenie jest dla modelu, więc może być po polsku; szablon edytowalny w ustawieniach orkiestratora).

Nowe zależności: none (otwieranie linków przez `tauri-plugin-opener` z szablonu `create-tauri-app`; jeśli go brak — zapytać człowieka).

## 3. Atomic Implementation Steps
- [ ] **Step 1:** Model + `list_tags` + test na tymczasowym repo (tagi lekkie i opisane, kolejność). — `src-tauri/src/deploy/model.rs`, `src-tauri/src/deploy/tags.rs`, `src-tauri/tests/deploy.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* none
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml --test deploy tags`
- [ ] **Step 2:** Parsery JSON GitHuba (fixture'y: kilka środowisk, brak statusu → `unknown`, preview z Vercela) + wywołania `gh` z obsługą braku. — `src-tauri/src/deploy/github.rs`, `src-tauri/tests/fixtures/gh_*.json`
  - *Agent:* gemini
  - *Depends on:* 1
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml deploy::github`
- [ ] **Step 3:** `extract_notes` + test na planach z sekcją Handoff (PL i EN słowa, brak sekcji). — `src-tauri/src/deploy/notes.rs`
  - *Agent:* gemini
  - *Depends on:* 1
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml deploy::notes`
- [ ] **Step 4:** `build_overview` (grupowanie po środowisku, `branches_containing`, macierz) + test na tymczasowym repo: dwie gałęzie, dwa „środowiska” wskazujące różne commity. — `src-tauri/src/deploy/aggregate.rs`, `src-tauri/tests/deploy.rs`
  - *Agent:* claude-opus-high
  - *Depends on:* 2, 3
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml --test deploy overview`
- [ ] **Step 5:** Komendy `deploy_overview` (cache 60 s, `force` omija) i `orchestrator_prepare_input` + test, że tekst nie zawiera `\r`/`\n`. — `src-tauri/src/commands.rs`, `src-tauri/src/deploy/mod.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* 4
  - *Verify:* `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings && cargo test --manifest-path src-tauri/Cargo.toml`
- [ ] **Step 6:** Typy TS, API, store, `logic/deploy.ts` + testy. — `src/lib/types.ts`, `src/lib/api/deploy.ts`, `src/lib/stores/deploy.svelte.ts`, `src/lib/logic/deploy.ts`, `src/lib/logic/deploy.test.ts`
  - *Agent:* gemini
  - *Depends on:* 5
  - *Verify:* `npm run check && npm test`
- [ ] **Step 7:** `DeploymentsView` w zakładce „Deployments”: `EnvironmentCard` (kolor stanu, ref, sha, czas, link), `DeployTimeline`, `DeployMatrix`, `OrchestratorNotes`; komunikat, gdy brak jakichkolwiek źródeł. — `src/lib/components/deploy/*`, `src/lib/components/projects/ProjectTabs.svelte`
  - *Agent:* claude-sonnet
  - *Depends on:* 6
  - *Verify:* `npm run check && npm run build`
- [ ] **Step 8:** `PreparePromptButton` przy karcie środowiska i wpisie historii („Prepare rollback to this deployment”) → `orchestrator_prepare_input` + przejście do terminala orkiestratora. Pełna weryfikacja. — `src/lib/components/deploy/PreparePromptButton.svelte`, `src/lib/components/deploy/EnvironmentCard.svelte`
  - *Agent:* claude-sonnet
  - *Depends on:* 7
  - *Verify:* `npm run verify`

## 4. Definition of Done
- `npm run verify` przechodzi.
- Testy: tagi, parsery GitHuba, notatki, agregacja i macierz na tymczasowym repo, brak `\r` w przygotowanym poleceniu.
- Ręcznie: projekt na Vercelu pokazuje produkcję i preview; projekt lokalny bez GitHuba pokazuje tagi i notatki orkiestratora bez błędów.

## 5. Open Questions
- (none)
