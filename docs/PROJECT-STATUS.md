# Stabilizacja Station i Terminala

Wersja v0.1.7 obejmuje Mail Beacon, poprawki ustawień i dostęp do panelu Station przez LAN po świeżej instalacji. Zobacz [historię zmian](CHANGELOG.md#v017).

Świeża instalacja usługi Station ustawia nasłuch WWW na `0.0.0.0:8080`. Aktualizacja zachowuje adres z istniejącego `web.conf`. Do późniejszego zaprojektowania pozostaje filtr adresów źródłowych w ustawieniach WWW, z próbą dostępu z adresu dozwolonego i spoza listy oraz sposobem lokalnego odzyskania dostępu po zmianie reguł.

**Następny krok** — [próby właściciela](MANUAL-TESTS.md). Po zgłoszeniu odtwórz błąd na wskazanej wersji, dodaj regresję i popraw tylko właściwy komponent. Bez dużej przebudowy, scalania i wydania.

Do potwierdzenia pozostają instalatory, sprzęt i SBC, integracje zewnętrzne, EN/PL, ergonomia i pełna zgodność AX.25. Nie przeniesiono aktualizatora poprzedniej generacji. [Decyzje i ryzyka](REGISTER.md) · [Wyniki prób](TESTING.md).

Wybór TNC w obu aplikacjach obejmuje Serial/USB, natywne BLE i test TCP. Do sprawdzenia na sprzęcie według MANUAL-TESTS.md.

Właściciel potwierdził na Windows (967acdf) połączenie BLE z Radtelem Ferrite i wymianę wiadomości z BBS. Nie obejmuje to testu proxy.
TNC Proxy w obu aplikacjach jest własną implementacją inspirowaną [opisem SQ5T](https://github.com/sq5t/tnc-proxy#readme). Właściciel dopuścił LAN po osobnym włączeniu. Próba z drugim komputerem i fizycznym TNC pozostaje otwarta.
