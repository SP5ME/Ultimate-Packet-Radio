# Stabilizacja Station i Terminala

Lokalny [prototyp UPRtnc dla Windows x64](../apps/uprtnc/README.md) korzysta z własnego silnika Rust i wspólnego kodeka KISS. Tor WinMM sprawdzono na wirtualnym kablu dla Bell 202 i obu ról Bell 103. Wersja z Dire Wolf pozostaje w historii jako odniesienie. Otwarte są testy PTT RTS/DTR na sprzęcie, CAT i pomiary odporności odbioru na zakłócenia.

Wersja v0.1.7 obejmuje Mail Beacon, poprawki ustawień i dostęp do panelu Station przez LAN po świeżej instalacji. Zobacz [historię zmian](CHANGELOG.md#v017).

**Następny krok** — [próby właściciela](MANUAL-TESTS.md). Po zgłoszeniu odtwórz błąd na wskazanej wersji, dodaj regresję i popraw tylko właściwy komponent. Bez dużej przebudowy, scalania i wydania.

Do potwierdzenia pozostają instalatory, sprzęt i SBC, integracje zewnętrzne, EN/PL, ergonomia i pełna zgodność AX.25. Nie przeniesiono aktualizatora poprzedniej generacji. [Decyzje i ryzyka](REGISTER.md) · [Wyniki prób](TESTING.md).

Wybór TNC w obu aplikacjach obejmuje Serial/USB, natywne BLE i test TCP. Do sprawdzenia na sprzęcie według MANUAL-TESTS.md.

Właściciel potwierdził na Windows (967acdf) połączenie BLE z Radtelem Ferrite i wymianę wiadomości z BBS. Nie obejmuje to testu proxy.
TNC Proxy w obu aplikacjach jest własną implementacją inspirowaną [opisem SQ5T](https://github.com/sq5t/tnc-proxy#readme). Właściciel dopuścił LAN po osobnym włączeniu. Próba z drugim komputerem i fizycznym TNC pozostaje otwarta.
