# Stabilizacja Station i Terminala

Na `dev` dodano wspólny konfigurator pierwszego uruchomienia i opcjonalny poradnik EN/PL, z pomijaniem i ponownym otwieraniem w Aplikacja → Konfiguracja. Stan jest zapisywany w profilu, nowe transporty pozostają wyłączone. Poprawiono hook dezinstalacji Windows oraz blokadę migracji po usunięciu danych. [Zakres, decyzje i ograniczenia](ONBOARDING.md). Testy obu wariantów runtime i przeglądarki wykonano na Linux; natywna próba dezinstalatora Windows pozostaje do odbioru. Bez wydania i bez scalenia do `main`.

Lokalny [prototyp UPRtnc dla Windows x64](../apps/uprtnc/README.md) korzysta z własnego silnika Rust i wspólnego kodeka KISS. Tor WinMM sprawdzono na wirtualnym kablu dla Bell 202 i obu ról Bell 103. Wersja z Dire Wolf pozostaje w historii jako odniesienie. Otwarte są testy PTT RTS/DTR na sprzęcie, CAT i pomiary odporności odbioru na zakłócenia.

Wersja v0.1.7 obejmuje Mail Beacon, poprawki ustawień i dostęp do panelu Station przez LAN po świeżej instalacji. Zobacz [historię zmian](CHANGELOG.md#v017).

**Następny krok** — [próby właściciela](MANUAL-TESTS.md). Po zgłoszeniu odtwórz błąd na wskazanej wersji, dodaj regresję i popraw tylko właściwy komponent. Bez dużej przebudowy, scalania i wydania.

Etap I stabilizacji AX.25 dla wspólnego silnika jest zaimplementowany lokalnie. Dodano regresje dla zbiorczego RR, anulowania oczekującego RR po REJ i zachowania granicy okna. Pełny zestaw `upr-engine` (71 testów) przeszedł w izolowanym manifeście offline; kontrola licencji GPL-3.0-only i statyczne kontrole assetów także przeszły. Test workspace nadal wymaga rozwiązania lokalnej rozbieżności cache `serde_json` oraz braku `argon2` względem dostępnych zależności.

Stabilizacja AX.25 została wznowiona na podstawie anonimowego śladu interoperacyjności. Silnik nie wymusza już RR wyłącznie z powodu krótkiego pola danych. Potwierdzenie nadal jest natychmiastowe przy P=1, luce, PID segmentacji lub granicy okna, a pozostałe RR są kumulowane przez T2. Dodano regresje krótkich ramek, pojedynczego aktywnego REJ, pełnego okna 7 ramek, zawinięcia modulo 8 oraz wielu luk SREJ. `cargo test -p upr-engine` przechodzi: 13 testów jednostkowych, 7 AX.25, 7 COMP, 3 kontekstu, 32 C4/C5, 7 strumieniowych i 2 sesji wirtualnych. Pełna interoperacyjność REJ/SREJ i próba sprzętowa pozostają otwarte.

Etap II obejmuje wspólny monitor WWW: ukrywanie monitora nie zatrzymuje rejestracji ramek, a wysokość obszaru można zmieniać i zapamiętać lokalnie. Nazwa ustawień interfejsu została doprecyzowana do „Interfejs TNC KISS”. W Terminalu grupa powiadomień ma jawną kontrolkę rozwijania, a wygląd Terminala i monitora można niezależnie ustawić lokalnie (krój, rozmiar, interlinia i kolor tekstu). Test przeglądarkowy pozostaje do wykonania po zbudowaniu wariantu runtime.

Do potwierdzenia pozostają instalatory, sprzęt i SBC, integracje zewnętrzne, test przeglądarkowy oraz pełna zgodność AX.25. Nie przeniesiono aktualizatora poprzedniej generacji. [Decyzje i ryzyka](REGISTER.md) · [Wyniki prób](TESTING.md).

Wybór TNC w obu aplikacjach obejmuje Serial/USB, natywne BLE i test TCP. Do sprawdzenia na sprzęcie według MANUAL-TESTS.md.

Właściciel potwierdził na Windows (967acdf) połączenie BLE z Radtelem Ferrite i wymianę wiadomości z BBS. Nie obejmuje to testu proxy.
TNC Proxy w obu aplikacjach jest własną implementacją inspirowaną [opisem SQ5T](https://github.com/sq5t/tnc-proxy#readme). Właściciel dopuścił LAN po osobnym włączeniu. Próba z drugim komputerem i fizycznym TNC pozostaje otwarta.
