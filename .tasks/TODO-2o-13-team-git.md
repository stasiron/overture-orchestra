# Task: 2O etap 10 — projekt z ukrytym AI, gałęzie kolegów, przyciski Gita, ekran Skills
Status: COMPLETED (testy ręczne z `checks` planu czekają na człowieka)
Target Branch: feat/2o-team-git (od `feat/2o-skills-map`; gałąź z tym plikiem musi istnieć PRZED startem pierwszego kroku)
Plan dla 2O: `.tasks/team-git.plan.json`

## 1. Objective & Scope
2O ma nadzorować także projekty, w których kod piszą ludzie, a nie agenci. Przykład: projekt na studia, gdzie AI nie może kodować.
- **Ukryte AI w projekcie:** przełącznik w ustawieniach projektu. Znikają elementy agentów, zostają Git, Map, Checks, Deployments i zwykły terminal.
- **Gałęzie z serwera:** kto, co i w których plikach zmienił, bez przełączania się na gałąź. 2O samo robi `git fetch`, gdy projekt jest otwarty.
- **Przyciski Gita** w zakładce Git. Komenda działa w widocznym terminalu pod listą gałęzi.
- **Tryb nauki Gita:** stały, sprawdzony opis każdej komendy przed jej uruchomieniem.
- **Ekran „Skills”** w lewym menu, z polecanymi na górze.

Poza zakresem (kolejne etapy, nie budować teraz):
- Etap 11: zakładka „People”, „co nowego od ostatniej wizyty”, ostrzeżenia o tych samych plikach, wyjaśnienia Gemmy (wynik komendy,
  kod kolegów, streszczenia gałęzi zdalnych), pytanie „lokalna czy wspólna” o pliki mapy, ręczne Checks.
- Etap 12: pełna obsługa Pull Requestów.
- Nigdy: `push --force`, `reset --hard`, `clean`, `branch -D`, `rebase`, zapisywanie haseł i tokenów.

## 1a. Decyzje człowieka (2026-12-22)
1. AI jest tylko **ukryte**, nie zablokowane; człowiek może je odkryć w ustawieniach projektu. Backend nie odmawia startu agenta.
2. Mapa kodu zostaje widoczna mimo ukrytego AI, razem z „Build map” i „Update map”, które uruchamiają agenta.
3. Komendy Gita działają w **widocznym terminalu**, uruchamiane kliknięciem.
4. Opisy komend są stałe i wbudowane. Model lokalny będzie tłumaczył tylko wynik (etap 11).
5. Fetch działa sam, gdy projekt jest otwarty; w ustawieniach projektu można przejść na „tylko po kliknięciu”.
6. Skille mają osobny ekran w lewym menu, a Understand Anything jest pierwszą sugestią.

Przyjęte domyślnie (człowiek może zmienić): opisy po angielsku, jak całe UI; tryb nauki domyślnie włączony; fetch co 5 minut.

## 1b. Fakty (sprawdzone 2026-12-22 w kodzie)
- `git/branches.rs` czyta tylko `refs/heads`, `git/graph.rs` tylko `--branches`. Nic w 2O nie robi `fetch`.
- `git_branch_commits` i `git_branch_diff` przyjmą też pełną nazwę zdalną (`refs/remotes/origin/x`): `check_branch` odrzuca tylko pustą i `-…`.
- `run_git` obcina białe znaki z wyniku. Do `status --porcelain -z` potrzebny jest `run_git_status`.
- `localStore.runInTerminal` otwiera **nowy** terminal przy każdym kliknięciu i przełącza widok na Terminals. Przyciski Gita go nie używają.
- Sesja startuje zawsze w folderze projektu (`launch/plan.rs`) i **wymaga istniejącego projektu**, więc clone potrzebuje folderu i projektu wcześniej.
- `TerminalWorkspace` jest zawsze zamontowany. Ten sam terminal w dwóch miejscach naraz walczyłby o rozmiar, więc może być pokazany tylko w jednym.
- Terminale to Windows PowerShell 5.1: brak `&&`, a `"` wewnątrz argumentu psuje przekazanie go do programu.
- `Project { … }` jest tworzony w 13 plikach Rust (lista w kroku 1) i w testach TS.
- Blisko limitu 150 linii: `GeneralSettings.svelte` 149, `store.rs` 147, `validate_tests.rs` 148, `plans.svelte.ts` 147, `types.ts` 146,
  `LauncherForm.svelte` 147, `BranchRow.svelte` 147, `sessions.svelte.ts` 144, `git.svelte.ts` 139, `QuickStart.svelte` 139.

## 2. Architecture & Data Contracts
**Konfiguracja** (`#[serde(default)]`, bez zmiany wersji):
```rust
pub struct Project { ..., #[serde(default)] pub hide_ai: bool, #[serde(default = "yes")] pub auto_fetch: bool }
pub struct UiConfig { ..., #[serde(default = "yes")] pub git_lessons: bool }
```
TS: `hideAi`, `autoFetch`, `gitLessons`.

**Gałęzie zdalne** (`git/remote.rs`, `git/fetch.rs`, `git/file_diff.rs`; komendy w `commands/git_remote.rs`; TS `api/gitRemote.ts`, `types-git-remote.ts`):
```rust
pub struct RemoteBranch { ref_name: String /* refs/remotes/origin/x */, remote: String, name: String /* x */, head: String,
    last_commit: CommitInfo, local: Option<String>, ahead_base: u32, behind_base: u32, merged: bool }
pub struct RemoteOverview { base: Option<String> /* pełny ref domyślnej gałęzi serwera */, branches: Vec<RemoteBranch>,
    last_fetch_ms: Option<u64> /* czas pliku FETCH_HEAD */ }
pub struct FileDiff { text: String, truncated: bool }
git_remote_overview(project_id, repo) -> RemoteOverview
git_fetch(project_id, repo) -> ()
git_file_diff(project_id, repo, branch, base, path) -> FileDiff
git_graph(project_id, repo, include_remote: Option<bool>) -> Vec<GraphCommit>
```
- `for-each-ref refs/remotes`, symboliczne `origin/HEAD` pominięte. `local`: lokalna gałąź, której upstream to ten ref, a gdy brak, gałąź o tej samej nazwie.
- `base`: `refs/remotes/origin/HEAD`, a gdy go nie ma, `origin/main`, potem `origin/master`. Repo bez serwera daje pustą listę, bez błędu.
- `git_fetch`: `git fetch --prune --no-recurse-submodules --quiet`, `GIT_TERMINAL_PROMPT=0`, `GCM_INTERACTIVE=never`, stdin pusty, bez okna konsoli,
  zabity po 60 s. Tylko aktualizuje `refs/remotes`; nigdy nie zmienia plików ani gałęzi. Nie pyta o hasło, tylko zwraca błąd.
- `git_file_diff`: `git diff --no-ext-diff --no-textconv --no-color <base>...<branch> -- <path>`; obcięte po 2000 linii lub 200 KB. Plik binarny: tekst Gita.
- `GraphCommit` dostaje `remote_refs: Vec<String>` (`origin/x`); `refs` nadal ma tylko lokalne. Bez `include_remote` wynik jak dziś (mini‑Git bez zmian).

**Stan pracy i clone** (`git/status.rs`, `git/clone_target.rs`; komendy w `commands/git_work.rs`; TS `api/gitWork.ts`, `types-git-work.ts`):
```rust
pub struct ChangedFile { path: String, old_path: Option<String>, staged: Option<char>, unstaged: Option<char>, untracked: bool, conflicted: bool }
pub struct WorkStatus { branch: Option<String>, upstream: Option<String>, ahead: u32, behind: u32, files: Vec<ChangedFile>,
    merging: bool, stashes: u32, head_is_merge: bool, head_has_parent: bool, remotes: Vec<String> }
git_work_status(project_id, repo) -> WorkStatus
project_clone_target(parent: String, name: String) -> Project
```
- `git --no-optional-locks status --porcelain=v2 --branch -z` przez `run_git_status`. `branch: None` = detached HEAD.
- `project_clone_target` tworzy **pusty** folder `<parent>/<name>` i dodaje projekt. Istniejący niepusty folder = błąd. `name`: litery, cyfry, `. _ -`,
  bez `..`, bez nazw zarezerwowanych Windows. Gdy dodanie projektu się nie uda, usuwa tylko folder, który sam przed chwilą utworzył (`remove_dir`, nie rekurencyjnie).

**Komendy Gita** (`logic/gitQuote.ts`, `logic/gitCommands.ts`, `logic/gitLessons.ts`; czyste funkcje, bez Svelte i Tauri):
```ts
type GitAction = "fetch"|"pull"|"pullMerge"|"push"|"stage"|"stageAll"|"unstage"|"commit"|"stash"|"stashPop"|"newBranch"|"switch"
  |"checkoutRemote"|"mergeBase"|"abortMerge"|"undoCommit"|"revert"|"discard"|"clone";
type GitCommand = { ok: true; action: GitAction; command: string } | { ok: false; error: string };
interface GitLesson { title: string; what: string; changes: string; undo: string; risk: "safe" | "changes" | "danger" }
gitCommand(action, input, repo): GitCommand      // repo "" = projekt, inaczej `git -C 'sub/path' …`
gitLesson(action): GitLesson
```
| Akcja | Komenda | Ryzyko |
|---|---|---|
| fetch | `git fetch --prune` | safe |
| pull / pullMerge | `git pull --ff-only` / `git pull --no-rebase --no-edit` | changes |
| push | `git push`; bez upstream `git push -u 'origin' '<gałąź>'` | changes |
| stage / stageAll / unstage | `git add -- '<plik>'…` / `git add -A` / `git restore --staged -- '<plik>'…` | safe |
| commit | `git commit -m '<temat>'` i drugie `-m '<opis>'`, gdy jest | changes |
| stash / stashPop | `git stash push -u -m '<opis>'` / `git stash pop` | changes |
| newBranch / switch | `git switch -c '<nazwa>'` / `git switch '<nazwa>'` | changes |
| checkoutRemote | `git switch --track 'origin/x'`; gdy jest lokalna: `git switch 'x'` | changes |
| mergeBase / abortMerge | `git merge --no-edit 'origin/main'` / `git merge --abort` | changes / danger |
| undoCommit | `git reset --soft HEAD~1` | danger |
| revert | `git revert --no-edit <hash>` | changes |
| discard | `git restore -- '<plik>'…` | danger |
| clone | `git clone '<adres>' .` | changes |

**Bezpieczeństwo:** nazwy gałęzi i plików pochodzą od innych ludzi, a Git pozwala na nazwy takie jak `x';calc;'`. Każda wartość przechodzi przez ścisłą
listę dozwolonych znaków i dopiero potem jest ujęta w `'…'`. Wzór: `logic/skillCommands.ts`. Odrzucone wartości dają `ok: false` i czytelny błąd, nigdy „poprawioną” komendę.
- Gałąź: `\p{L}\p{N}` oraz `. _ / @ + # -`, pierwszy znak to litera, cyfra lub `_`, bez `..` i `@{`.
- Plik: jak `FOLDER` w `skillCommands.ts`, ale względny, bez `..` jako segmentu. `[`, `]`, `*`, `?` lub `:` na początku: `git --literal-pathspecs …`.
  Najwyżej 50 plików i 6000 znaków w komendzie, inaczej błąd „Select fewer files or use Stage all”.
- Opis commita: `'` podwojony; odrzucone `"`, `‘ ’ ‚ ‛ “ ” „`, znaki sterujące i `\` na końcu. Nowa linia dzieli temat i opis (w opisie zamienia się w spację).
- Adres clone: `https://host/…` albo `git@host:ścieżka`. Odrzucone adresy z loginem lub hasłem przed `@` w https, `ext::`, `file:`, zaczynające się od `-`.
- Hash: 7–64 znaki szesnastkowe.

**Terminal Gita** (`logic/gitTerminal.ts`, `stores/gitTerminal.svelte.ts`, `components/git/GitTerminal.svelte`):
```ts
promptFolder(output: string): string | null;   // folder z ostatniej, pustej linii "PS C:\x>"; null, gdy coś działa lub jest wpisany tekst
gitTerminalStore.run(project: Project, command: string): Promise<boolean>;
gitTerminalStore.sessionOf(projectId: string): SessionInfo | undefined;
gitTerminalStore.onIdle(cb): () => void;       // sesja przeszła z running do waiting: odśwież Git
```
- Jedna sesja PowerShell na projekt, pokazana w zakładce Git i **niewidoczna** w Terminals (zbiór `docked` w `sessionsStore`). Przycisk „Move to Terminals” ją oddokowuje.
- Komenda trafia do istniejącej sesji tylko, gdy `promptFolder` = folder projektu. Coś działa: `false` i „A command is still running in the Git terminal”.
  Inny folder (człowiek zrobił `cd`) albo zamknięta sesja: nowa sesja. Nigdy nie wpisujemy do pytania o hasło.

**Zasady przycisków** (`logic/gitActions.ts`): `actionState(action, status, sessions, repoPath) → { enabled, reason }`.
- `undoCommit` tylko dla commita, którego nie ma na serwerze (`ahead > 0` albo brak upstream), z rodzicem i niebędącego scaleniem. `revert` nie dla scaleń.
- Zmiana gałęzi, scalanie, cofanie i discard są wyłączone, gdy **agent** pracuje (`running`) w tym samym folderze: „An agent is working in this folder”.
- `pull` przy `ahead > 0 && behind > 0` proponuje „Pull and merge”.
- `danger` zawsze pyta o potwierdzenie, także przy wyłączonym trybie nauki.

**Ukryte AI** (`logic/projectAi.ts`): `projectTabs(hideAi)`, `visibleAgents(project, agents, allowAgents)`, `defaultView(hideAi)`.
Ukryte: Board, History, przycisk Orchestrator, agenci w QuickStart i Launcherze, „Fix in terminal…”, plany projektu w Now.
Zostają: Terminals, Git, Map, Checks, Deployments. Launcher otwarty z Map ma `allowAgents: true`. Działające sesje agentów nie są zamykane ani chowane.

**Skills** (`MainView` + `"skills"`): `configStore.openSkills()`; zakładka „Skills” znika z Settings. „Recommended” z `agent-plugins.json`.

**Nowe zależności:** brak.

## 3. Atomic Implementation Steps
- [x] **Krok 1:** pola `hideAi`, `autoFetch`, `gitLessons` — `config/model.rs`, `config/ui.rs`, `types.ts`
- [x] **Krok 2:** gałęzie zdalne, fetch, podgląd zmian pliku, graf z serwerem (Rust + API)
- [x] **Krok 3:** stan pracy i przygotowanie clone (Rust + API) — po 2
- [x] **Krok 4:** komendy Gita, cytowanie i stałe opisy (logika TS)
- [x] **Krok 5:** terminal Gita dokowany w zakładce Git
- [x] **Krok 6:** ekran Skills w lewym menu — po 1
- [x] **Krok 7:** ukrywanie AI w projekcie — po 1, 5, 6
- [x] **Krok 8:** przyciski Gita i okno nauki — po 1, 3, 4, 5
- [x] **Krok 9:** clone projektu z adresu — po 6, 8
- [x] **Krok 10:** zmienione pliki, commit, stash i cofanie — po 9
- [x] **Krok 11:** gałęzie kolegów w zakładce Git i automatyczny fetch — po 2, 7, 10
- [x] **Krok 12:** słowniczek, README, ROADMAP i zamknięcie planu — po 7, 11

Pełne polecenia, pliki i komendy *Verify* są w `.tasks/team-git.plan.json`.

## 4. Definition of Done
- `npm run verify` przechodzi; żaden plik nie ma więcej niż 150 linii.
- Testy obejmują: nazwę gałęzi `x';calc;'`, plik ze spacją i polskimi znakami, `"` w opisie commita, adres clone z hasłem, repo bez serwera, repo bez commitów,
  detached HEAD, konflikt scalania, starą konfigurację bez nowych pól, sesję po `cd` i sesję z działającą komendą.
- Testy Rust używają własnych repozytoriów w folderze tymczasowym (serwer = lokalne `git init --bare`), bez internetu.
- Testy ręczne z `checks` w planie przeszły.

## 5. Open Questions
- (none)
