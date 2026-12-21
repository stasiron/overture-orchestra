# Task: 2O etap 8 — zaufanie Antigravity jednym pytaniem, drzewko w mini‑Git, filtr Checks, tokeny według modeli
Status: COMPLETED
Target Branch: feat/2o-polish (od `main` po wydaniu 0.7.0, inaczej od `feat/2o-checks-visuals`)
Plan dla 2O: `.tasks/polish.plan.json`

## 1. Objective & Scope
- **Antigravity bez ciągłych pytań o zaufanie:** 2O pyta raz na projekt („Trust step folders of <project> in Antigravity?”).
  Po „Trust” każda sesja `agy` kroku tego projektu dostaje folder swojego worktree w `trustedWorkspaces` przez `--settings`
  (tylko na tę sesję, nic nie zapisuje się w plikach agy). Przełącznik w Settings → Projects.
- **Mini‑Git: przełącznik Graph / Tree.** Graph to obecne kółka. Tree to małe drzewko: gałęzie pod swoją bazą, linie `├─` `└─`,
  kropka stanu, krótka nazwa (dla gałęzi kroków `slug/step-N`). Wybór zapamiętany.
- **Checks: kolejność i filtr.** „Newest first / Oldest first” (od ostatniego oddanego etapu albo od najstarszego) oraz „Open only / All”.
  Wybór zapamiętany.
- **History: tabela tokenów według modeli.** Model, wysłane, odebrane, razem, udział, liczba rozmów — dla wybranego zakresu
  i „This project / All projects”. Wiersze modelu lokalnego pojawią się same, gdy etap 6 zacznie zapisywać jego tokeny.
- Poza zakresem: zmiany w plikach Antigravity (`~/.gemini/...`), flaga `--dangerously-skip-permissions`, model lokalny (etap 6).

## 1a. Decyzje człowieka (2026-12-21)
1. Antigravity: „jedno pytanie i już nie pyta”, jak w Claude. Zaufanie tylko dla worktree kroków, które 2O sam utworzył z projektu człowieka.
2. Mini‑Git: graficzny zostaje domyślny; drzewko jako druga opcja.

## 1b. Fakty (sprawdzone 2026-12-21)
- `agy` zapisuje zaufane foldery w `~/.gemini/antigravity-cli/settings.json` (`trustedWorkspaces`), po dokładnej ścieżce: każdy
  nowy worktree kroku = nowe pytanie (na tym komputerze lista ma 11 worktree 2O).
- Oficjalnie (antigravity.google/docs/cli/reference): `--settings` przyjmuje plik JSON lub JSON w linii i „Override `settings.json`
  keys for this session only (never saved to disk)”. Dokumentacja **nie** mówi, czy `trustedWorkspaces` z `--settings` wyłącza pytanie
  — zgłoszenia innych projektów (np. github.com/mgh3326/panewire/pull/333, github.com/gyson/bbflow/pull/122) robią właśnie to.
  Dlatego pierwszy test ręczny etapu sprawdza to na prawdziwym `agy`; jeśli nie działa — zostaje pytanie agy, nic się nie psuje.
- Zgłoszenie społeczności: JSON w linii z backslashami potrafi zepsuć start `agy` → używać pliku, nie JSON w linii.
- 2O już podaje `agy` plik `--settings` z linią statusu: `usage/cli.rs::agy_settings_json`, wybór pliku w `launch/mod.rs::add_status_line`.
- Start kroku z frontu: jedno miejsce, `plansStore.run(step, overrideLimit)` (`stores/plans.svelte.ts`).
- Limit 150 linii: `GitMini.svelte` 144, `GitMiniRow.svelte` 150, `ChecksView.svelte` 149, `TokensPanel.svelte` 148, `logic/tokens.ts` 140
  — nowe rzeczy w nowych plikach.

## 2. Architecture & Data Contracts
**Konfiguracja** (`config/model.rs`, `#[serde(default)]`, bez zmiany wersji):
```rust
pub struct Project { ..., #[serde(default)] pub trust_agy_worktrees: Option<bool> } // None = jeszcze nie pytano
pub struct UiConfig { ..., #[serde(default = "graph")] pub git_mini_view: String,     // "graph" | "tree"
                           #[serde(default = "newest")] pub checks_order: String,     // "newest" | "oldest"
                           #[serde(default)] pub checks_open_only: bool }
```
**Zaufanie agy** (`usage/agy_trust.rs`, bez `AppHandle`):
- `session_settings_json(status_line_json: &str, cwd: &Path) -> String` — ten sam obiekt co dziś + `"trustedWorkspaces": [cwd]`
  (ścieżka z backslashami, jak zapisuje agy).
- `write_session_settings(dir, session_id, json) -> Result<PathBuf, ..>` → `<app_local_data_dir>/agy-settings/<session_id>.json`;
  `prune(dir, keep_ids)` przy starcie usuwa pliki sesji, których już nie ma.
- `launch`: sesja dostawcy Antigravity, której `cwd` leży w katalogu worktree 2O, a projekt ma `trust_agy_worktrees == Some(true)`
  → `--settings <plik sesji>`; w pozostałych przypadkach bez zmian (wspólny `agy-settings.json`).
**Front:** `TrustAgyDialog.svelte` + `trust-agy.svelte.ts` (stan: otwarte dla projektu, obietnica odpowiedzi); `plansStore.run`
przed startem kroku z agentem Antigravity w projekcie z `trustAgyWorktrees === null` otwiera okno: „Antigravity asks to trust
every new step folder. Trust the step folders of <project> for sessions started by 2O?” — „Trust” / „Keep asking” (zapis do projektu).
**Mini‑Git Tree** (`logic/gitMiniTree.ts`): `miniTree(snaps): TreeRow[]`,
`TreeRow { key, depth, last: boolean, name, state: MiniState, title }`; korzeń = gałąź domyślna repo; dzieci według `BranchInfo.base`;
gałęzie bez bazy pod korzeniem; najwyżej 14 wierszy (+N).
**Checks** (`logic/checksOrder.ts`): `orderPlanChecks(plans, order, openOnly)` — plany według `modifiedMs`, grupy w planie według
kolejności wystąpienia (odwrócone dla „newest”); „Open only” chowa odhaczone (ważne odhaczenia).
**Tokeny według modeli** (`logic/tokensByModel.ts`): `byModel(stats, agents): ModelRow[]`,
`ModelRow { model, label, input, output, total, share, conversations }`; model z rekordu, a bez niego z profilu `agentId`.

## 3. Atomic Implementation Steps
- [x] **Step 1:** Pola konfiguracji etapu 8 + testy; typy TS. — `src-tauri/src/config/{model.rs, validate_tests.rs}`, `src/lib/types.ts`
- [x] **Step 2:** `usage/agy_trust.rs` + testy; plik sesji w `launch` dla worktree projektu z zaufaniem; sprzątanie przy starcie. — `src-tauri/src/usage/{agy_trust.rs, agy_trust_tests.rs, mod.rs}`, `src-tauri/src/launch/mod.rs`, `src-tauri/src/lib.rs`
- [x] **Step 3:** Okno „Trust step folders” przy pierwszym kroku Gemini w projekcie + przełącznik w Settings → Projects. — `src/lib/components/board/{TrustAgyDialog.svelte, trust-agy.svelte.ts}`, `src/lib/stores/plans.svelte.ts`, `src/lib/components/settings/ProjectSettings.svelte`, `src/lib/components/layout/AppShell.svelte`
- [x] **Step 4:** `miniTree` + testy. — `src/lib/logic/{gitMiniTree.ts, gitMiniTree.test.ts}`
- [x] **Step 5:** Widok Tree i przełącznik Graph/Tree w nagłówku mini‑Git. — `src/lib/components/layout/{GitMini.svelte, GitMiniHeader.svelte, GitMiniTree.svelte}`
- [x] **Step 6:** Kolejność i filtr Checks: logika + test, pasek narzędzi. — `src/lib/logic/{checksOrder.ts, checksOrder.test.ts}`, `src/lib/components/checks/{ChecksView.svelte, ChecksToolbar.svelte}`
- [x] **Step 7:** Tabela tokenów według modeli w History: logika + test, komponent. — `src/lib/logic/{tokensByModel.ts, tokensByModel.test.ts}`, `src/lib/components/history/{ModelTokensTable.svelte, HistoryView.svelte}`
- [x] **Step 8:** Słowniczek (Graph/Tree, Trust step folders, Newest first/Open only, tabela modeli; migracja instrukcji), AGENTS.md, przegląd `checks` planu, odhaczenie kroków. — `src-tauri/resources/orchestrator-default.md` (+ archiwum następnej wersji), `src-tauri/src/config/migrate.rs`, `AGENTS.md`, `.tasks/{polish.plan.json, TODO-2o-10-polish.md, ROADMAP.md}`

## 4. Definition of Done
- `npm run verify` przechodzi; żaden plik ponad 150 linii.
- Ręcznie (są w `checks` planu, grupa „Stage 8”):
  - Antigravity: pierwszy krok Gemini w projekcie → okno 2O → „Trust” → `agy` startuje **bez** pytania o zaufanie; kolejny krok
    (nowy worktree) też bez pytania; „Keep asking” → agy pyta jak dziś; `~/.gemini/antigravity-cli/settings.json` się nie zmienia.
  - Mini‑Git: przełącznik zmienia kółka na drzewko i z powrotem; wybór przetrwa restart; konflikt czerwony w obu widokach.
  - Checks: „Oldest first” pokazuje Stage 1b na górze, „Newest first” etap 7; „Open only” chowa odhaczone.
  - History: tabela modeli zgadza się z sumą w panelu tokenów; „All projects” zmienia liczby.

## 5. Open Questions
- Czy `trustedWorkspaces` z `--settings` wyłącza pytanie `agy` (patrz 1b). Jeśli nie: zgłosić to w notatce kroku 2 i zostawić
  przełącznik ukryty, zamiast obchodzić pytanie inaczej.
