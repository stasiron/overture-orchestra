# Dobór agenta i poziomu myślenia: źródła reguł

Status: WPISANE 2026-12-20. Reguły są w `src-tauri/resources/orchestrator-default.md` (punkt 4; poprzednia wersja to
`orchestrator-v9.md`). Profil `gemini-helium` i pola „use for” są w `config/catalog.rs`, a istniejące konfiguracje dostają je
migracją do wersji 3 (`config/migrate_agents_v3.rs`). Ten plik zostaje jako zapis źródeł.

Źródła (stan 2026-12-20). Wszystko niżej pochodzi z tych stron. Liczby Google to deklaracje producenta, nikt ich niezależnie nie sprawdził.
- [A] Anthropic, Effort: https://platform.claude.com/docs/en/build-with-claude/effort
- [G1] Antigravity, Choose a model: https://antigravity.google/docs/models/
- [G2] Antigravity blog, Gemini Helium (2026-12-18): https://antigravity.google/blog/gemini-helium-in-google-antigravity/
- [G3] Google blog, Introducing Gemini Helium (2026-12-18): https://blog.google/innovation-and-ai/models-and-research/gemini-models/introducing-gemini-helium/
- [G4] Google Cloud, Gemini Helium guide (przeczytane tylko streszczenie strony, więc pewność niższa): https://docs.cloud.google.com/gemini/platform/models/guides/gemini-helium
- `agy models` na tym komputerze (agy 1.6.1): gemini-4-neon (low–xhigh), gemini-4-carbon (low–high), gemini-helium (low–xhigh),
  gemini-4-hydrogen (low–xhigh), claude-opus-5-5 i claude-sonnet-5-5 (low–high).

## 0. Aktualizacja 2026-12-21: Claude Opus 5.6 i Sonnet 5.6
- Profile używają aliasów `opus` i `sonnet`. Dla konta Anthropic wskazują one Opus 5.6 i Sonnet 5.6, ale dopiero od
  Claude Code 2.1.354 (`claude update`). [C] https://code.claude.com/docs/en/model-config
- [A]: oba modele mają domyślnie `medium` i od niego zaleca się zaczynać. Poziomy są inaczej skalibrowane niż w 5.5.
- low: Sonnet 5.6 zużywa mniej tokenów, ale słabiej sprawdza swoją pracę [A]. Stąd warunek z `verify`.
- medium: „day-to-day engineering work with a clear scope, such as implementing a new feature” [C].
- high: „work where verification matters or edge cases are likely, such as fixing a bug in an existing codebase” [C].
- Sonnet 5.6: gdy medium nie wystarcza, najpierw high i xhigh, a max na końcu [A]. „max — nie wpisuj w planie” zostaje.
- Domyślny poziom `claude-opus` zostaje high: decyzja człowieka z 2026-12-20.
- Poprzednia wersja instrukcji: `orchestrator-v12.md`. Sekcje niżej opisują stan z 2026-12-20 (modele 5.5).

## 0a. Decyzje człowieka 2026-12-22: równy podział i dziennik błędów
- Powód: w 6 planach 2O (70 kroków) Claude dostał 47, Gemini 23, a wszystkie 39 kroków bez plików Svelte poszły do Claude,
  choć żadna reguła tego nie nakazywała. Stąd: przy równym dopasowaniu dziel po równo, rodzaj pliku nie decyduje, powód w `notes`.
- Dziennik `.tasks/bugs.csv` (punkt 8 instrukcji) ma z czasem pokazać, czy któryś model robi więcej błędów. Dotąd nie było na to danych.
- Poprzednia wersja instrukcji: `orchestrator-v14.md`.

## 1. Pola „use for” (Settings → Agents)
| Profil | use for | Skąd |
|---|---|---|
| claude-sonnet | bez zmian: „Everyday features, fixes, tests, UI and docs.” | [A]: Sonnet 5.5 „the best combination of speed and intelligence” |
| claude-opus | bez zmian: „Architecture, hard bugs, security, data migrations, reviews and merges.” | [A]: Opus 5.5 do „long-running agentic coding” |
| gemini-neon | „Hard multi-step work that needs deep reasoning at every step: designing a system from scratch, concurrency and race-condition bugs, migrations across many modules or repositories.” | [G1] |
| gemini-carbon | jak Neon, ale bez poziomu xhigh | [G1] wymienia Neon i Carbon razem. Google na tych stronach nie podaje, czym Carbon różni się od Neona |
| gemini-helium (**nowy profil**: model `gemini-helium`, poziomy low/medium/high/xhigh, domyślny high) | „Fast, well-scoped execution: package upgrades, deduplication, boilerplate, unit tests for well-defined functions, doc updates, quick scripts, scoped bug fixes, UI iteration, codebase investigation.” | [G1], [G3]; domyślny high wg [G1] |
| gemini-hydrogen | „Fallback when Gemini Helium is unavailable.” | [G3]: Helium działa lepiej przy niższym koszcie i opóźnieniu niż Hydrogen; [G2]: do 30% mniej limitu na zadanie (deklaracja) |

## 2. Tekst do instrukcji (punkt 4, pod tabelą agentów)
```
   Jak wybierać (najtańszy, który zrobi krok dobrze):
   - Krok dokładnie opisany w planie (wiadomo, które pliki i jak sprawdzić): Sonnet albo Gemini Helium.
     Przykłady: komponent UI według gotowego kontraktu, testy do istniejącej funkcji, aktualizacja zależności,
     usunięcie duplikatów, dokumentacja, mały skrypt, poprawka błędu o znanej przyczynie.
   - Krok trudny w każdym miejscu, nie tylko długi: Opus, Gemini Neon albo Gemini Carbon.
     Przykłady: projekt nowego modułu od zera, błąd współbieżności lub wyścigu, migracja danych albo konfiguracji
     przez wiele modułów, zmiana dotykająca bezpieczeństwa, scalanie z konfliktami.
   - Gemini Hydrogen tylko wtedy, gdy Helium jest niedostępny.

   Poziom myślenia (`effort`):
   - Claude (Sonnet, Opus):
     - low — proste, ściśle opisane zmiany (np. sama dokumentacja, zmiana nazw, powtarzalny kod);
     - medium — domyślny dla kroków dobrze opisanych w planie;
     - high — kroki trudniejsze albo dłuższe: niejasna przyczyna błędu, zmiana logiki w kilku modułach naraz;
     - xhigh — tylko kroki, w których agent pracuje długo (ponad ok. 30 minut), np. duża migracja z testami;
     - max — nie wpisuj w planie.
   - Gemini:
     - low — proste tury i lekkie zmiany;
     - medium — edycje w jasno określonym zakresie;
     - high — zwykłe kodowanie (dla Helium to poziom domyślny);
     - xhigh — złożone debugowanie, gdy czas nie gra roli (Carbon nie ma xhigh).
   Gdy krok nie pasuje do żadnego opisu, pomiń `effort` (użyty zostanie domyślny poziom profilu).
```

Pochodzenie reguł:
- Claude low / medium / high / xhigh: [A]. Ogólna tabela: low dla „simpler tasks… such as subagents”, xhigh dla zadań
  „over 30 minutes”. Sonnet 5.5: medium dla dobrze opisanego kodowania agentowego, high dla trudniejszych lub dłuższych,
  xhigh i max tylko tam, gdzie testy pokazały zysk. Opus 5.5: zacząć od medium.
- Gemini low / medium / high / xhigh: [G4] (tylko streszczenie, więc pewność niższa), poziom domyślny Helium wg [G1].
- Podział Neon/Carbon kontra Helium/Hydrogen oraz przykłady zadań: [G1] i [G3].

## 3. Rozbieżności z zaleceniami producentów (do decyzji człowieka)
- `claude-opus` ma domyślny poziom high. Anthropic dla Opus 5.5 zaleca start od medium [A].
- Poziomy domyślne Gemini w 2O są zgodne z [G1]: Helium high, a Neon, Carbon i Hydrogen medium.
- ~~Profilu Helium nie ma w 2O~~ — dodany (domyślny poziom high).
- Orchestrator z Antigravity (planista i wykonawca w jednej rozmowie, [G1]) to tryb `agy`, a nie profil 2O. Tutaj go nie dotyczy.
