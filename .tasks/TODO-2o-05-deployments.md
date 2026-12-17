# Task: 2O etap 3 — mapa środowisk i historia wdrożeń (tylko odczyt)
Status: IN_PROGRESS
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

### Dopasowanie do kodu po etapie 2 (nadrzędne wobec opisu powyżej)
- Plany są w JSON (`.tasks/<slug>.plan.json`): notatki o wdrożeniach z pola `notes` planu (linie/zdania), nie z sekcji `## Handoff`.
  Słowa: wdro, deploy, release, produkc, prod, staging, rollback, vercel, cofn (bez zależności `regex`, zwykłe `contains` na małych literach).
- Projekty z submodułami: komendy biorą `repo` jak w zakładce Git (`git_repos`); domyślne repo w zakładce = pierwsze z remote GitHub, inaczej "".
- GitHub: stan połączenia z `git::github_status`; `owner/name` z remote (bez `gh repo view`); `gh` przez `git::run::gh`. Wdrożenia tylko przy `connected`;
  inaczej znacznik jak w zakładce Git i same tagi + notatki.
- Prawdziwe wdrożenia z Vercela: `ref` bywa samym sha, środowiska „Production”, „Production – <projekt>”, „Preview”; wdrożony commit często nie jest pobrany
  lokalnie → komórki macierzy i `branches_containing` są `Option` (None = commit nie jest lokalnie, ostrzeżenie „run git fetch”).
- Macierz: jedno `git branch --merged <sha>` na środowisko (zamiast is-ancestor na komórkę); `MatrixCell { env, contains: Option<bool> }`.
- Komendy w `src-tauri/src/commands/deploy.rs`. `orchestrator_prepare_input` zastąpione frontem: tekst w jednej linii (`oneLine`, test bez `\r`/`\n`)
  wpisywany przez `session_write` do działającej sesji orkiestratora projektu; gdy jej nie ma — start orkiestratora bez polecenia i wpisanie tekstu
  przy pierwszym „czeka na Ciebie” (`sessionsStore.adopt`, jak „Fix in terminal…”). Zawsze bez Enter.
- Szablon polecenia cofnięcia na razie w `logic/deploy.ts` (bez edycji w ustawieniach). `timeAgo` = istniejące `ago` z `logic/gitLabels.ts`.
- Zakładka: przycisk „Deployments” w `ProjectBar` (`ProjectView` + "deploy"). Linki przez `@tauri-apps/plugin-opener` (już jest).
- Budowa: Claude Opus w tej sesji (linie *Agent:* to docelowy podział).

## 3. Atomic Implementation Steps
- [x] **Step 1:** Model (`DeploySource`, `Deployment` z `production`, `EnvironmentView`, `MatrixCell`, `MatrixRow`, `NoteExcerpt`, `DeployOverview`) + `list_tags`
  (lekkie i opisane: sha commita przez `%(*objectname)`, data, temat) + test na tymczasowym repo. — `src-tauri/src/deploy/{mod.rs, model.rs, tags.rs}`, `src-tauri/tests/deploy.rs`
  - *Depends on:* none
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml --test deploy tags`
- [x] **Step 2:** Parsery JSON GitHuba (wdrożenia, status, wydania; fixture'y syntetyczne: kilka środowisk, brak statusu → `unknown`, preview z Vercela,
  ref = sha) + wywołania `gh api` (wdrożenia `per_page=100`, status najnowszego wdrożenia każdego środowiska, max 10) i `gh release list`. — `src-tauri/src/deploy/github.rs`, `src-tauri/tests/fixtures/gh_{deployments,statuses,releases}.json`
  - *Depends on:* 1
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml deploy::github`
- [x] **Step 3:** `extract_notes` z pola `notes` planów (PL i EN, plan bez notatek). — `src-tauri/src/deploy/notes.rs`
  - *Depends on:* 1
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml deploy::notes`
- [x] **Step 4:** `build_overview`: grupowanie po środowisku (produkcja pierwsza), historia max 30, `branches_containing`, macierz (max 20 gałęzi, domyślna pierwsza),
  ostrzeżenie o niepobranych commitach + test na tymczasowym repo (dwie gałęzie, dwa środowiska na różnych commitach, jedno na commicie spoza repo). — `src-tauri/src/deploy/aggregate.rs`, `src-tauri/tests/deploy.rs`
  - *Depends on:* 2, 3
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml --test deploy overview`
- [x] **Step 5:** Komenda `deploy_overview(project_id, repo, force)` (cache 60 s, `force` omija) składająca źródła wg stanu GitHuba. — `src-tauri/src/commands/deploy.rs`, `src-tauri/src/deploy/mod.rs`, `src-tauri/src/lib.rs`
  - *Depends on:* 4
  - *Verify:* `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings && cargo test --manifest-path src-tauri/Cargo.toml`
- [x] **Step 6:** Typy TS, API, store, `logic/deploy.ts` (`stateColor`, `rollbackPrompt`, `oneLine`, `envOrder`) + testy. — `src/lib/types-deploy.ts`, `src/lib/api/deploy.ts`, `src/lib/stores/deploy.svelte.ts`, `src/lib/logic/deploy.ts`, `src/lib/logic/deploy.test.ts`
  - *Depends on:* 5
  - *Verify:* `npm run check && npm test`
- [x] **Step 7:** Zakładka „Deployments”: `DeploymentsView` (repo, Refresh, znacznik GitHub, ostrzeżenia), `EnvironmentCard` (kolor stanu, ref, sha, czas, link),
  `DeployTimeline` (wdrożenia, wydania, tagi), `DeployMatrix`, `OrchestratorNotes`; komunikat, gdy brak źródeł. — `src/lib/components/deploy/*`, `ProjectBar.svelte`, `+page.svelte`, `app.css`
  - *Depends on:* 6
  - *Verify:* `npm run check && npm run build`
- [x] **Step 8:** `PreparePromptButton` („Prepare rollback…”) przy karcie środowiska i wpisie historii → tekst w terminalu orkiestratora bez Enter. Dokumentacja, pełna weryfikacja. — `src/lib/components/deploy/PreparePromptButton.svelte`, `EnvironmentCard.svelte`, `DeployTimeline.svelte`
  - *Depends on:* 7
  - *Verify:* `npm run verify`

## 4. Definition of Done
- `npm run verify` przechodzi.
- Testy: tagi, parsery GitHuba, notatki, agregacja i macierz na tymczasowym repo, brak `\r` w przygotowanym poleceniu.
- Ręcznie: projekt na Vercelu pokazuje produkcję i preview; projekt lokalny bez GitHuba pokazuje tagi i notatki orkiestratora bez błędów.
Sprawdzone ręcznie przez Claude (2026-12-17): `party-games` z włączonym GitHubem pokazuje produkcję (w tym środowiska Vercela),
historię, „Roll back…” i tabelę gałęzi; `2o-git-demo` bez GitHuba i Party Games bez GitHuba działają bez błędów i pokazują notatki planów.
Zostało: preview na Vercelu (w repo nie ma teraz wdrożeń preview).

## 5. Open Questions
- (none)
