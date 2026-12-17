# Task: 2O etap 6 — model lokalny (Ollama): streszczenia gałęzi prostym językiem
Status: READY
Target Branch: feat/2o-local-model

## 1. Objective & Scope
- Przy każdej gałęzi (Git, mini‑Git, karta kroku) 1–2 zdania prostym językiem, co na niej zrobiono,
  np. „Dodaliśmy wybór modelu orkiestratora w oknie startu”. Liczy je model lokalny przez Ollamę, nic nie wychodzi poza komputer.
- Ten sam mechanizm (uruchomienie modelu lokalnego, kolejka, pamięć wyników) posłuży później modelowi decyzyjnemu.
- Poza zakresem: kodowanie modelem lokalnym (sekcja 6), model decyzyjny, modele w chmurze, czytanie transkryptów agentów,
  czytanie „ściany tekstu” z terminala.

## 1a. Decyzje człowieka (2026-12-17)
1. Model lokalny: TAK, przez Ollamę (`ollama run <model>`), tylko do streszczeń dla człowieka. Wyjątek zapisany w `AGENTS.md`.
2. Źródło streszczenia: treść kroku z planu + opisy commitów + lista zmienionych plików (git), nie wyjście terminala
   (przerysowany ekran TUI, szum ANSI) i nie transkrypty agentów.
3. Wynik trafia wyłącznie do UI 2O. Nigdy do agenta, nigdy do pliku planu, nigdy do sieci.
4. Domyślnie wyłączone; włącza człowiek w ustawieniach i wybiera model. Sprzęt dziś: RTX 3060 Ti 8 GB → model 4–8B.
5. Kodowanie lokalne: później (sekcja 6), gdy będzie więcej VRAM i zainstalowany Codex.

## 1b. Dopasowanie do kodu (po etapie 5)
- Ustawienia ogólne: zakładka Settings → General z etapu 5 (`components/settings/GeneralSettings.svelte`).
- Gałęzie: `git/` (snapshot gałęzi z `aheadBase`, `mergedIntoBase`, bazą), front `stores/branches.svelte.ts`, `layout/GitMini.svelte`,
  drzewo Git `components/git/*`, karta kroku `components/board/TaskCard.svelte` (`branchNote`).
- Uruchamianie programów: tylko przez `std::process::Command` z `CREATE_NO_WINDOW` (jak `git/`); bez nowych bibliotek.
- `strip-ansi-escapes` już jest w zależnościach (Ollama w CLI rysuje spinner).

## 2. Architecture & Data Contracts
**Konfiguracja** (`config/model.rs`, `#[serde(default)]`, bez zmiany wersji):
```rust
pub struct LocalModelConfig {            // serde camelCase
    pub enabled: bool,                   // default false
    pub command: String,                 // default "ollama"
    pub model: String,                   // e.g. "qwen3:8b"; "" = nie wybrano
    pub language: String,                // default "Polish" — język streszczeń (treść, nie etykiety UI)
}
pub struct AppConfig { ..., #[serde(default)] pub local_model: LocalModelConfig }
```
**Moduł `src-tauri/src/summary/`** (bez `AppHandle`):
- `input.rs`: `SummaryInput { repo, branch, base, head_sha, step_title: Option<String>, step_task: Option<String>,
  commits: Vec<String>, files: Vec<String> }`; `build_prompt(&SummaryInput, language) -> String` — krótka instrukcja
  („Napisz 1–2 zdania prostym językiem dla nieprogramisty, co zmieniono; bez nazw plików i kodu”), dane obcięte do 6000 znaków.
  Dane z gita: `git log <base>..<branch> --format=%s%n%b`, `git diff --name-only <base>...<branch>`.
- `runner.rs`: `trait ModelRunner { fn run(&self, model: &str, prompt: &str) -> Result<String, SummaryError> }`;
  `OllamaRunner` — `ollama run <model>`, prompt na stdin, limit 120 s (zabicie procesu), wynik bez ANSI, przycięty do 400 znaków.
  `list_models(command) -> Result<Vec<String>, SummaryError>` z `ollama list`.
- `cache.rs`: `<app_local_data_dir>/summaries.json`, klucz `repo|branch|head_sha` → `Summary { text, model, created_ms }`;
  najwyżej 500 wpisów (najstarsze wylatują), zapis atomowy.
- `queue.rs`: jeden wątek, jedno streszczenie naraz (GPU), bez duplikatów w kolejce; po wyniku `SummarySink::updated(key)`.
**Komendy** (`commands/summary.rs`): `summary_get(repo, branch, head_sha) -> Option<Summary>`,
`summary_request(repo, branch, base, head_sha, step: Option<(plan_id, step_id)>, force: bool)`,
`local_models() -> LocalModels { found: bool, models: Vec<String> }`. Zdarzenie `summary-updated { key }`.
**Front**: `types-summary.ts`, `api/summary.ts`, `logic/summary.ts` (+ test: które gałęzie streszczać — przed bazą, z commitami,
nie streszczone dla tego `head_sha`), `stores/summaries.svelte.ts`. Wyświetlanie: jedna linia pod gałęzią w mini‑Git (pełny tekst
w `title`), w szczegółach gałęzi w drzewie Git, na karcie kroku; przycisk „Summarize again”. Stan: „Summarizing…”, błąd krótko.
**Ustawienia** (General → „Local model”): włącz, model z listy `ollama list` (albo „Ollama not found — install it from ollama.com”),
język streszczeń.

## 3. Atomic Implementation Steps
- [ ] **Step 1:** `LocalModelConfig` + walidacja (włączony bez modelu = ostrzeżenie) + testy; typy TS. — `src-tauri/src/config/{model.rs, validate.rs, validate_tests.rs}`, `src/lib/types.ts`
  - *Agent:* claude-sonnet
  - *Depends on:* none
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml config::`
- [ ] **Step 2:** `summary/input.rs` (dane z gita, `build_prompt`, obcinanie) + testy na repo tymczasowym. — `src-tauri/src/summary/{mod.rs, input.rs, input_tests.rs}`, `src-tauri/src/lib.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* none
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml summary::`
- [ ] **Step 3:** `runner.rs` (Ollama, stdin, limit czasu, ANSI, `list_models`) i `cache.rs` + testy (runner przez trait z atrapą; parsowanie `ollama list`). — `src-tauri/src/summary/{runner.rs, runner_tests.rs, cache.rs, cache_tests.rs}`
  - *Agent:* claude-opus
  - *Depends on:* 2
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml summary::`
- [ ] **Step 4:** `queue.rs` + komendy `summary_get/summary_request/local_models` + zdarzenie `summary-updated`; nic nie startuje, gdy `local_model.enabled = false`. — `src-tauri/src/summary/{queue.rs, queue_tests.rs}`, `src-tauri/src/commands/summary.rs`, `src-tauri/src/tauri_sink.rs`, `src-tauri/src/lib.rs`
  - *Agent:* claude-opus
  - *Depends on:* 1, 3
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml summary:: && cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`
- [ ] **Step 5:** Front: typy, API, `logic/summary.ts` + test, store; Settings → General „Local model”. — `src/lib/types-summary.ts`, `src/lib/api/summary.ts`, `src/lib/logic/{summary.ts, summary.test.ts}`, `src/lib/stores/summaries.svelte.ts`, `src/lib/components/settings/{GeneralSettings.svelte, LocalModelSettings.svelte}`
  - *Agent:* gemini-neon
  - *Depends on:* 4
  - *Verify:* `npm run check && npm test && npm run build`
- [ ] **Step 6:** Wyświetlanie streszczeń: mini‑Git, drzewo Git, karta kroku, „Summarize again”; prośba o streszczenie po załadowaniu gałęzi. — `src/lib/components/layout/GitMini.svelte`, `src/lib/components/git/*`, `src/lib/components/board/TaskCard.svelte`, `src/lib/stores/branches.svelte.ts`
  - *Agent:* gemini-neon
  - *Depends on:* 5
  - *Verify:* `npm run check && npm test && npm run build`
- [ ] **Step 7:** Dokumentacja (ROADMAP, AGENTS.md: moduł `summary`, plik `summaries.json`), pełna weryfikacja, instalator. — `.tasks/ROADMAP.md`, `AGENTS.md`
  - *Agent:* claude-sonnet
  - *Depends on:* 6
  - *Verify:* `npm run verify`

## 4. Definition of Done
- `npm run verify` przechodzi.
- Testy: prompt z danych gita (obcięcie, brak commitów), parsowanie `ollama list`, limit czasu runnera, pamięć (klucz z `head_sha`,
  limit 500), kolejka bez duplikatów i nic przy wyłączonym modelu, wybór gałęzi do streszczenia (TS).
- Ręcznie (po instalacji Ollamy i modelu 4–8B): włączenie w ustawieniach → gałęzie kroków dostają po 1–2 zdania po polsku;
  nowy commit → nowe streszczenie; „Summarize again” działa; bez Ollamy — czytelny komunikat, aplikacja działa dalej;
  Menedżer zadań: w trakcie streszczania działa jeden `ollama`, po nim żaden proces 2O nie wisi.

## 5. Open Questions
- Który model: do wyboru przez człowieka po instalacji Ollamy (kandydaci 4–8B z dobrym polskim; sprawdzić na 2–3 gałęziach).

## 6. Później (poza tym etapem)
- **Kodowanie modelem lokalnym:** profil „Codex (local)” — `codex --oss -m {model}` (Codex z modelem z Ollamy), gdy będzie
  więcej VRAM i zainstalowany Codex; przed dodaniem sprawdzić flagi w `codex --help`. Tylko proste kroki (light).
- **Model decyzyjny:** na tym samym `summary/runner.rs` — podpowiedź agenta dla kroku, człowiek akceptuje i klika „Run”.
