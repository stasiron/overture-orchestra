# Task: 2O etap 7 — testy ręczne w 2O (Checks), graficzny mini‑Git, czytelny słowniczek, tokeny w historii
Status: COMPLETED
Target Branch: feat/2o-checks-visuals (od `feat/2o-settings`)
Plan dla 2O: `.tasks/checks-visuals.plan.json`

## 1. Objective & Scope
- **Checks:** orkiestrator dopisuje do planu listę testów ręcznych (`checks`: co zrobić i czego oczekiwać). 2O pokazuje je
  w zakładce projektu „Checks” z polami do odhaczenia i notatką „co nie działa”. Odhaczenia 2O trzyma u siebie
  (`<app_local_data_dir>/checks.json`), nigdy w repozytorium.
- **Mini‑Git graficzny:** blok „Branches” nad limitami zamiast listy nazw rysuje plan jako rząd kółek (jedno kółko = jeden krok):
  kolor = stan, pulsowanie = agent pracuje, czerwony = konflikt, ✓ = scalony. Nazwy tylko w podpowiedzi (`title`).
  Pokazuje tylko to, co ważne, bez powtórzeń.
- **Słowniczek czytelny:** zamiast małego okna — panel z prawej strony na pełną wysokość (nie zasłania pracy), pojęcia w grupach,
  większa czcionka, wyszukiwarka, skrót F1. Przy kluczowych przyciskach mała ikonka „?” z opisem po najechaniu,
  kliknięcie otwiera panel na tym pojęciu.
- **Tokeny w History:** ile tokenów (wysłane / odebrane) zużyto na projekt łącznie i na które modele; przy „All projects”
  projekt × model. Wykres słupkowy, liczby w skrócie (1.2M).
- Poza zakresem: koszty w dolarach, tokeny z plików agentów (transkryptów nie czytamy, zasada z etapu 4), zapisywanie
  odhaczeń do repozytorium, model lokalny (etap 6).

## 1a. Decyzje człowieka (2026-12-20)
1. Testy ręczne żyją w 2O (zakładka Checks), źródłem jest pole `checks` w planie; do czasu zbudowania — `.tasks/MANUAL-CHECKS.md`.
2. Etap budują agenci przez 2O według `checks-visuals.plan.json`; człowiek klika Run i przegląda.
3. Mini‑Git ma być wizualny, nie słowny.

## 1b. Dopasowanie do kodu (po etapie 5)
- Plan: `plan/model.rs` ma `deny_unknown_fields` — pole `checks` trzeba dodać w modelu, zanim jakikolwiek plan go użyje.
- Tokeny: `usage::parse` już czyta `context_window.total_input_tokens/total_output_tokens` z linii statusu Claude
  (raport w `usage::store`, trzymany 7 dni). Historia (`history/tracker.rs`) już czyta ten raport po `conversation_id`.
  Linia statusu Claude podaje też `model.id` i `model.display_name` — dziś nieczytane.
- `agy`: linia statusu daje `agent_state` (`signals/mod.rs`); czy daje tokeny — sprawdzić w kroku 3 (jeśli nie: brak danych, nie zgadujemy).
- Mini‑Git: `logic/gitMini.ts` (`miniState`, `miniBranches`), `layout/GitMini.svelte`; kolory stanów w `src/app.css`
  (`--danger`, `--state-running`, `--state-merge`, `--state-done`).
- Słowniczek: `logic/glossary.ts` (parser sekcji „Słowniczek” z instrukcji w konfiguracji), `layout/GlossaryDialog.svelte`,
  stan `layout/glossary-dialog.svelte.ts`; migracja instrukcji: `config/migrate.rs` (`OLD_TEMPLATES`).
- Widoki projektu: `ProjectView` w `stores/plans.svelte.ts`, zakładki w `workspace/ProjectBar.svelte`, render w `src/routes/+page.svelte`.
- Limit 150 linii: `layout/RestoreBanner.svelte` ma już 150 — nie dokładać do niego.

## 2. Architecture & Data Contracts
**Plan (`plan/model.rs`), wersja zostaje 1:**
```rust
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CheckFile { pub id: String, pub text: String, #[serde(default)] pub expect: String,
                       #[serde(default)] pub group: String }
pub struct PlanFile { ..., #[serde(default)] pub checks: Vec<CheckFile> }
pub struct Plan { ..., pub checks: Vec<PlanCheck> }   // PlanCheck = te same pola, serde camelCase
```
Kontrola (`plan/checks.rs`): puste `id`/`text` = błąd, powtórzone `id` = błąd; plan `ready`/`in_progress` bez `checks` = ostrzeżenie
„No manual checks for the human”.

**Odhaczenia (`src-tauri/src/checks/`, bez `AppHandle`):** plik `<app_local_data_dir>/checks.json`, zapis atomowy.
```rust
pub struct CheckMark { pub done: bool, pub note: String, pub text: String, pub at_ms: u64 } // serde camelCase
// klucz: "<plan.id>|<check.id>"; text = treść testu w chwili odhaczenia
pub fn read_all(path) -> HashMap<String, CheckMark>;  pub fn mark(path, key, CheckMark) -> Result<(), CheckError>;
```
Komendy `commands/checks.rs`: `checks_marks() -> HashMap<String, CheckMark>`, `checks_mark(key, text, done, note)`.
Front: odhaczenie jest ważne tylko, gdy `mark.text === check.text` (zmieniony test = znowu do zrobienia, oznaczony „changed”).

**Tokeny:**
- `UsageReport { ..., #[serde(default)] model: Option<String> }` z `model.id` (zapas: `model.display_name`).
- `HistoryRecord { ..., #[serde(default)] input_tokens: Option<u64>, output_tokens: Option<u64>, model: Option<String> }` —
  wypełniane przy zdarzeniach `Waiting` i `Exited` z raportu linii statusu sesji (Claude czeka po każdej odpowiedzi, więc Quit
  traci najwyżej ostatnią odpowiedź).
- `history/tokens.rs`: `token_stats(records) -> Vec<TokenStats>`;
  `TokenStats { project_id, model: Option<String>, agent_id: Option<String>, input: u64, output: u64, conversations: u32 }`.
  Liczniki są narastające w rozmowie: klucz rozmowy = `conversation_id`, a bez niego `session_id`; z rozmowy bierzemy
  maksimum, potem sumujemy po (projekt, model). Brak modelu → front pokazuje model z profilu `agent_id`.
- Komenda `history_tokens(project_id: Option<String>, days: u32) -> Vec<TokenStats>` w `commands/history.rs`.

**Słowniczek — grupy:** w sekcji „Słowniczek” linia `Nazwa grupy:` (bez `- ` na początku) otwiera grupę; wpisy `- pojęcie — opis;`
jak dziś. Sekcja kończy się na pierwszej linii, która nie jest wpisem, grupą ani pustą linią.
`GlossaryEntry { term, description, group }`. Grupy: Plany i kroki · Gałęzie i scalanie · Stany · Terminale i sesje ·
Widoki i przyciski · Ustawienia.

**Mini‑Git (`logic/gitMini.ts`):**
```ts
type NodeState = "conflict" | "work" | "commits" | "merged" | "done" | "blocked" | "ready";
interface MiniNode { key: string; step?: number; state: NodeState; running: boolean; title: string } // title: pełna nazwa + stan
interface MiniRow { key: string; label: string; nodes: MiniNode[] }  // label: slug planu skrócony do 14 znaków, "other" dla reszty
interface MiniGraph { rows: MiniRow[]; counts: Partial<Record<NodeState, number>> }
miniGraph(snaps: RepoSnapshot[], plans: Plan[], sessions: SessionInfo[]): MiniGraph
```
Stan kroku: z gałęzi `2o/<slug>/step-N` (jak `miniState`), a bez gałęzi z planu (`done` → done, zależności gotowe → ready,
inaczej blocked). Wiersz „other”: gałęzie spoza planów, tylko z pracą lub commitami. Najwyżej 4 wiersze i 12 kółek na wiersz (+N).

## 3. Atomic Implementation Steps
- [x] **Step 1:** Pole `checks` w planie + kontrole + typy TS. — `src-tauri/src/plan/{model.rs, load.rs, checks.rs, checks_tests.rs}`, `src/lib/types-plans.ts`
  - *Agent:* claude-sonnet
  - *Depends on:* none
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml plan::`
- [x] **Step 2:** Moduł `checks` (odhaczenia w `checks.json`) + komendy + typy i API front. — `src-tauri/src/checks/{mod.rs, store.rs, store_tests.rs}`, `src-tauri/src/commands/{checks.rs, mod.rs}`, `src-tauri/src/lib.rs`, `src/lib/types-checks.ts`, `src/lib/api/checks.ts`
  - *Agent:* claude-sonnet
  - *Depends on:* 1, 3
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml checks::`
- [x] **Step 3:** Model w raporcie linii statusu, tokeny w rekordach historii, `history/tokens.rs`, komenda `history_tokens`. — `src-tauri/src/usage/{mod.rs, tests.rs}`, `src-tauri/src/history/{mod.rs, tracker.rs, tracker_tests.rs, tokens.rs, tokens_tests.rs}`, `src-tauri/src/commands/{history.rs, mod.rs}`, `src-tauri/src/lib.rs`
  - *Agent:* claude-opus
  - *Depends on:* none
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml usage:: && cargo test --manifest-path src-tauri/Cargo.toml history::`
- [x] **Step 4:** Zakładka „Checks”: logika (postęp, „changed”, grupy) + test, store, widok, licznik otwartych na zakładce. — `src/lib/logic/{checks.ts, checks.test.ts}`, `src/lib/stores/{checks.svelte.ts, plans.svelte.ts}`, `src/lib/components/checks/{ChecksView.svelte, CheckItem.svelte}`, `src/lib/components/workspace/ProjectBar.svelte`, `src/routes/+page.svelte`
  - *Agent:* gemini-neon
  - *Depends on:* 2
  - *Verify:* `npm run check && npm test && npm run build`
- [x] **Step 5:** Grupy w słowniczku (parser + test), instrukcja: grupy, pole `checks` w opisie planu, nowe pojęcia (Checks, tokeny); migracja v8. — `src/lib/logic/{glossary.ts, glossary.test.ts}`, `src-tauri/resources/{orchestrator-default.md, orchestrator-v8.md}`, `src-tauri/src/config/migrate.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* none
  - *Verify:* `npx vitest run src/lib/logic/glossary.test.ts && cargo test --manifest-path src-tauri/Cargo.toml config::`
- [x] **Step 6:** Panel słowniczka z prawej (grupy, większa czcionka, F1) + ikonki „?” (`Term`) przy Run anyway, Ready now, Close wave, Hide idle, Close merged, Limits left. — `src/lib/components/layout/{GlossaryDialog.svelte, glossary-dialog.svelte.ts, AppShell.svelte, Sidebar.svelte, LimitRings.svelte}`, `src/lib/components/ui/Term.svelte`, `src/lib/components/board/{TaskActions.svelte, ReadyBar.svelte, WaveBar.svelte, BoardView.svelte}`, `src/lib/components/workspace/TidyBar.svelte`
  - *Agent:* gemini-neon
  - *Depends on:* 5
  - *Verify:* `npm run check && npm test && npm run build`
- [x] **Step 7:** `miniGraph` (kroki planów jako kółka, stany, „running”, wiersz other, limity) + testy. — `src/lib/logic/{gitMini.ts, gitMini.test.ts}`
  - *Agent:* claude-sonnet
  - *Depends on:* none
  - *Verify:* `npx vitest run src/lib/logic/gitMini.test.ts`
- [x] **Step 8:** Graficzny mini‑Git (SVG/CSS): rząd kółek na plan, kolory ze zmiennych CSS, puls dla running, ✓ i ! jako ikony, liczniki stanów jako kolorowe kropki z liczbą; kliknięcie → Git. — `src/lib/components/layout/{GitMini.svelte, GitMiniRow.svelte}`, `src/app.css`
  - *Agent:* gemini-neon
  - *Depends on:* 7
  - *Verify:* `npm run check && npm test && npm run build`
- [x] **Step 9:** Tokeny w History: typy, API, `logic/tokens.ts` + test (skróty 1.2M, udziały, model z profilu), panel z paskami per model / projekt × model. — `src/lib/types-history.ts`, `src/lib/api/history.ts`, `src/lib/logic/{tokens.ts, tokens.test.ts}`, `src/lib/stores/history.svelte.ts`, `src/lib/components/history/{TokensPanel.svelte, HistoryView.svelte}`
  - *Agent:* gemini-neon
  - *Depends on:* 3
  - *Verify:* `npm run check && npm test && npm run build`
- [x] **Step 10:** Przeniesienie `.tasks/MANUAL-CHECKS.md` do `checks` planów, testy ręczne etapu 7, dokumentacja, pełna weryfikacja. — `.tasks/{settings-restore.plan.json, checks-visuals.plan.json, MANUAL-CHECKS.md, ROADMAP.md, TODO-2o-09-checks-visuals.md}`, `AGENTS.md`
  - *Agent:* claude-sonnet
  - *Depends on:* 4, 6, 8, 9
  - *Verify:* `npm run verify`

## 4. Definition of Done
- `npm run verify` przechodzi; żaden plik ponad 150 linii; `invoke` tylko w `src/lib/api/`.
- Testy: plan z `checks` (poprawny, puste i powtórzone id, nieznane pole w teście), odhaczenia (zapis, odczyt, uszkodzony plik
  = pusta mapa), tokeny (maksimum w rozmowie, suma po modelu, rekordy bez tokenów, stare rekordy bez pól), model z linii statusu,
  grupy słowniczka (z grupami i bez), `miniGraph` (stany z gałęzi i z planu, running, other, limity), skróty liczb tokenów.
- Ręcznie (trafią do `checks` planu w kroku 10):
  - Checks: plan z `checks` → zakładka pokazuje testy w grupach; odhaczenie przetrwa restart 2O; zmiana treści testu w planie
    → test znowu nieodhaczony, z oznaczeniem „changed”; notatka zapisuje się.
  - Mini‑Git: plan z krokami w różnych stanach → kółka w kolorach stanów, pracujący agent pulsuje, konflikt czerwony;
    najechanie pokazuje nazwę gałęzi; kliknięcie otwiera Git; brak nazw gałęzi na stałe.
  - Słowniczek: F1 i „Glossary” otwierają panel z prawej, praca pod spodem widoczna; grupy; „?” przy Run anyway otwiera opis.
  - Tokeny: po dwóch sesjach Claude na różnych modelach History pokazuje sumę projektu i paski per model;
    „All projects” pokazuje projekty; sesja `agy` bez danych nie psuje widoku.

## 5. Open Questions
- Czy `claude --resume` zeruje liczniki tokenów linii statusu, czy liczy dalej? Krok 3 zakłada „dalej” (maksimum w rozmowie);
  jeśli zeruje, wynik będzie zaniżony — sprawdzić ręcznie po kroku 3 i ewentualnie sumować segmenty.
- Czy linia statusu `agy` podaje tokeny (krok 3 sprawdza `agy` i opisuje wynik w raporcie).

## 6. Notatka z weryfikacji (krok 10)
- `.tasks/MANUAL-CHECKS.md` usunięty; nieodhaczone testy trafiły do `checks` w `settings-restore.plan.json` (`s1b-*`…`s5-*`), testy etapu 7 do `checks-visuals.plan.json` (`s7-*`).
- Opis „Branches” w słowniczku zaktualizowany do kółek kroków; poprzednia instrukcja zarchiwizowana jako `orchestrator-v10.md` (migracja).
- `npm run verify` oraz `--check-plan` obu planów: wynik w commicie.
