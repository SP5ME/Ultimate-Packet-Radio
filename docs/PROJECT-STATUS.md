# Stabilizacja Station i Terminala

Wersja v0.1.7 obejmuje Mail Beacon, poprawki ustawień i dostęp do panelu Station przez LAN po świeżej instalacji. Zobacz [historię zmian](CHANGELOG.md#v017).

Terminal szybciej wyświetla wiadomości w otwartej sesji. W 16 próbach KISS TCP na loopback z Chromium mediana od dostarczenia ramki do historii sesji spadła z 845 do 155 ms, a maksimum z 1808 do 285 ms. Pomiar obejmował host Terminala bez Tauri i symulowany TNC. Kolejna próba właściciela obejmuje BLE i UZ7HO SoundModem.

W Terminalu i Station język, aktualizacje i statystyki są w zakładce Aplikacja. Tożsamość jest w zakładce Stacja, powiadomienia mają własną zakładkę, a ustawienia serwera Station są w WWW.

**Następny krok** — [próby właściciela](MANUAL-TESTS.md). Po zgłoszeniu odtwórz błąd na wskazanej wersji, dodaj regresję i popraw tylko właściwy komponent. Bez dużej przebudowy, scalania i wydania.

Do potwierdzenia pozostają instalatory, sprzęt i SBC, integracje zewnętrzne, EN/PL, ergonomia i pełna zgodność AX.25. Nie przeniesiono aktualizatora poprzedniej generacji. [Decyzje i ryzyka](REGISTER.md) · [Wyniki prób](TESTING.md).

Wybór TNC w obu aplikacjach obejmuje Serial/USB, natywne BLE i test TCP. Do sprawdzenia na sprzęcie według MANUAL-TESTS.md.

Właściciel potwierdził na Windows (967acdf) połączenie BLE z Radtelem Ferrite i wymianę wiadomości z BBS. Nie obejmuje to testu proxy.
KISS Proxy w obu aplikacjach jest własną implementacją inspirowaną [opisem SQ5T](https://github.com/sq5t/tnc-proxy#readme). Właściciel dopuścił LAN po osobnym włączeniu. Próba z drugim komputerem i fizycznym TNC pozostaje otwarta.
