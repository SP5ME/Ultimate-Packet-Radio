# Stabilizacja Station i Terminala

Wspólne wydanie v0.1.5 obejmuje [instalator Station i README](https://github.com/SP5ME/Ultimate-Packet-Radio/pull/6) oraz [poprawki Monitora EN/PL](https://github.com/SP5ME/Ultimate-Packet-Radio/pull/7). Oba PR scalono do main. [Pakiety i źródła](https://github.com/SP5ME/Ultimate-Packet-Radio/releases/tag/v0.1.5).

Świeża instalacja Station tworzy konto `admin` z hasłem `packet` i pozwala zmienić je w panelu. Ponowna instalacja z zachowanymi danymi używa istniejącego konta. Próba na komputerze właściciela wymaga pakietu z tą zmianą.

**Następny krok** — [próby właściciela](MANUAL-TESTS.md). Po zgłoszeniu odtwórz błąd na wskazanej wersji, dodaj regresję i popraw tylko właściwy komponent. Bez dużej przebudowy, scalania i wydania.

Do potwierdzenia pozostają instalatory, sprzęt i SBC, integracje zewnętrzne, EN/PL, ergonomia i pełna zgodność AX.25. Nie przeniesiono aktualizatora poprzedniej generacji. [Decyzje i ryzyka](REGISTER.md) · [Wyniki prób](TESTING.md).

Wybór TNC w obu aplikacjach obejmuje Serial/USB, natywne BLE i test TCP. Do sprawdzenia na sprzęcie według MANUAL-TESTS.md.

Właściciel potwierdził na Windows (967acdf) połączenie BLE z Radtelem Ferrite i wymianę wiadomości z BBS. Nie obejmuje to testu proxy.
TNC Proxy w obu aplikacjach jest własną implementacją inspirowaną [opisem SQ5T](https://github.com/sq5t/tnc-proxy#readme). Właściciel dopuścił LAN po osobnym włączeniu. Próba z drugim komputerem i fizycznym TNC pozostaje otwarta.
