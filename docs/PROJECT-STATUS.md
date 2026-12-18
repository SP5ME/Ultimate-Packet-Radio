# Stabilizacja Station i Terminala

[PR #5](https://github.com/SP5ME/Ultimate-Packet-Radio/pull/5) scalony jako `fa59662`. [Wydania testowe](https://github.com/SP5ME/Ultimate-Packet-Radio/releases) obejmują Station dla trzech architektur i Terminal dla trzech systemów. Poprawki Monitora `766cf05` opublikowano osobno dla Windows. [Instalator Station i README](https://github.com/SP5ME/Ultimate-Packet-Radio/pull/6) · [Monitor EN/PL](https://github.com/SP5ME/Ultimate-Packet-Radio/pull/7).

**Następny krok** — [próby właściciela](MANUAL-TESTS.md). Po zgłoszeniu odtwórz błąd na wskazanej wersji, dodaj regresję i popraw tylko właściwy komponent. Bez dużej przebudowy, scalania i wydania.

Do potwierdzenia pozostają instalatory, sprzęt i SBC, integracje zewnętrzne, EN/PL, ergonomia i pełna zgodność AX.25. Nie przeniesiono aktualizatora poprzedniej generacji. [Decyzje i ryzyka](REGISTER.md) · [Wyniki prób](TESTING.md).

Wybór TNC w obu aplikacjach obejmuje Serial/USB, natywne BLE i test TCP. Do sprawdzenia na sprzęcie według MANUAL-TESTS.md.

Właściciel potwierdził na Windows (967acdf) połączenie BLE z Radtelem Ferrite i wymianę wiadomości z BBS. Nie obejmuje to testu proxy.
TNC Proxy w obu aplikacjach jest własną implementacją inspirowaną [opisem SQ5T](https://github.com/sq5t/tnc-proxy#readme). Właściciel dopuścił LAN po osobnym włączeniu. Próba z drugim komputerem i fizycznym TNC pozostaje otwarta.
