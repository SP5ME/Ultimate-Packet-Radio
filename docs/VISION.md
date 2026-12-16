# Wizja Ultimate Packet Radio

SP5ME rozwija ekosystem do krótkofalarskiej komunikacji packet radio. Operator ma móc korzystać z tych samych procedur radiowych na pulpicie oraz na autonomicznej stacji. Odłączenie przeglądarki nie powinno zrywać sesji Station. Terminal musi działać lokalnie bez Station.

Wspólne protokoły Rust mają być sprawdzalne przez zapis sekwencji ramek i czasu bez radia. Kryterium powodzenia stanowią zgodność z właściwą specyfikacją, wymiana danych z niezależnym partnerem, izolacja awarii i przewidywalne zużycie zasobów SBC.

Jeden opiekun powinien móc poprawić błąd protokołu w jednym miejscu i potwierdzić zachowanie obu produktów. Zachować nazwy, identyfikację wizualną i otwartość na kolejne narzędzia oraz urządzenia. Nowa granica modułu wymaga konkretnego użytkownika lub problemu testowego. [Produkty](PRODUCTS.md) · [Kolejność](ROADMAP.md).
