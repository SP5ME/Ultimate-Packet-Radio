# Centralny rejestr

Wszystkie wpisy są **otwarte**. P1 wymaga rozstrzygnięcia przed wykorzystaniem danego komponentu lub deklaracją zgodności, P2 przed zatwierdzeniem danej funkcji lub poziomu wsparcia. Priorytet opisuje kolejność analizy. Decyzje zatwierdza SP5ME. Zamykając wpis dodać datę, uzasadnienie, dowód i odsyłacz do wyniku. Nie używać ponownie ID.

## Decyzje

[Warianty, koszty, zalety i konsekwencje](decisions/README.md). Warunek zamknięcia każdej pozycji obejmuje zapis wyboru właściciela.

ID | Priorytet | Pytanie | Materiał do decyzji
---|---|---|---
DEC-001 | P1 | Workspace i niezależne produkty | Grafy i osobne budowy
DEC-002 | P1 | Granice modułów, zegar i wykonanie | Koszt zależności i pomiary czasu
DEC-003 | P1 | Wybór A/B/C, kolejność i sporne interpretacje AX.25 | Macierz i próby COMP
DEC-004 | P1 | Transporty i model profili | Dwa profile i strumień wirtualny
DEC-005 | P2 | Biblioteka BLE | HW-001/002 i ocena licencji
DEC-006 | P1 | API i lokalne IPC | Model dostępu i próby izolacji
DEC-007 | P2 | Trwałość i import | Test przerwania i retencji
DEC-008 | P2 | GUI i sposób realizacji obowiązkowych LOC | Próby porównawcze pulpitów
DEC-009 | P2 | Systemy, minima i SBC | Pomiary oraz rzeczywiste instalacje
DEC-010 | P2 | GitHub Actions i wersjonowanie | Osobne zestawy kontrolne
DEC-011 | P1 | Macierz funkcji, migracja i pierwsze wydanie | Porównanie S/T oraz lista odroczeń
DEC-012 | P1 | Konta, sekrety i migracja | Ocena pracy offline i kosztu na SBC

## Zgodność i ryzyko

ID | Priorytet | Problem i skutek | Warunek zamknięcia
---|---|---|---
COMP-001 | P1 | UA i zwolnienie slotu przy DISC podczas SABM | R C4.2 DM i stan 1, porównać kierunek odwrotny
COMP-002 | P1 | Po UA 128 zamiast 64 B, przed SABM poprawnie na tej samej drodze | W obu kierunkach żadna I powyżej N1
COMP-003 | P1 | Odpowiadający partner busy traci sesję | Poprawny T3 i wznowienie RR
COMP-004 | P1 | Niedozwolone dane U przyjęte | Walidacja zależna od typu i stanu
COMP-005 | P2 | TEST bez echa | Potwierdzony profil, wektor TEST
COMP-006 | P1 | Ograniczenia wielu dróg i PID 08 | Osobne wyniki sesji i C6, jawny zakres
RISK-001 | P1 | Duplikacja powoduje rozbieżne poprawki | Jeden test wspólnej implementacji i dwa adaptery
RISK-002 | P1 | Blokowanie pętli i pamięć na SBC | HW-003, limity i test pełnego dysku
RISK-003 | P1 | Dane operatora i nieuprawnione działania | Testy z SECURITY oraz DEC-012
RISK-004 | P2 | Pomylenie pakietów i tożsamości aktualizacji | Próby aktualizacji i odrzucenia obcego artefaktu
RISK-005 | P1 | COMP-002c potwierdza przenikanie XID. Obniżenie N1 po zakolejkowaniu niezweryfikowane | Dwie drogi i zmiana N1 przy oczekujących danych
LIC-001 | P1 | Nieustalona licencja G i pochodzenie składników | SP5ME potwierdza prawa, licencję i wymagane noty przed importem
VERIFY-001 | P1 | Odczytano V J R K. Sporne XID, C6, SREJ i status rewizji | Zweryfikować erraty i formalny status, ustalić warianty interoperacyjności z właścicielem
VERIFY-002 | P2 | Brak niezależnych wyników YAPP i interoperacyjności | Źródło YAPP oraz zapis prób z drugim stosem
VERIFY-003 | P2 | Brak potwierdzenia GUI i artefaktów CI | Wyniki z właściwych runnerów, instalacji i rzeczywistych paczek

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
