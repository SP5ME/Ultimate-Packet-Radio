# Wymagania i ślad weryfikacji

Źródło stanowią [sekcje 3–19 SP5ME](OWNER-BRIEF.md) z późniejszymi uzupełnieniami. Poniższe wymagania są obowiązkowe dla kierunku projektu. Zakres poszczególnych wydań pozostaje otwarty. Stan implementacji wszystkich pozycji nowej generacji jest „nierozpoczęta”. Przy wdrożeniu dopisać odnośnik do kodu, testu i wyniku dla danego ID. Nie zmieniać numeracji po odroczeniu funkcji.

ID | Odpowiedzialność i wymaganie | Kryterium weryfikacji
---|---|---
REQ-CORE-01 | Jeden niezależny od GUI silnik Rust z typowanymi poleceniami, zdarzeniami i stanem | Budowa bez GUI i powtórzenie scenariusza z wirtualnym TNC
REQ-CORE-02 | Izolacja wielu łączy, portów i sesji | Awaria jednej drogi nie narusza danych i timerów drugiej
REQ-AX25-01 | Format ramek i adresacja | Wektory rozdziałów 3–4 A
REQ-AX25-02 | Tryby, maszyny stanów i błędy | Macierz przejść oraz COMP-001, 004, 005
REQ-AX25-03 | Parametry XID właściwe dla profilu | Test obu kierunków COMP-002
REQ-AX25-04 | Sekwencje, kontrola przepływu i ponowienia | Utrata, duplikaty, zajętość i zawijanie numeracji
REQ-AX25-05 | Zegary per sesja | Kontrolowany czas i COMP-003
REQ-AX25-06 | Jawny zakres segmentacji v2.2 | Profil i wynik testu C6 lub udokumentowane ograniczenie
REQ-KISS-01 | Odrębny kodek i transporty TCP, Serial/USB, BLE | Ten sam zapis strumienia daje te same ramki
REQ-BLE-01 | Profile niezależne od producenta i UUID | Dwa profile, odrębne RX/TX, zmiana MTU i reconnect
REQ-STA-01 | Autonomiczna Station Linux, operator WWW, praca całodobowa | Bez GUI i przeglądarki działa sesja, odrzucono nieuprawnioną zmianę
REQ-TERM-01 | Lokalny pulpit bez zdalnego dostępu i usług Station | Test powierzchni sieciowej i grafu zależności
REQ-SEC-01 | Niezaufane wejścia, sekrety, pliki, ograniczenia OS i aktualizacje | Scenariusze [bezpieczeństwa](SECURITY.md)
REQ-SEC-02 | Brak automatycznego TX bez poprawnej konfiguracji, brak powłoki w komendach radiowych | Zimny start i nieznana komenda dają zero niedozwolonych działań
REQ-PERF-01 | Ograniczone zasoby, w tym SBC | Pomiary [profilu](RESOURCE-REQUIREMENTS.md) i uzgodniony budżet
REQ-PLAT-01 | Linux dla Station, Windows/Linux/macOS dla Terminala | Osobny wynik na każdą deklarowaną kombinację
REQ-CI-01 | Niezależne testowanie, kompilowanie, wersjonowanie, instalacja i wydawanie przez Actions | Dwa osobne zestawy pakietów, kontrola zawartości i sum
REQ-UI-01 | Branding UPR oraz rozszerzalne PL/EN | Test dodatkowego katalogu bez przebudowy
REQ-DOC-01 | Kontekst i decyzje trwałe, obsługiwane przez jednego opiekuna i agentów | Nowa sesja odnajduje podstawę, ryzyko, wynik i następne zadanie z indeksu

[Macierz 23 funkcji](PRODUCTS.md) zawiera uzupełniające REQ-F. [Macierz protokołów](PROTOCOL-COMPLIANCE.md) określa zakres ocen poprzedniej generacji.

## Zakres zlecenia i późniejsze uzupełnienia

Pierwotne §§1–2 określają SP5ME jako właściciela, G jako miejsce prac i S/T jako źródła tylko do odczytu. §§20–22 wymagają inwentaryzacji, analizy, dokumentacji i polskiego raportu. Przyjęty plan v2 dotyczy wykonania tych etapów.

- Dodatki 1–4 wymagają pierwszeństwa specyfikacji i szczegółowego audytu AX.25, łącznie z uproszczeniami i brakami.
- 5–8 wymagają wielu profili BLE, pracy na SBC oraz uzasadnienia modułów i kosztu utrzymania przez jednego właściciela.
- 9–13 wymagają trwałej dokumentacji w G, centralnego rejestru, alternatyw i konsekwencji dla decyzji oraz jawnej zgody SP5ME.
- 14–18 wymagają odrębnej gałęzi, pozostawienia README i referencji bez zmian oraz wykonania audytu bez implementacji, publikacji i scalania. Pełne ograniczenia pracy zapisano w [AGENTS](../AGENTS.md).
