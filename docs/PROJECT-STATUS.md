# Stabilizacja Station i Terminala

SP5ME przyjął raport modernizacji. [PR #5](https://github.com/SP5ME/Ultimate-Packet-Radio/pull/5) pozostaje otwarty na `feature/complete-apps`. Dla wersji testowej `a05981e` przeszło 13/13 zadań GitHub Actions. [Pakiety i źródła](BUILD-RELEASE.md).

**Następny krok** — [próby właściciela](MANUAL-TESTS.md). Po zgłoszeniu odtwórz błąd na wskazanej wersji, dodaj regresję i popraw tylko właściwy komponent. Bez dużej przebudowy, scalania i wydania.

Do potwierdzenia pozostają instalatory, sprzęt i SBC, integracje zewnętrzne, EN/PL, ergonomia i pełna zgodność AX.25. Nie przeniesiono aktualizatora poprzedniej generacji. [Decyzje i ryzyka](REGISTER.md) · [Wyniki prób](TESTING.md).

Wybór TNC w obu aplikacjach obejmuje Serial/USB, natywne BLE i test TCP. Do sprawdzenia na sprzęcie według MANUAL-TESTS.md.

Właściciel potwierdził na Windows (967acdf) połączenie BLE z Radtelem Ferrite i wymianę wiadomości z BBS. Nie obejmuje to testu proxy.
TNC Proxy w obu aplikacjach jest własną implementacją inspirowaną [opisem SQ5T](https://github.com/sq5t/tnc-proxy#readme). Właściciel dopuścił LAN po osobnym włączeniu. Próba z drugim komputerem i fizycznym TNC pozostaje otwarta.
