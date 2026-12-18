# Weryfikacja

## Aplikacje

[Próba dwóch procesów](../scripts/smoke.py) łączy dwa klienty TCP przez lokalny przekaźnik KISS. Sprawdza zestawienie sesji, obie wiadomości i zakończenie. W upr-tnc testy obejmują port 12, utratę połączenia, izolację generacji, krótkie zapisy, WouldBlock, obie granice kolejki i pseudoterminal Linux. Testy Python symulują GATT.

Lokalnie na Linux w Chromium uruchomiono Station, przełączono panel na PL, ustawiono testowy TCP i beacon do TEST-2 z interwałem 30 s. Odebrano TestBeacon na gnieździe i potwierdzono wyłączenie w panelu. Brak prób RF. [Powtórzenie prób](MANUAL-TESTS.md).

## Etap 2 — 2026-12-16

Wykonać kontrole z [workflow](../.github/workflows/engine.yml). Lokalnie 53 testy bez pominięć, w tym [kontekst](../crates/upr-engine/tests/context.rs), [COMP](../crates/upr-engine/tests/comp.rs), [C4/C5 i limity](../crates/upr-engine/tests/link.rs) oraz [pełne sesje](../crates/upr-engine/tests/virtual_session.rs). Wirtualny KISS przenosi m.in. 256 B w pięciu segmentach po XID z N1=64, odpowiedź OK i DISC/UA. Próby strat, powtórzeń, zawijania i czasu bez opóźnień systemowych.

Próba niezależna offline — [Dire Wolf eda1383](https://github.com/wb2osz/direwolf/commit/eda1383f5fa9d8ba3cb27f99db1d2c79494404c9) na Linux x86_64. Tymczasowy adapter zastąpił zegar, kolejkę medium i aplikację. Oryginalne ax25_link.c, ax25_pad.c, ax25_pad2.c, xid.c i dlq.c, ramki bez FCS przez ax25_from_frame i lm_data_indication, odpowiedzi przez ax25_pack. UPR LOCAL inicjował połączenie z REMOTE. Sprawdzono dostarczenie PID F0 z kolejnym numerem modulo 256 i bajtami C0 DB w server_rec_conn_data. Zaliczone 16/16 I po SABM i 256/256 I po SABME, po dwa zawinięcia, RR po każdej ramce, V(A)=V(S), zamknięcie DISC/UA. Adapter nie jest częścią repozytorium ani CI. Próba nie obejmuje danych I w odwrotnym kierunku, strat, wielu niepotwierdzonych I, XID, C6, SREJ, KISS, audio ani sprzętu.

## Poprawki PR #2 po e30009a

Lokalnie 19 testów (5 jednostkowych, 7 AX.25 i 7 strumieniowych), bez pominięć. Zachowano bajty wzorców. K2 zgłasza dodatkowo InvalidEscape(01) przed danymi 41 42 i kolejnym pakietem 43. [Regresje](../crates/upr-engine/tests/stream.rs) obejmują każdy podział uszkodzonej sekwencji, powrót z funkcji odbiorcy, błąd między pakietami, ogon odczytu zakończony FESC i przepełnienie przy niezależnym odbiorze na drugim interfejsie. Test z limitem 32 bajtów i kolejnym 1 MiB bez FEND potwierdza jeden Overflow, stałą pojemność bufora i odbiór po FEND. To kontrola bufora dekodera, nie pomiar RSS.

[Poprzednie CI e30009a](https://github.com/SP5ME/Ultimate-Packet-Radio/actions/runs/49819088419) miało anulowane zadanie macOS po oczekiwaniu na runner. Nie zaliczono go. Wynik aktualnego SHA sprawdzać w [PR #2](https://github.com/SP5ME/Ultimate-Packet-Radio/pull/2).

## upr-engine — zadanie 1, 2026-12-16

Z korzenia repozytorium wykonać [pięć poleceń odbioru](FIRST-TASK.md) z sekcji 4. Lokalnie na Debianie 13 x86_64 z Rust 1.88.0 przeszły formatowanie, Clippy z odmową ostrzeżeń, budowa wszystkich celów i 15 testów (4 jednostkowe, 7 AX.25, 4 strumieniowe, 0 pominiętych). [Przykład](../crates/upr-engine/examples/virtual_link.rs) zwrócił `rounds=1 endpoints=REMOTE,LOCAL port=12 type=UI pid=F0 payload=41C0DB verified=true`.

- [AX-01–03](../crates/upr-engine/tests/ax25.rs) porównują kodowanie i dekodowanie z ręcznie wyprowadzonymi bajtami. Dodatkowo sprawdzono 32 896 kombinacji N(S), N(R) i P/F w obu trybach. Zmiana pierwszego bajtu wzorca AX-01 z 98 na 9A (hex) i `cargo test --locked --test ax25 ax01_ui_and_u_controls` dały jeden błąd, kod 101. Po cofnięciu zmiany ponowiono cały zestaw z powodzeniem.
- [INT-01, K-01 i VT-01](../crates/upr-engine/tests/stream.rs) obejmują podziały strumienia, sąsiednie pakiety, escape, kierunek, limity, izolację par i rozłączenie. [Pomiary](RESOURCE-REQUIREMENTS.md) wykonano poza testami.
- [GitHub Actions dla fe8a42f](https://github.com/SP5ME/Ultimate-Packet-Radio/actions/runs/49810855785) potwierdziły sukces budowy, testów i przykładu na Ubuntu 24.04, Windows 2022 i macOS 15 oraz formatu i Clippy na Linux. Statusy pochodzą z API zadań. Pobieranie archiwum logów zwróciło HTTP 403, więc nie potwierdzono niezależnie architektur runnerów ani liczników testów z ich stdout.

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

## Kontrola licencji w PR #2

Z korzenia uruchomić `python3 scripts/check-license.py` (Python 3.11+, Git i Cargo). [Skrypt](../scripts/check-license.py) na Linux sprawdza sumę pełnego tekstu GPLv3 po normalizacji CRLF, licencję workspace, efektywne metadane pakietów i nagłówki SPDX własnych plików. Nie ocenia praw do importu ani zgodności cudzych licencji.

## PR #5

Test dwóch procesów korzysta z dwóch niezależnych par gniazd TCP (porty KISS 0 i 12), tego samego znaku korespondenta i dwóch sesji. Sprawdza liczniki zapisu i ACK oraz wysyłkę po rozłączeniu pierwszej sesji. Osobne regresje sprawdzają stary skrót hasła i wymianę publicznego hasła poprzednika. W Chromium na Linux sprawdzono logowanie, zmianę hasła, usunięcie operator.initial i serializację ścieżki BLE w formularzu. Zdalne usługi, GUI w instalatorach i sprzęt wymagają niezależnych prób.

Budżet danych sesji to 8 MiB na instancję silnika (osobne instancje dla operatora i opcjonalnego MailBox). Bufory KISS mają osobny limit 65536 oczekujących bajtów i 512 ramek na strumień, do 10 interfejsów w profilu. Te wartości nie ograniczają całego RSS, metadanych, buforów systemu, GUI, przejściowych zdarzeń ani pamięci potrzebnej do weryfikacji Argon2id.
