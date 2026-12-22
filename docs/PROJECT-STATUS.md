# Stabilizacja Station i Terminala

Lokalny [prototyp UPRtnc dla Windows x64](../apps/uprtnc/README.md) uruchamia osobny backend Dire Wolf 1.8.1 z backportem poprawki KISS. Zakres obejmuje Bell 202, obie role Bell 103, KISS na loopback z jednym mapowaniem portu logicznego i PTT RTS/DTR. CAT, sprzęt i docelowa [architektura DSP](decisions/UPRTNC-AFSK.md) pozostają otwarte.

Wersja v0.1.7 obejmuje Mail Beacon, poprawki ustawień i dostęp do panelu Station przez LAN po świeżej instalacji. Zobacz [historię zmian](CHANGELOG.md#v017).

**Następny krok** — [próby właściciela](MANUAL-TESTS.md). Po zgłoszeniu odtwórz błąd na wskazanej wersji, dodaj regresję i popraw tylko właściwy komponent. Bez dużej przebudowy, scalania i wydania.

Do potwierdzenia pozostają instalatory, sprzęt i SBC, integracje zewnętrzne, EN/PL, ergonomia i pełna zgodność AX.25. Nie przeniesiono aktualizatora poprzedniej generacji. [Decyzje i ryzyka](REGISTER.md) · [Wyniki prób](TESTING.md).

Wybór TNC w obu aplikacjach obejmuje Serial/USB, natywne BLE i test TCP. Do sprawdzenia na sprzęcie według MANUAL-TESTS.md.

Właściciel potwierdził na Windows (967acdf) połączenie BLE z Radtelem Ferrite i wymianę wiadomości z BBS. Nie obejmuje to testu proxy.
TNC Proxy w obu aplikacjach jest własną implementacją inspirowaną [opisem SQ5T](https://github.com/sq5t/tnc-proxy#readme). Właściciel dopuścił LAN po osobnym włączeniu. Próba z drugim komputerem i fizycznym TNC pozostaje otwarta.
