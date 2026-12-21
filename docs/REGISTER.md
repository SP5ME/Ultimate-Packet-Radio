# Centralny rejestr

SP5ME zaakceptował fundamenty A–D i zatwierdził kierunek dziewięciu decyzji. Trzy odroczył. Źródłem jest dyspozycja właściciela po raporcie D dla PR #1, zapisana 2026-12-16. Szczegóły implementacji, interpretacje normatywne i testy pozostają otwarte. Pozostałe wpisy poniżej są otwarte. P1 wymaga rozstrzygnięcia przed wykorzystaniem danego komponentu lub deklaracją zgodności, P2 przed zatwierdzeniem danej funkcji lub poziomu wsparcia. Priorytet opisuje kolejność analizy. Decyzje zatwierdza SP5ME. Zamykając wpis dodać datę, uzasadnienie, dowód i odsyłacz do wyniku. Nie używać ponownie ID.

2026-12-16, etap 2 — COMP-001–006 zaliczone w zakresie [wektorów regresji](PROTOCOL-COMPLIANCE.md) nowego silnika. Opisy poniżej dotyczą usterek poprzedników. Otwarte pozostają pełna macierz SDL, interoperacyjność rozszerzeń, VERIFY-001 i sprzęt. RISK-005 ma test izolacji oraz test zmiany limitu przy danych oczekujących i już wysłanych.

## Decyzje

[Warianty, koszty, zalety i konsekwencje](decisions/README.md). Status obejmuje wyłącznie kierunek w trzeciej kolumnie.

ID | Status SP5ME | Zakres | Pozostało do ustalenia
---|---|---|---
DEC-001 | Kierunek zatwierdzony | Cargo Workspace i niezależne produkty | Grafy zależności, szczegóły budowy i wydawania
DEC-002 | Kierunek zatwierdzony | Moduły wspólnego Engine, jawna własność stanu i ograniczone kolejki | Runtime, pomiary czasu i granice pakietów
DEC-003 | Kierunek zatwierdzony | Wariant B. Przeprojektować maszynę stanów, zachować tylko sprawdzone części | Interpretacje SDL, okna, XID, C6, izolacja dróg, COMP i prawa do kodu
DEC-004 | Kierunek zatwierdzony | Kodek na strumień i wiele profili BLE | Kontrakty adapterów i próby dwóch profili
DEC-005 | Odroczona | Biblioteka BLE | Wrócić przy porównaniu backendów BLE, HW-001/002 i licencji
DEC-006 | Kierunek zatwierdzony | Typowane polecenia, WWW Station i lokalne IPC Terminala | Wybór mechanizmu i próby izolacji
DEC-007 | Odroczona | Trwałość i import | Wrócić przed implementacją trwałych danych i migracji
DEC-008 | Odroczona | GUI i technologia lokalizacji | Wrócić przy wyborze pulpitu. LOC pozostaje wymagane
DEC-009 | Kierunek zatwierdzony | Stopniowe potwierdzanie platform według dowodów | Minima, pomiary SBC i instalacje
DEC-010 | Kierunek zatwierdzony | GitHub Actions, wspólne kontrole PR i niezależne wydania | Macierze, narzędzia, wersje i artefakty
DEC-011 | Kierunek zatwierdzony | Etapowanie funkcji i jawny raport migracji | Dokładna zawartość wydań i zakres importu
DEC-012 | Kierunek zatwierdzony | Lokalne ustanowienie dostępu Station i utrzymywane haszowanie | Biblioteka, parametry, odzyskiwanie i koszt SBC

## Zgodność i ryzyko

ID | Priorytet | Problem i skutek | Warunek zamknięcia
---|---|---|---
COMP-001 | P1 | UA i zwolnienie slotu przy DISC podczas SABM | R C4.2 DM i stan 1, porównać kierunek odwrotny
COMP-002 | P1 | Po UA 128 zamiast 64 B, przed SABM poprawnie na tej samej drodze | W obu kierunkach żadna I powyżej N1
COMP-003 | P1 | Odpowiadający partner busy traci sesję | Poprawny T3 i wznowienie RR
COMP-004 | P1 | Niedozwolone dane U przyjęte | Walidacja zależna od typu i stanu, [kontekst błędu AX.25](API.md)
COMP-005 | P2 | TEST bez echa | Potwierdzony profil, wektor TEST
COMP-006 | P1 | Ograniczenia wielu dróg i PID 08 | Osobne wyniki sesji i C6, jawny zakres
RISK-001 | P1 | Duplikacja powoduje rozbieżne poprawki | Jeden test wspólnej implementacji i dwa adaptery
RISK-002 | P1 | Blokowanie pętli i pamięć na SBC | HW-003, limity i test pełnego dysku
RISK-003 | P1 | Dane operatora i nieuprawnione działania | Testy z SECURITY oraz DEC-012
RISK-004 | P2 | Pomylenie pakietów i tożsamości aktualizacji | Próby aktualizacji i odrzucenia obcego artefaktu
RISK-005 | P1 | COMP-002c potwierdza przenikanie XID. Obniżenie N1 po zakolejkowaniu niezweryfikowane | Dwie drogi i zmiana N1 przy oczekujących danych, [osobne limity RX/TX](API.md)
LIC-001 | P1 | [GPL-3.0-only](LICENSING.md) zatwierdzona przez SP5ME 2026-12-16 dla własnego kodu, w zadaniu 1 brak importu. Otwarte pochodzenie pozostałych składników | SP5ME potwierdza prawa, licencję i wymagane noty przed importem
VERIFY-001 | P1 | Odczytano V J R K. Sporne XID, C6, SREJ i status rewizji | Zweryfikować erraty i formalny status, ustalić warianty interoperacyjności z właścicielem
VERIFY-002 | P2 | Brak niezależnych wyników YAPP i interoperacyjności | Źródło YAPP oraz zapis prób z drugim stosem
VERIFY-003 | P2 | Brak potwierdzenia GUI i artefaktów CI | Wyniki z właściwych runnerów, instalacji i rzeczywistych paczek

## Prace odłożone

### Filtr dostępu do panelu WWW Station

- W **Ustawienia → WWW** zaplanować opcjonalną listę dozwolonych źródłowych adresów IP i podsieci CIDR. Pozostawienie filtra wyłączonego zachowuje dostęp po świeżej instalacji i po aktualizacji starszej konfiguracji.
- Sprawdzać adres źródłowy połączenia po stronie serwera. Dostęp przez reverse proxy rozpatrzyć osobno, w tym sposób wskazywania zaufanych proxy. Filtr działa razem z logowaniem operatora.
- Sprawdzać składnię wpisów przed zapisem i opisać odzyskanie dostępu przez lokalną konsolę po błędnej konfiguracji.
- Przed odbiorem sprawdzić dostęp do panelu i API z adresów dozwolonych i spoza listy, zachowanie po restarcie i aktualizacji oraz sposób odzyskania dostępu.

## Weryfikacja sprzętowa

ID | Priorytet | Niezweryfikowane | Warunek zamknięcia
---|---|---|---
HW-001 | P1 | RT-950 Pro z Ferrite | Ślad GATT, KISS, UI i pełnej sesji w obie strony
HW-002 | P2 | Drugi profil BLE, Windows/Linux/macOS | Osobne RX/TX, parowanie, fragmentacja, utrata i powrót
HW-003 | P1 | Raspberry Pi i inne SBC | Pomiary z RESOURCE-REQUIREMENTS i zatwierdzony budżet
HW-004 | P2 | TNC Serial/USB i TCP | Zanik zasilania, reconnect i izolacja drugiego portu
HW-005 | P2 | Desktop na deklarowanych CPU | Instalacja, dostępność, powiadomienia i aktualizacja per wariant

Dowody są w [audycie](AX25-AUDIT.md), [wynikach](TESTING.md), [licencjach](LICENSING.md) i [analizie BLE](BLE.md).

Etap D potwierdził obserwacje S/T z [wektorów](TEST-VECTORS.md). Wpisy COMP pozostają otwarte jako warunki odbioru przyszłego silnika. Nie naprawiano danych referencyjnych. [Wymagany profil](AX25-PROFILE.md), [lokalizacja](LOCALIZATION.md) i [lekkość](RESOURCE-REQUIREMENTS.md) są wymaganiami SP5ME. Otwarty pozostaje sposób ich realizacji.
