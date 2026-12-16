# Weryfikacja

## Wykonane na wersjach S/T

Debian 13 x86-64, Rust i Cargo 1.88.0 z oficjalnych archiwów sprawdzonych SHA-256 względem manifestu rust-1.88.0, Node 24.22.3, Python 3.12.14. Praca w osobnych klonach. Zewnętrzny katalog CARGO_TARGET_DIR. Każde polecenie z korzenia odpowiedniej kopii.

| Polecenie lub próba | Station | Terminal |
|---|---|---|
| cargo test --locked --tests | 79 biblioteki + 10 automation + 24 link + 4 runtime = 117 | 77 + 10 + 24 + 3 = 114 |
| node --check web/app.js i uruchomienie każdego tests/browser/*.cjs przez node | składnia i 5 skryptów OK | składnia i 5 skryptów OK |
| python3 scripts/verify-publication.py | 188 plików, 0 uwag | 213 plików, 0 uwag |
| Python tests/packaging, product-boundary i release-download | oba OK | oba OK |
| Pozostałe skrypty pakowania na danych testowych | server-package i web-update OK | desktop-release i installer-hooks OK |
| python3 tests/e2e.py z argumentem ścieżki do debug/ultimatepr-station | PASS, HTTP i symulowany KISS | nie dotyczy |
| cargo metadata --format-version 1 --locked | graf główny | główny i --manifest-path desktop/Cargo.toml |

231 zaliczonych wykonań testów Rust, 0 nieudanych, 0 ignorowanych, 0 odfiltrowanych. Identyczne przypadki powtarzają się w produktach. Pomocnicza binarka S zgłosiła 0 testów i nie została doliczona. Wynik różni się od historycznego S docs/VALIDATION.md. Obowiązuje wynik bieżącego uruchomienia.

S E2E potwierdził testowane ścieżki dostępu i walidacji HTTP, zestawienie AX.25, UTF-8, YAPP RX/TX, odrzucenie wyjścia poza katalog, MailBox, beacon, trwałość konfiguracji, monitor, MHeard i powiadomienia. [Próby różnicowe](AX25-AUDIT.md) ujawniły rozbieżności poza pokryciem zestawów. Powtórzenie COMP-005 po poprawnym SABM również dało brak odpowiedzi.

S tester-package.py uruchomiony bez parametrów zwrócił kod 2. To walidator rzeczywistej paczki wymagający folderu, statycznego binarium i tagu. Takiej paczki nie przygotowywano. Nie zaliczać tej kontroli. Nie wykonano testów Tauri (pkg-config nie znajduje webkit2gtk-4.1), pełnego GUI, instalacji, aktualizacji fizycznego hosta, CI, innych systemów, RF, Bluetooth ani pomiarów SBC.

## Plan akceptacji nowej generacji

- Wektory protokołu z niezależnym źródłem oczekiwań i kontrolowanym czasem. Dla każdej komórki [macierzy](PROTOCOL-COMPLIANCE.md) zapisać stan początkowy, zdarzenie, ramki, stan końcowy, kolejki i terminy. Testy regresji starego kodu muszą uwzględniać poprawione oczekiwania.
- Symulacja wielu łączy, losowych granic odczytu, błędnych bajtów, utraty, duplikacji, przeciążenia i ponownego łączenia. Potwierdzić brak podwójnego dostarczenia oraz brak wpływu zerwania jednej drogi na drugą.
- Przypadki produktowe według [macierzy funkcji](PRODUCTS.md), [bezpieczeństwa](SECURITY.md), migracji, izolacji API i długotrwałej pracy. Sprawdzić każdy produkt oddzielnie i w pełnym workspace.
- Interoperacyjność oprogramowania planować według roli. Dire Wolf i UZ7HO SoundModem jako modemy, LinBPQ/BPQ32 i Linux AX.25 jako niezależne stosy, QtTermTCP z właściwym zapleczem. Dla każdej pary ustalić wersję, tryb, transport i wspierane opcje, zarejestrować przebieg od połączenia do DISC, również po utracie I i ACK.
- Oddzielne protokoły sprzętowe dla TNC KISS, RT-950 Pro z Ferrite, drugiego profilu BLE i przyszłych urządzeń UPR. Brak urządzenia to wynik niezweryfikowany. Zapisać operatora, datę, system, firmware, wynik, ograniczenia i zanonimizowany ślad.

## Kontrola dokumentacji

W tej sesji sprawdzono renderowanie 32 plików przez Pandoc w trybie gfm, 95 wystąpień lokalnych odnośników, kompletność indeksu, kolejność 23 identyfikatorów funkcji, 12 decyzji i 6 grup COMP, 24 reguły właściciela oraz 532 wpisy zależności. Sprawdzono git diff --cached --check i brak zmian głównego README. Kontrola odnośników lokalnych nie potwierdza dostępności wszystkich witryn zewnętrznych.

## Etap D

Wykonano odrębny [zestaw diagnostyczny](TEST-VECTORS.md) na S i T z przypiętych rewizji. Program korzysta z niezmienionych modułów i sztucznego czasu. Powtórzenie porównuje stdout bajtowo oraz z zapisanym SHA-256. Źródłem kryteriów pozostaje macierz, więc zgodność dwóch śladów oznacza powtarzalność, nie poprawność. Wcześniejsze 231 wykonań Cargo należy do A–C i nie jest ponownie doliczane. K2/K3, testy niezależnych stosów, pełny SDL, sprzęt, pomiary nowych produktów oraz [kontrola katalogów](LOCALIZATION.md) są planowane.

W kontroli etapu D wyrenderowano 36 dokumentów (Pandoc GFM) i sprawdzono 154 wystąpienia lokalnych odnośników, komplet indeksu oraz identyfikatory COMP, LOC i DEC. Program wyodrębniony z Markdown odtworzył oba ślady. Potwierdzono sumy czterech PDF i brak zmian w głównym README oraz drzewach S/T.
