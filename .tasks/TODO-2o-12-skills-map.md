# Task: 2O etap 9 — włączniki modeli i poziomów, graf w mini‑Git, menedżer skilli, mapa kodu
Status: COMPLETED
Target Branch: feat/2o-skills-map (od `feat/2o-polish`; gałąź musi istnieć PRZED startem pierwszego kroku)
Plan dla 2O: `.tasks/skills-map.plan.json`

## 1. Objective & Scope
- **Włącznik każdego modelu i każdego poziomu myślenia** (Settings → Agents). Wyłączony model znika z Launchera, wyboru
  orkiestratora i instrukcji; wyłączony poziom znika z list poziomów. Start i kontrola planu odmawiają ich użycia.
- **Mini‑Git „Graph” = graf commitów** jak w zakładce Git (kolorowe linie gałęzi, puste kółka scaleń), bez tekstu.
  Zastępuje rzędy kółek kroków. „Tree” bez zmian.
- **Menedżer skilli** (Settings → Skills): lista skilli z informacją, który dostawca je widzi; instalacja z repo u wszystkich
  włączonych dostawców; „Copy to all”; aktualizacja i usuwanie; gotowa lista wtyczek (na start Understand‑Anything).
- **Mapa kodu** (zakładka projektu „Map”): graf Understand‑Anything oglądany wewnątrz 2O.
- Poza zakresem: własne pobieranie skilli przez 2O, edytor skilli, własny generator grafu, Understand Anything Cloud
  (`/understand-publish` wysyła graf na zewnątrz).

## 1a. Decyzje człowieka (2026-12-21)
1. Skille: **Skills CLI + wtyczki**. Zwykłe skille przez `npx skills`, pakiety z podagentami i hookami przez
   `claude plugin install` i `agy plugin install`. Każda komenda w widocznym terminalu, uruchomiona kliknięciem.
2. Mini‑Git „Graph” ma wyglądać jak graf z zakładki Git (zrzut człowieka).

Przyjęte domyślnie (człowiek może zmienić): mapa otwiera się w zakładce 2O, z przyciskiem „Open in browser”;
opisy w mini‑Git tylko w dymkach.

## 1b. Fakty (sprawdzone 2026-12-21)
**Foldery skilli**
- `agy` CLI (antigravity.google/docs/skills): `~/.gemini/config/skills/` (pierwszeństwo), `~/.agents/skills/`,
  `~/.gemini/antigravity-cli/skills/`, `~/.gemini/skills/`; w repo `.agents/skills/` (stare `.agent/skills` nadal działa).
  Strona nie mówi, czy dowiązania są obsługiwane.
- Codex (developers.openai.com/codex/skills): `~/.agents/skills` i `.agents/skills` w repo.
- Claude: `~/.claude/skills` i `.claude/skills` w repo. Na tym komputerze są tam dowiązania do `~/.agents/skills`.
- Luka w 2O: `skills/mod.rs::skill_dirs` nie zna `.agents/skills` ani `~/.gemini/antigravity-cli/skills`, a dla Codex zwraca pustą listę.

**Skills CLI** (github.com/vercel-labs/skills, MIT, `docs/commands.md`, `docs/agents.md`), wymaga Node ≥ 22.20 (tu 24.15)
- `npx skills add <źródło> -g -a <agent>`; agenci: `claude-code`, `antigravity-cli`, `codex`. Źródło: `owner/repo`, URL, ścieżka lokalna.
- `npx skills update <nazwa> -g`, `npx skills remove <nazwa> -g`. Bez `-y` pyta w terminalu i pokazuje ostrzeżenia z audytu skills.sh.
- Domyślnie jedna kopia w `~/.agents/skills` i dowiązania u agentów. Rejestr: `~/.agents/.skill-lock.json`
  (tu `version` 3; wpisy mają `source` i `sourceType`).
- Wysyła anonimową telemetrię; `DISABLE_TELEMETRY=1` wyłącza **też audyt bezpieczeństwa**, więc 2O tego nie ustawia.

**Understand‑Anything** (github.com/KnowifyLab/Understand-Anything, MIT)
- `/understand` w agencie buduje graf w `.ua/knowledge-graph.json` (starsze projekty: `.understand-anything/`, ma pierwszeństwo).
  Pierwsza analiza zużywa dużo tokenów, kolejne tylko zmienione pliki. Języki opisów: en, zh, zh-TW, ja, ko, ru, vi (**bez polskiego**).
- Model: podagenci (do 5 naraz) dziedziczą model sesji (zgłoszenia #314, #212, #46 w repo wtyczki: na Opusie limit znika szybko,
  współtwórca radzi unikać Opusa i używa Sonneta). „Build map” ma więc domyślnie wybierać `claude-sonnet`, poziom `medium`.
- To wtyczka z podagentami i hookami (`SessionStart`, `PostToolUse` na Bash). Hooki działają w każdej sesji Claude, także w krokach
  2O; raz dziennie sprawdza nową wersję na GitHubie (`UA_NO_UPDATE_CHECK=1` to wyłącza).
- Instalacja: `claude plugin install understand-anything --marketplace KnowifyLab/Understand-Anything` (flaga jest w Claude Code 2.1.354)
  oraz `agy plugin install https://github.com/KnowifyLab/Understand-Anything/tree/main/understand-anything-plugin`.
- Podgląd bez AI: `npx --yes <understand-anything-viewer.tgz z wydania> <projekt> --port <n> --no-open`. Tylko odczyt, tylko
  `127.0.0.1`, dane za `?token=`; token można podać w `UNDERSTAND_ACCESS_TOKEN`. Nie wysyła `X-Frame-Options`, więc da się osadzić
  w `<iframe>` (z kodu `viewer.mjs`; w 2O jeszcze niesprawdzone).
- Najnowsze wydanie z plikiem podglądu: **v2.10.6** (`package.json` na `main` ma już 2.10.8, bez wydania).

**Kod 2O**
- Blisko limitu 150 linii: `lib.rs` 148, `validate.rs` 145, `validate_tests.rs` 148, `plans.svelte.ts` 147, `types.ts` 142, `plan/checks.rs` 140.
- Terminal z komendą po kliknięciu już jest: `localStore.runInTerminal(command)` (`stores/local.svelte.ts`).
- Układ grafu gotowy: `logic/graphLayout.ts` (`layoutGraph`, `edgePath`), dane `api/git.ts::gitGraph`.

## 2. Architecture & Data Contracts
**Włączniki** (`#[serde(default)]`, bez zmiany wersji konfiguracji):
```rust
pub struct AgentProfile { ..., #[serde(default = "yes")] pub enabled: bool,
                               #[serde(default)] pub disabled_efforts: Vec<String> }
impl AgentProfile { pub fn active_efforts(&self) -> Vec<String>; pub fn active_default(&self) -> Option<String>; }
```
- `AgentProfile` ma dziś `derive(Default)`: `enabled` musi domyślnie być `true` (ręczny `Default`, test).
- `active_default`: domyślny poziom, a gdy wyłączony, najbliższy włączony niższy, potem wyższy.
- `enabled_agents()` = dostawca włączony **i** `enabled`. Walidacja: co najmniej jeden włączony agent; agent z poziomami musi mieć co najmniej jeden włączony.
- `disabled_efforts` z nieznanym poziomem jest ignorowane. Orkiestrator na wyłączonym modelu lub poziomie = ostrzeżenie, jak dziś przy dostawcy.
- Instrukcja orkiestratora i `--check-plan` widzą tylko `active_efforts`. Błąd planu dotyczy tylko kroków **nieukończonych**:
  stare, skończone plany nie mogą zacząć świecić błędami.
- Teksty: `Agent "<label>" is turned off in Settings → Agents`, `Level "<e>" of <label> is turned off in Settings → Agents`.

**Mini‑Git** (`logic/miniCommitGraph.ts`):
```ts
interface MiniCommitGraph { width: number; height: number; paths: { d: string; color: number }[];
  dots: { x: number; y: number; color: number; merge: boolean; tip: boolean; refs: string[]; title: string }[] }
miniCommitGraph(commits: GraphCommit[], defaultHead?: string, rows = 16): MiniCommitGraph
```
`layoutGraph` na pierwszych `rows` commitach; puste pasy z lewej obcięte; te same `--lane-*` co w zakładce Git, więc gałąź ma w obu
miejscach ten sam kolor. Wiersz 20 px, pas 14 px; gdy pasów jest za dużo na panel (260 px), pas się zwęża. Repo jak w zakładce Git (`pickRepo`).

**Skille** (`skills/overview.rs`, komenda `skills_overview`, tylko odczyt):
```rust
pub struct SkillInfo { name, description, source: Option<String>, providers: Vec<Provider>, managed: bool, path: String }
```
`managed` = wpis w `~/.agents/.skill-lock.json`. Nieznana wersja lub uszkodzony plik = brak źródeł, bez błędu.
Komendy składa `logic/skillCommands.ts`: źródło przechodzi ścisły wzorzec (`owner/repo[@ref]`, `https://…`, istniejący folder z listy);
znaki `; & | \` $ " '` i nowe linie są odrzucane, bo tekst trafia do PowerShell. Agenci tylko z włączonych dostawców.
„Copy to all” podaje **tylko dostawców, którzy skilla nie mają**, żeby CLI nigdy nie zastąpiło folderu, z którego kopiuje.
Lista wtyczek: `src-tauri/resources/agent-plugins.json` (`id`, `name`, `description`, `homepage`, `install: { claude, antigravity }`, `notes`).

**Mapa** (`codemap/`, komendy `codemap_status`, `codemap_prepare`):
```rust
pub struct MapStatus { exists: bool, analyzed_at: Option<String>, commit: Option<String>, commits_behind: Option<u32> }
pub struct MapViewer { command: String, url: String }  // wolny port z 127.0.0.1:0, token uuid v4
```
Front uruchamia `command` w terminalu 2O, czeka aż port odpowie (`fetch` z `no-cors`, najwyżej 60 s), potem
`<iframe sandbox="allow-scripts allow-same-origin" src={url}>`. Wersja podglądu przypięta w jednej stałej (v2.10.6).
2O nie tworzy ani nie commituje `.ua/`; robi to agent.

## 3. Atomic Implementation Steps
- [x] **Step 1:** Wydzielić `setup` z `lib.rs` do `app_setup.rs` (bez zmiany zachowania), żeby było miejsce na nowe komendy. — `src-tauri/src/{lib.rs, app_setup.rs}`
- [x] **Step 2:** Pola `enabled`, `disabled_efforts`, `active_efforts`, `active_default`, walidacja, typy TS. — `src-tauri/src/config/{model.rs, providers.rs, validate.rs, validate_agents.rs, agent_switch_tests.rs}`, `src/lib/types.ts`
- [x] **Step 3:** Egzekwowanie: start, orkiestrator, instrukcja, kontrola planu, przywracanie sesji. — `src-tauri/src/launch/plan.rs`, `src-tauri/src/plan/{checks.rs, instructions.rs, orchestrator.rs, orchestrator_args.rs, check_cli.rs}`, `src-tauri/src/commands/plans.rs`, `src-tauri/src/restore/start.rs`
- [x] **Step 4:** Włączniki w Settings → Agents; listy poziomów w Launcherze i u orkiestratora tylko z włączonymi. — `src/lib/logic/{agents.ts, agents.test.ts}`, `src/lib/components/settings/{AgentRow.svelte, AgentSwitches.svelte, OrchestratorSettings.svelte}`, `src/lib/components/board/OrchestratorPick.svelte`, `src/lib/components/workspace/LauncherAgents.svelte`
- [x] **Step 5:** `miniCommitGraph` + testy. — `src/lib/logic/{miniCommitGraph.ts, miniCommitGraph.test.ts}`
- [x] **Step 6:** Graf w mini‑Git zamiast rzędów kółek; usunąć nieużywane `GitMiniRow`, `GitMiniNode`. — `src/lib/components/layout/{GitMini.svelte, GitMiniGraph.svelte, GitMiniHeader.svelte, GitMiniRow.svelte, GitMiniNode.svelte}`, `src/lib/stores/branches.svelte.ts`, `src/lib/logic/{gitMini.ts, gitMini.test.ts}`
- [x] **Step 7:** Poprawne foldery skilli i `skills_overview`. — `src-tauri/src/skills/{mod.rs, overview.rs, lock.rs, tests.rs}`, `src-tauri/src/commands/{mod.rs, skills.rs}`, `src-tauri/src/lib.rs`, `src/lib/{types-skills.ts, api/skills.ts}`
- [x] **Step 8:** Komendy skilli i lista wtyczek + testy. — `src/lib/logic/{skillCommands.ts, skillCommands.test.ts}`, `src-tauri/resources/agent-plugins.json`
- [x] **Step 9:** Zakładka Settings → Skills. — `src/lib/components/settings/{SettingsView.svelte, SkillsSettings.svelte, SkillTable.svelte, PluginList.svelte}`, `src/lib/stores/skills.svelte.ts`
- [x] **Step 10:** Moduł `codemap` + testy. — `src-tauri/src/codemap/{mod.rs, status.rs, viewer.rs}`, `src-tauri/src/commands/{mod.rs, codemap.rs}`, `src-tauri/src/lib.rs`, `src/lib/{types-codemap.ts, api/codemap.ts}`
- [x] **Step 11:** Zakładka projektu „Map”. — `src/lib/components/map/{MapView.svelte, MapEmpty.svelte}`, `src/lib/stores/{codemap.svelte.ts, plans.svelte.ts}`, `src/lib/components/workspace/ProjectTabs.svelte`, `src/routes/+page.svelte`
- [x] **Step 12:** Słowniczek (migracja instrukcji), AGENTS.md (wyjątek dla skilli i mapy), ROADMAP, odhaczenie kroków. — `src-tauri/resources/orchestrator-default.md` (+ archiwum następnej wersji), `src-tauri/src/config/migrate.rs`, `AGENTS.md`, `.tasks/{TODO-2o-12-skills-map.md, ROADMAP.md, skills-map.plan.json}`

Fale: 1) 1, 2, 5, 8; 2) 3, 4, 6, 7; 3) 9, 10; 4) 11; 5) 12.

## 4. Definition of Done
- `npm run verify` przechodzi; żaden plik ponad 150 linii.
- Testy ręczne z pola `checks` planu (grupa „Stage 9”) odhaczone przez człowieka.

## 5. Open Questions
- Czy `npx skills add <folder lokalny>` u brakujących dostawców zostawia folder źródłowy nietknięty. Sprawdzić przed użyciem „Copy to all”
  na prawdziwych skillach (test ręczny s9-7 na skillu próbnym).
- Czy `agy` 1.6.1 czyta skille przez dowiązania. Nie blokuje: `~/.agents/skills` zawiera zwykłe foldery, dowiązania ma tylko Claude.
- Czy `<iframe>` z `127.0.0.1` działa w oknie Tauri na Windows. Jeśli nie: zostaje „Open in browser”.
