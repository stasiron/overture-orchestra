# Task: 2O etap 6 — model lokalny (Ollama): dobór do karty graficznej, pobieranie, streszczenia, lokalny agent kodu
Status: READY (rewizja 2, 2026-12-21; budować na komputerze z mocniejszą kartą)
Target Branch: feat/2o-local-model
Plan dla 2O: `.tasks/local-model.plan.json`

## 1. Objective & Scope
- **Sprzęt:** 2O sam wykrywa kartę graficzną (nazwa, VRAM) i RAM na komputerze, na którym działa — nic nie jest wpisane na sztywno.
- **Ollama:** 2O wykrywa, czy jest zainstalowana; jeśli nie — przycisk „Install Ollama” otwiera terminal z
  `winget install --id Ollama.Ollama -e` (człowiek widzi przebieg i potwierdza instalator).
- **Modele:** katalog modeli kandydatów z rozmiarem i wymaganym VRAM; 2O pokazuje, co pasuje do tej karty („Fits” / „Tight” / „Too big”)
  i poleca największy pasujący model w każdej klasie. Klasa „summary” (mały model: streszczenia) i „code” (mocny model: też kod).
  Pobranie przyciskiem: terminal z `ollama pull <model>`; lista pobranych z `ollama list`.
- **Streszczenia gałęzi** (jak w rewizji 1): 1–2 zdania prostym językiem przy gałęzi (mini‑Git, Git, karta kroku), „Summarize again”.
- **Lokalny agent kodu:** gdy pobrany jest model klasy „code”, w Launcherze i dla orkiestratora pojawia się profil agenta
  kodującego na modelu lokalnym, uruchamiany kliknięciem jak każdy inny (oficjalny program agenta, patrz 1b).
- **Tokeny modelu lokalnego** w History (tabela modeli z etapu 8): streszczenia i sesje agenta lokalnego.
- Poza zakresem: modele w chmurze przez Ollamę, model decyzyjny, czytanie transkryptów, automatyczne pobieranie bez kliknięcia.

## 1a. Decyzje człowieka
- 2026-12-17: Ollama (`ollama run`) do streszczeń dla człowieka; wynik tylko w UI; domyślnie wyłączone. (AGENTS.md)
- 2026-12-21: rola zależy od mocy modelu: mały model — tylko streszczenia i podobne; mocny model — także kodowanie jako agent.
  Instalacja Ollamy przyciskiem z winget. Dobór modelu dopasowuje się do karty, bo 2O będzie używane na innym, mocniejszym komputerze.
  → Krok 1 aktualizuje wyjątek w AGENTS.md: model lokalny może też być agentem kodującym, uruchamianym przez człowieka kliknięciem,
  przez oficjalny program agenta; wynik streszczeń dalej tylko w UI.

## 1b. Fakty (sprawdzone 2026-12-21)
- Wykrywanie VRAM na Windows: `Win32_VideoController.AdapterRAM` zaniża (32 bity, tu 4 GB zamiast 8 GB) — nie używać.
  `nvidia-smi --query-gpu=name,memory.total,memory.free --format=csv,noheader` (NVIDIA) daje `8192 MiB`;
  rejestr `HKLM\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\00NN`,
  wartość `HardwareInformation.qwMemorySize` (64 bity, każdy producent) daje 8 GB. RAM: `GlobalMemoryStatusEx`
  albo `Win32_ComputerSystem.TotalPhysicalMemory`. Wirtualne karty (np. „spacedesk”) mają pustą pamięć — pomijać.
- Ollama: pakiet winget `Ollama.Ollama` (z `-e`, bo istnieje też `Ollama.Ollama.Portable`); natywna aplikacja Windows
  z obsługą NVIDIA i AMD (docs.ollama.com/windows). Na tym komputerze nie jest zainstalowana.
- Lokalny agent kodu (docs.ollama.com/integrations, ollama.com/blog/launch): `ollama launch claude` uruchamia oficjalny Claude Code
  na modelu z Ollamy (API zgodne z Anthropic), argumenty Claude po `--`; `ollama launch codex` albo `codex --oss -m <model>`
  uruchamia oficjalny Codex. Ollama zaleca duży kontekst dla agentów (poradniki: co najmniej 64k). **Dokładne flagi sprawdzić
  w `ollama launch --help` i `codex --help` w kroku 6, przed zapisaniem profilu.** Codex nie jest dziś zainstalowany.
- Nazwy i rozmiary modeli: poradniki z grudnia 2026 podają sprzeczne listy (np. lumadock.com/tutorials/best-ollama-models,
  localaimaster.com/blog/ollama-model-ram-vram-table) — **katalog wypełnia krok 3 wyłącznie danymi ze stron ollama.com/library**
  (nazwa z tagiem, rozmiar pobrania), z adresem strony przy każdym wpisie. Bez zgadywania.

## 2. Architecture & Data Contracts
**Konfiguracja** (`config/model.rs`, `#[serde(default)]`):
```rust
pub struct LocalModelConfig {   // serde camelCase
    pub enabled: bool,          // false — streszczenia wyłączone
    pub command: String,        // "ollama"
    pub summary_model: String,  // "" = nie wybrano
    pub code_model: String,     // "" = brak lokalnego agenta kodu
    pub language: String,       // "Polish" — język streszczeń
}
pub struct AppConfig { ..., #[serde(default)] pub local_model: LocalModelConfig }
```
**Sprzęt** (`src-tauri/src/hardware/`): `Hardware { gpus: Vec<Gpu { name, vram_mb: Option<u64>, source: "nvidia-smi"|"registry" }>, ram_mb }`;
`detect()` — najpierw `nvidia-smi`, potem rejestr; parsery wyjścia testowane na tekstach z sekcji 1b. Komenda `hardware_info`.
**Katalog** (`src-tauri/resources/local-models.json`, czytany przy starcie; edytowalny w kolejnych wersjach):
`[{ "name": "<model:tag>", "tier": "summary"|"code", "downloadGb": f64, "minVramGb": f64, "note": "...", "source": "https://ollama.com/library/..." }]`.
**Dobór** (`src/lib/logic/localModels.ts` + test): `fit(model, vramGb) -> "fits"|"tight"|"too-big"` (fits: `minVramGb` ≤ 85% VRAM,
tight: ≤ 100%), `recommend(catalog, vramGb) -> { summary?: Model, code?: Model }` — największy pasujący w klasie.
Klasa „code” tylko dla modeli oznaczonych w katalogu; brak pasującego = komunikat „No local coding model fits this GPU”.
**Ollama** (`src-tauri/src/summary/ollama.rs`): `detect(command) -> Option<version>` (`ollama --version`), `list_models` (`ollama list`).
Instalacja i pobieranie: zwykłe sesje terminalu 2O (rodzaj shell) z poleceniem — startuje człowiek kliknięciem, widać postęp.
**Streszczenia** (`src-tauri/src/summary/`): jak w rewizji 1 — `input.rs` (git: `log base..branch`, `diff --name-only`, treść kroku,
obcięcie do 6000 znaków), `runner.rs` (`ollama run <model>`, prompt na stdin, limit 120 s, bez ANSI, ≤ 400 znaków; liczba tokenów
z `--verbose`, jeśli `ollama run --help` ją oferuje — sprawdzić; inaczej brak), `cache.rs` (`summaries.json`, klucz `repo|branch|head_sha`, ≤ 500),
`queue.rs` (jedno naraz, bez duplikatów, nic gdy `enabled = false`), komendy `summary_get`, `summary_request`.
**Tokeny lokalne:** streszczenie zapisuje rekord historii z `model = <summary_model>`, `input_tokens`/`output_tokens` (jeśli znane),
`project_id`; sesja lokalnego agenta kodu idzie przez zwykłą historię sesji (linia statusu Claude, jeśli działa przez `ollama launch claude`).
**Lokalny agent kodu:** profil katalogu `local-coder` (provider według programu: Claude dla `ollama launch claude`, Codex dla `codex --oss`),
`model = code_model`; pokazywany tylko, gdy `code_model` jest pobrany. Flagi wyłącznie zweryfikowane w kroku 6.

## 3. Atomic Implementation Steps
- [ ] **Step 1:** `LocalModelConfig` + walidacja + testy, typy TS; wyjątek w AGENTS.md według decyzji 2026-12-21. — `src-tauri/src/config/{model.rs, validate.rs, validate_tests.rs}`, `src/lib/types.ts`, `AGENTS.md`
- [ ] **Step 2:** Moduł `hardware` (nvidia-smi, rejestr, RAM; pomijanie kart bez pamięci) + testy parserów + komenda `hardware_info`. — `src-tauri/src/hardware/{mod.rs, nvidia.rs, registry.rs, tests.rs}`, `src-tauri/src/commands/{hardware.rs, mod.rs}`, `src-tauri/src/lib.rs`
- [ ] **Step 3:** Katalog `local-models.json` (tylko dane ze stron ollama.com/library, adres przy każdym wpisie; klasy summary/code; modele od ~4 GB do ~24 GB VRAM) + `logic/localModels.ts` (fit, recommend) + test. — `src-tauri/resources/local-models.json`, `src/lib/logic/{localModels.ts, localModels.test.ts}`
- [ ] **Step 4:** `summary/ollama.rs` (detect, list) + `summary/input.rs` (dane z gita, prompt) + testy. — `src-tauri/src/summary/{mod.rs, ollama.rs, input.rs, input_tests.rs}`, `src-tauri/src/lib.rs`
- [ ] **Step 5:** `runner.rs`, `cache.rs`, `queue.rs`, komendy `summary_get`, `summary_request`, `local_models`, zdarzenie `summary-updated`, rekord tokenów w historii + testy. — `src-tauri/src/summary/{runner.rs, runner_tests.rs, cache.rs, cache_tests.rs, queue.rs, queue_tests.rs}`, `src-tauri/src/commands/{summary.rs, mod.rs}`, `src-tauri/src/tauri_sink.rs`, `src-tauri/src/history/mod.rs`
- [ ] **Step 6:** Lokalny agent kodu: sprawdzenie `ollama launch --help` / `codex --help`, profil `local-coder` tylko z potwierdzonymi flagami, widoczny gdy `code_model` pobrany; test argumentów. — `src-tauri/src/config/{catalog.rs, local_coder.rs, local_coder_tests.rs}`
- [ ] **Step 7:** Settings → „Local model”: karta graficzna i RAM, stan Ollamy („Install Ollama”), tabela katalogu z Fits/Tight/Too big i „Recommended”, „Download” (terminal `ollama pull`), wybór modelu do streszczeń i do kodu, język. — `src/lib/types-local.ts`, `src/lib/api/local.ts`, `src/lib/stores/local.svelte.ts`, `src/lib/components/settings/{GeneralSettings.svelte, LocalModelSettings.svelte, LocalModelTable.svelte}`
- [ ] **Step 8:** Wyświetlanie streszczeń: mini‑Git (Graph i Tree), drzewo Git, karta kroku, „Summarize again”. — `src/lib/components/layout/*`, `src/lib/components/git/*`, `src/lib/components/board/TaskCard.svelte`, `src/lib/stores/branches.svelte.ts`, `src/lib/logic/{summary.ts, summary.test.ts}`
- [ ] **Step 9:** Słowniczek (Local model, Fits/Tight/Too big, Summarize again, local-coder), ROADMAP, AGENTS.md (moduły `hardware`, `summary`, pliki), `checks` planu, pełna weryfikacja.

## 4. Definition of Done
- `npm run verify` przechodzi.
- Testy: parsery `nvidia-smi` i rejestru (w tym karta bez pamięci), `fit`/`recommend` dla 8, 12, 16 i 24 GB, prompt z danych gita,
  `ollama list`, limit czasu runnera, pamięć streszczeń, kolejka bez duplikatów i nic przy wyłączonym, argumenty profilu `local-coder`.
- Ręcznie (do `checks` planu):
  - Na tym komputerze (RTX 3060 Ti 8 GB) Settings pokazuje 8 GB i poleca model streszczeń; dla klasy code „No local coding model fits”
    albo model oznaczony jako Tight — zgodnie z katalogiem. Na mocniejszym komputerze polecenia są inne (bez zmian w kodzie).
  - Bez Ollamy: „Install Ollama” otwiera terminal z winget; po instalacji 2O wykrywa Ollamę bez restartu (przycisk „Check again”).
  - „Download” pobiera model w terminalu; model pojawia się na liście pobranych.
  - Streszczenia po polsku przy gałęziach kroków; nowy commit → nowe streszczenie; „Summarize again” działa.
  - Lokalny agent kodu startuje kliknięciem w Launcherze i wykonuje prosty krok; tokeny modeli lokalnych widać w History.

## 5. Open Questions
- Którą drogą uruchamiać lokalnego agenta kodu: `ollama launch claude` (Claude Code jest zainstalowany) czy `codex --oss`
  (trzeba zainstalować Codex). Krok 6 wybiera tę, której flagi da się potwierdzić; preferowana `ollama launch claude`.
- Czy `ollama run --verbose` podaje liczby tokenów w formie do odczytu (krok 5 sprawdza; jeśli nie — streszczenia bez tokenów).
