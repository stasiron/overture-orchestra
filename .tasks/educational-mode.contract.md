# Tryb edukacyjny, część 1: kontrakt

Wspólne ustalenia dla kroków planu `educational-mode.plan.json`. Krok zmienia tylko swoje pliki; gdy kontrakt okaże się
niewykonalny, krok opisuje to w podsumowaniu, a nie zmienia go po cichu.

## 1. Decyzje człowieka (2026-12-24)
- Tryb uczy osobę, która nigdy nie programowała: Git, praca z agentami, dobre prompty, technologie (np. po co baza danych).
- Robocik „Bit” chodzi po oknie 2O, skacze tam, gdzie coś się dzieje, i mówi w dymkach. Niczego nie robi za człowieka.
- Wygląd i imię robocika są danymi z pakietu, więc da się je podmienić bez zmiany kodu.
- Aplikacja jest po angielsku. Mowa robocika i lekcje są po polsku z angielskimi nazwami technicznymi (commit, branch, AI).
  Wszystkie polskie teksty, także napisy na przyciskach w dymkach i w kreatorze promptu, pochodzą z pakietu, nie z kodu.
- W tej części nie ma modelu językowego: robocik używa tylko gotowych tekstów.
- Pakiet jest osobno pobierany z GitHuba (checkbox w instalatorze `.exe` albo przycisk w ustawieniach). Bez pakietu
  w aplikacji nie widać trybu, poza ustawieniem z przyciskiem pobrania.
- Tryb włącza się dla całej aplikacji i osobno wyłącza w projekcie. „Hide AI features” go nie wyłącza.
- Robocik ostrzega, nigdy nie blokuje. Nie zabiera fokusu, nie zasłania pisania, milczy przy otwartych oknach dialogowych.

## 2. Pakiet
Źródła: folder `learning-pack/`. Wynik: jeden plik `learning-pack.json`, budowany przez `node scripts/build-learning-pack.mjs [plik]`
(domyślnie `src-tauri/target/learning-pack.json`, poza Gitem). Na komputerze człowieka:
`<app_local_data_dir>/learning/learning-pack.json`, czyli `%LOCALAPPDATA%\app.overture.orchestra\learning\learning-pack.json`.
Adres: `https://github.com/stasiron/overture-orchestra/releases/download/v<wersja aplikacji>/learning-pack.json`.

```ts
interface LearningPack {
  format: 1;
  version: string;               // z package.json
  language: "pl";
  buddy: { id: string; name: string; poses: Record<Pose, string> };   // treść SVG
  labels: Record<string, string>;                                     // napisy w dymkach
  concepts: Concept[];
  reactions: Reaction[];
  wizard: Wizard | null;         // null, dopóki nie ma learning-pack/wizard.json
}
type Pose = "idle" | "walk" | "talk" | "think" | "sleep";
type Topic = "git" | "agents" | "terminal" | "technology" | "prompts";
interface Concept {
  id: string;                    // kebab-case, unikalne
  topic: Topic;
  title: string;                 // np. "Commit"
  short: string;                 // jedno zdanie, do 160 znaków
  full: string;                  // 2-4 krótkie zdania, do 500 znaków: co to jest
  why: string;                   // po co to komu, do 240 znaków
  example: string;               // przykład z życia albo z projektu, do 240 znaków; "" = brak
}
interface Reaction {
  event: string;                 // z listy w punkcie 3
  concept: string;               // id pojęcia
  text: string;                  // co się właśnie stało, do 200 znaków; bez zmyślonych szczegółów
  important?: boolean;           // ostrzeżenie albo "czekam na ciebie"
}
```
`labels` ma klucze: `knock` („Masz chwilę?”), `more`, `known` („Już to wiem”), `close`, `why`, `example`, `openLearn`,
`quietHour`, `hello`.

Źródła: `pack.json` (`format`, `language`, `labels`), `buddy/buddy.json` (`id`, `name`), `buddy/<pose>.svg`,
`concepts/*.json` (tablice `Concept`), `reactions/*.json` (tablice `Reaction`), `wizard.json` (opcjonalny).

Bezpieczeństwo: pakiet pochodzi z sieci, więc to dane, nigdy kod. Teksty pokazujemy zwykłym `{tekst}`, nigdy `{@html}`.
SVG wyłącznie jako `<img src="data:image/svg+xml;utf8,…">` (skrypty w takim obrazie nie działają).

## 3. Zdarzenia
- `git.<akcja>` dla każdej akcji z `GitAction` (`logic/gitCommands.ts`): komenda została uruchomiona w Git terminalu.
- `git.conflict`: w `gitWorkStore.status` pojawił się plik z konfliktem.
- `git.secret-file`: na liście zmian jest plik `.env`, `.env.*` (bez `.env.example`), `*.pem`, `*.key` albo `credentials.json`.
- `agent.started`, `agent.waiting`, `agent.finished` (kod 0), `agent.failed` (inny kod): sesje z `agentId`, nie zwykły PowerShell.
- `tab.<TabId>` oraz `screen.now`, `screen.skills`, `screen.settings`: otwarcie widoku.
- `prompt.improved`: człowiek użył kreatora promptu (część 3 planu).

```ts
interface LearnEvent { name: string; projectId: string | null; anchor: string | null }
```
Kotwica to wartość atrybutu `data-learn` elementu, przy którym staje robocik: `tab.<TabId>`, `session.<id sesji>`,
`new-terminal`, `orchestrator`. Nieznana albo niewidoczna kotwica = prawy dolny róg okna.

## 4. Konfiguracja
`AppConfig.learning` (Rust `config/learning.rs`, serde default, camelCase):
`enabled: bool` (false), `frequency: "often" | "normal" | "rare"` ("often"), `motion: "move" | "still"` ("move"),
`mutedTopics: string[]` ([]). Nieznana wartość = domyślna. `Project.learning: bool`, domyślnie true.

## 5. Postęp
`<app_local_data_dir>/learning/progress.json`, zapis atomowy; uszkodzony plik zmienia nazwę na `progress.bad.json`, a nauka zaczyna się
od nowa. Prosty, stabilny format, bo później odczyta go inny program (StudyFlow):
```json
{
  "version": 1,
  "concepts": { "commit": { "seen": 2, "lastSeenMs": 0, "known": false } },
  "log": [{ "atMs": 0, "conceptId": "commit", "event": "git.commit", "projectId": null, "text": "…" }]
}
```
`log`: najnowsze 500 wpisów. Zapisujemy tylko teksty robocika, nigdy tekst terminala ani prompty człowieka.

Komendy Tauri (`commands/learning.rs`):
- `learning_status() -> { pack: LearningPack | null, error: string | null, path: string, url: string, appVersion: string }`
- `learning_progress() -> Progress`
- `learning_record(conceptId, event, projectId, text) -> Progress`
- `learning_set_known(conceptId, known) -> Progress`
- `learning_reset() -> Progress`

## 6. Store
`src/lib/stores/learning.svelte.ts`, `learningStore`: `status`, `pack`, `progress`, `error`;
`available` (jest pakiet), `active(projectId)` (pakiet, `config.learning.enabled` i projekt z `learning !== false`; `null` = widok bez projektu);
`init()`, `refresh()`, `record(...)`, `setKnown(...)`, `reset()`, `saveConfig(patch)`.

## 7. Kiedy robocik mówi
Czysta logika w `src/lib/logic/learnEngine.ts`, bez Svelte i Tauri:
1. Tryb nieaktywny, temat pojęcia w `mutedTopics` albo brak reakcji na zdarzenie: nic.
2. Człowiek jest obecny, gdy okno jest widoczne i ma fokus, a ostatni ruch myszy lub klawisz był najwyżej 60 s temu.
   Nieobecny: zwykłe reakcje przepadają bez kolejki, ważne (`important`) zostają.
3. Przerwa między zwykłymi reakcjami: often 20 s, normal 60 s, rare 300 s. Ważne nie czekają.
4. Pierwszy raz pełne wyjaśnienie, czyli `short`, a pod nim `full` (samo `full` bywa niezrozumiałe bez `short`), 2. i 3. raz samo `short`, potem cisza. „Już to wiem” = cisza od razu. Ważne reakcje mówią zawsze,
   a po „Już to wiem” tylko tekstem reakcji.
5. Najwyżej jeden dymek na kotwicę (nowszy zastępuje starszy; zwykłe także według punktu 7) i 4 naraz; piąty wypycha najstarszy zwykły. Wyjątek:
   nieotwarty ważny dymek zostaje, dopóki nie wróci to samo zdarzenie, więc na jednej kotwicy mogą czekać dwa lub więcej (obok siebie).
6. Dymek najpierw „puka”: krótki tytuł. Treść otwiera kliknięcie; dopiero wtedy `learning_record`.
7. Spokój (czysta logika: `learnBubbles.ts`, `buddyScene.ts`):
   - Robocik stoi przy jednej sprawie, aż człowiek ją zamknie albo otworzy i opuści widok. Sam przenosi się tylko do nowej
     ważnej, i nigdy od otwartej. Kolejność wyboru: ważne, potem od najnowszej.
   - Najwyżej jeden zwykły dymek. Nowszy zastępuje go tylko na tej samej kotwicy i tylko, gdy stary nie jest otwarty.
   - Otwarcie innego widoku (także zakładki albo projektu) usuwa dymki spraw spoza niego, poza nieotwartymi ważnymi.
   - Tekst pokazuje tylko sprawa, przy której stoi robocik; pozostałe to małe ikonki przy swoich kotwicach.
   - Sprawa terminala (`session.<id>`) zostaje w prawym dolnym rogu jego karty i mieści się w karcie. Podczas pisania, a także
     gdy pukający dymek zasłaniałby kursor, zwija się w tym rogu do ikonki. Otwarty kliknięciem zwija tylko pisanie.
     Terminal niewidoczny: ikonka w rogu okna.
   - Klawisze nie przesuwają ani robocika, ani dymków; otwarty dymek nie ucieka też przed kursorem.
   - Spacer tylko bez żadnych dymków.

## 8. Kreator promptu
Dane w `learning-pack/wizard.json`:
```ts
interface Wizard {
  labels: Record<string, string>;
  kinds: Kind[];                 // Sklep, Strona, Aplikacja, Zmiana, Naprawa, Wygląd
  rules: { id: string; label: string; why: string; text: string; on: boolean }[];
  askFirst: { label: string; why: string; text: string; on: boolean };
}
interface Kind { id: string; label: string; match: string[]; questions: Question[] }
interface Question {
  id: string;
  ask: string;                   // pytanie prostym językiem
  why: string;                   // dlaczego agent musi to wiedzieć
  missing: string;               // czego nie wiadomo, np. "nie wiadomo, co sprzedajesz"
  askAbout: string;              // do zdania "Zapytaj mnie najpierw o: …", np. "walutę"
  prefix: string;                // np. "Waluta"
  options: string[];             // przyciski; [] = samo pole tekstowe
}
```
Prompt składa szablon w `src/lib/logic/promptWizard.ts`, nigdy model: dzięki temu nic nie jest zmyślone, a zasada „wynik małego modelu
nie trafia do agenta” zostaje. Kolejność: oryginalny tekst człowieka, odpowiedzi `Prefix: odpowiedź.`, zaznaczone reguły,
„Zapytaj mnie najpierw o: …” dla „Nie wiem”, `askFirst.text`. 2O wysyła prompt w jednej linii i usuwa część znaków
(`src-tauri/src/command/sanitize.rs`), więc podgląd pokazuje tekst po takim samym czyszczeniu, do 2000 znaków.

## 9. Część 2: model lokalny (decyzje człowieka, 2026-12-24 i 2026-12-25)
- Model tylko lokalny (`ollama run`): nigdy Claude, Antigravity ani Codex; modele chmurowe i zdalny `OLLAMA_HOST` odrzucane.
- Sam z siebie Bit mówi tylko przy `selfTalk` (domyślnie false). Odpowiada na pytania tylko po kliknięciu.
- Odpowiedź modelu to tekst dla człowieka: nigdy do agenta ani do sieci, niczego nie uruchamia i nie klika.
- Bez modelu (słaba maszyna, brak Ollamy) działają gotowe teksty z pakietu.
- Rozmowa z Bitem (pytania i odpowiedzi) jest zapisywana w `<app_local_data_dir>/learning/chat.json`; zastępuje to
  zdanie z punktu 5 o niezapisywaniu tekstów człowieka tylko dla tego czatu. Tekst terminala i prompty do agentów nadal nie.
- Miejsca do pokazania: pole `places` pakietu (`{ id, label, about }`, id = wartość `data-learn`). Model wybiera tylko z listy.
- Model nie układa quizów i nie ocenia promptów (testy z 2026-12-24 wypadły słabo).
