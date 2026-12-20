# Testy ręczne 2O (do odhaczenia)

Lista testów, których nie da się zrobić automatycznie. Zebrana z sekcji „Definition of Done” plików `TODO-2o-*.md`.
Odhaczaj `[x]`, gdy wynik zgadza się z „Oczekiwane”. Gdy coś nie działa, dopisz pod testem krótko, co widzisz.
Pozycje `[x]` z dopiskiem „Claude” sprawdził już Claude — możesz je powtórzyć, ale nie musisz.

Tymczasowe miejsce: po etapie 7 te same testy będą w zakładce **Checks** w 2O (pole `checks` w planie).

Przygotowanie: projekt testowy z gitem (np. `2o-git-demo`) i projekt z GitHubem (np. `party-games`).

## Etap 1b — terminale, zasobnik, „czeka na Ciebie”
- [x] `claude`, `agy` i PowerShell naraz w jednym projekcie; polskie znaki i kolory poprawne (Claude, 2026-12-17)
- [x] Zamknięcie okna (X) chowa 2O do zasobnika, agent dalej pracuje (Claude, 2026-12-17)
- [x] Kontekst na kartach terminali i limity w pasku bocznym pokazują liczby (Claude, 2026-12-17)
- [ ] **Quit przy działających sesjach.** Uruchom dowolnego agenta → prawy przycisk na ikonie 2O w zasobniku → Quit.
  Oczekiwane: okno z pytaniem o potwierdzenie; „Anuluj” zostawia 2O, potwierdzenie zamyka.
- [ ] **Powiadomienie przy pytaniu o zgodę.** W sesji Claude poproś o coś, co wymaga zgody (np. „utwórz plik test.txt”), zminimalizuj 2O.
  Oczekiwane: powiadomienie Windows, że agent na Ciebie czeka.
- [ ] **Windows Terminal.** Na karcie terminala Claude kliknij „Continue in Windows Terminal”.
  Oczekiwane: otwiera się okno Windows Terminal „2O” z tą samą rozmową, karta w 2O się zamyka.

## Etap 1c — orkiestrator, plany, tablica
- [ ] **Plan pojawia się sam.** Uruchom orkiestratora w projekcie testowym, poproś o mały plan (2–3 kroki).
  Oczekiwane: po zapisaniu `.tasks/<slug>.plan.json` tablica pokazuje kroki bez odświeżania; orkiestrator sam uruchomił `--check-plan`.
- [ ] **Dwa kroki naraz.** Kliknij „Run” przy dwóch niezależnych krokach (jeden Claude, jeden Gemini).
  Oczekiwane: dwa terminale, dwa nowe foldery worktree, gałęzie `2o/<slug>/step-N`.
- [ ] **Poziom z planu.** Krok Gemini Neon z `effort: high`.
  Oczekiwane: w terminalu startuje `agy --model gemini-4-neon-high`.
- [ ] **Po scaleniu.** Poproś orkiestratora o scalenie skończonego kroku.
  Oczekiwane: karta kroku „Done”, kroki zależne przechodzą do „Ready now”.

## Etap 2 — Git
- [ ] **Drzewo gałęzi.** Zakładka Git w projekcie z kilkoma gałęziami 2O.
  Oczekiwane: gałęzie ułożone pod swoją bazą, liczby ahead/behind, worktree przy gałęzi.
- [ ] **Konflikt przed scaleniem.** Dwa kroki zmieniające tę samą linię tego samego pliku.
  Oczekiwane: oba oznaczone jako konflikt, zanim cokolwiek zostanie scalone.
- [ ] **Bez GitHuba.** Projekt z wyłączonym GitHubem.
  Oczekiwane: zakładka Git działa, brak komunikatów o błędach `gh`.

## Etap 3 — Deployments
- [x] Produkcja, historia, „Roll back…” i tabela gałęzi w `party-games`; projekty bez GitHuba bez błędów (Claude, 2026-12-17)
- [ ] **Preview na Vercelu.** Gdy w projekcie pojawi się wdrożenie preview (np. pull request).
  Oczekiwane: karta „Preview” z gałęzią, commitem i linkiem.

## Etap 4 — historia, stany, „Ready to merge”
- [x] Claude i `agy`: „waiting” po odpowiedzi, „running” w trakcie pracy (Claude, 2026-12-17)
- [x] „Ready to merge”, przycisk scalenia, samo sprzątanie scalonych kroków, mini‑Git, historia (Claude, 2026-12-17)
- [ ] **Czas i tokeny na karcie kroku.** Uruchom krok z tablicy, poczekaj na koniec.
  Oczekiwane: karta kroku pokazuje czas pracy i liczbę tokenów.
- [ ] **Historia po restarcie.** Zamknij 2O przez Quit, uruchom ponownie, zakładka History.
  Oczekiwane: wczorajsze/dzisiejsze sesje dalej są na liście.

## Etap 5 — przywracanie, dostawcy, fale
- [ ] **Restore all.** Otwórz 3 sesje (Claude, Gemini, krok planu) → Quit z zasobnika → uruchom 2O.
  Oczekiwane: baner „Restore sessions”; „Restore all” otwiera te same rozmowy w tych samych folderach; karta kroku znów „Running”/„Waiting”.
- [ ] **Restore po restarcie komputera.** Jak wyżej, ale zamiast Quit — restart Windows.
  Oczekiwane: to samo.
- [ ] **Zamknięty terminal nie wraca.** Zamknij jeden terminal ręcznie (X na karcie), potem Quit i start.
  Oczekiwane: tego terminalu nie ma w banerze.
- [ ] **Przełącznik.** Settings → General → wyłącz „Restore sessions”, Quit, start.
  Oczekiwane: brak banera.
- [ ] **Wyłączony dostawca.** Settings → General → wyłącz Claude.
  Oczekiwane: brak agentów Claude w „New terminal”, w wyborze orkiestratora i w limitach; krok Claude w planie ma błąd.
- [ ] **Wybór orkiestratora.** „Start orchestrator” z innym agentem niż domyślny, zaznacz „Use as default”.
  Oczekiwane: startuje wybrany agent; w Settings → Orchestrator jest on domyślny.
- [ ] **Close wave.** Skończ i scal wszystkie kroki jednej fali.
  Oczekiwane: przycisk „Close wave N”; otwiera orkiestratora z poleceniem scalenia; w trakcie jego pracy „Run” jest wyłączony;
  po jego commicie ✓ w nagłówku fali, komunikat „Wave N closed … Ready now: …” i powiadomienie.
- [ ] **Słowniczek.** „?” nad tablicą i „Glossary” w pasku bocznym.
  Oczekiwane: lista pojęć, w tym „Run anyway”, „Now”, „Branches”; wyszukiwanie działa.
- [ ] **Długie testy agenta.** Agent uruchamia długi `cargo test`.
  Oczekiwane: cały czas „Running”; po Esc „Needs you” po ok. 3 s.
- [ ] **Commit w toku.** Krok, który ma commit, ale agent dalej pracuje.
  Oczekiwane: karta nie pokazuje „Ready to merge”.
- [ ] **Limit a skończone sesje.** Zakończ sesję kroku (agent wyszedł).
  Oczekiwane: nie liczy się do limitu równoległych zadań.
- [ ] **Continue step N conversation.** Na karcie skończonego kroku.
  Oczekiwane: otwiera tę samą rozmowę w worktree kroku.
- [ ] **Hide idle i Close merged.** W widoku Terminals.
  Oczekiwane: „Hide idle” chowa sesje bez „Running”, „Hidden (N)” je przywraca; „Close merged” po potwierdzeniu zamyka sesje
  scalonych kroków i usuwa ich worktree.
