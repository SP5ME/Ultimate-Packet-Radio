# Propozycje ADR

Wszystkie wpisy mają status **proponowane, bez decyzji SP5ME**. To warianty do oceny, a nie obowiązująca architektura. Numery wspólne z [rejestrem](../REGISTER.md). Koszty są jakościowe, względem jednego opiekuna. Przed przyjęciem dopisać datę, właściciela, dowód akceptacji i zakres obowiązywania. Odrzuconą alternatywę zachować z uzasadnieniem. Zmiana zatwierdzonego rozwiązania wymaga nowego ADR z odnośnikiem.

Wzorzec pełnego ADR obejmuje ID, nazwę, status, kontekst i problem, wymagania, warianty, zalety i wady każdego, koszt implementacji oraz utrzymania, wpływ na bezpieczeństwo, platformy i zasoby, rekomendację z uzasadnieniem, konsekwencje, test rozstrzygający i decyzję SP5ME. Poniżej skrócone karty. Każdy wybór wymaga kontroli REQ-SEC, REQ-PLAT, REQ-MOD-01 i REQ-PERF-01.

## DEC-001 — organizacja kodu

REQ-CORE-01 i REQ-CI-01. Dwie kopie 16 modułów wymagają równoległych poprawek. Propozycja Cargo Workspace z jednym Engine i dwiema aplikacjami pozwala wprowadzić poprawkę i test razem. Koszt średni przy wydzieleniu, niższy później. Wspólne rozwiązywanie wersji zależności może rozszerzyć zakres aktualizacji. Alternatywa z osobnymi repozytoriami i wersjonowaną biblioteką ułatwia niezależne zamrażanie, lecz zwiększa liczbę wydań i ryzyko rozjazdu poprawek. Zweryfikować osobne grafy, wersje i budowy bez GUI na Station.

## DEC-002 — granice bibliotek i wykonanie

REQ-CORE-01, REQ-PERF-01. Proponowane moduły czystej logiki w jednym pakiecie oraz pojedynczy właściciel stanu z ograniczonymi kolejkami do I/O. Mniej API i blokad, łatwiejsze odtwarzanie czasu. Długi handler opóźnia inne sesje, trzeba mierzyć czas cyklu i wydzielić operacje blokujące. Alternatywa osobnych bibliotek i zadań na sesję upraszcza niezależne użycie i równoległość kosztem synchronizacji, pamięci i liczby kontraktów. Koszt średni wobec wysokiego. Zweryfikować opóźnienia T1 pod obciążeniem SBC. Runtime pozostaje otwarty do DEC-005.

## DEC-003 — sesje i profil AX.25

REQ-CORE-02, REQ-AX25-01 do 06. Proponowane jawne przejścia z czasem monotonicznym i kluczem interfejs, port, lokalny i zdalny znak z SSID. Rozdziela drogi i umożliwia testy SDL, lecz wymaga kontroli spóźnionych zdarzeń i limitu stanów. Klucz tylko po partnerze jest tani i prosty, ale odtwarza COMP-006. Najpierw zweryfikować podstawowe modulo 8 i REJ, potem rozszerzone 128, XID, SREJ i C6. Etapowanie obniża ryzyko błędów, lecz czasowo ogranicza interoperacyjność. Równoczesne wdrożenie pełnego zestawu szybciej daje szeroki zakres przy znacznie większej macierzy testów. Nie usuwać obecnych możliwości bez decyzji. Docelowy zakres ustalono w [profilu D](../AX25-PROFILE.md). Otwarte pozostają wybór [A, B lub C](../ENGINE-OPTIONS.md), k i obsługa rozbieżności. Wymagać prób COMP.

## DEC-004 — strumienie i profile BLE

REQ-KISS-01, REQ-BLE-01. Wspólny dekoder z deklaratywnymi profilami GATT ogranicza duplikację i umożliwia walidację, ale wymaga obsługi niejednoznacznych dopasowań. Oddzielny adapter programowy na rodzinę urządzeń daje więcej swobody dla nietypowego protokołu kosztem testowania kolejnej implementacji. Proponować adapter specjalny tylko po wykazaniu braku możliwości opisu profilem. Koszt początkowy średni, utrzymanie niskie przy prostych profilach. Test dwóch niezależnych UUID, limitów, błędnej charakterystyki i utraty połączenia.

## DEC-005 — biblioteka BLE

REQ-BLE-01 i REQ-PLAT-01. Proponuje się porównanie btleplug i Bluest na wspólnych scenariuszach przed wyborem. [Analiza API i licencji](../BLE.md). Pierwsza daje wspólny model Tokio i szeroką macierz, ale ma różnice filtracji. Druga jawnie opisuje maksymalny zapis i parowanie, lecz Linux wiąże ją z Tokio. Własne backendy dają kontrolę uprawnień kosztem trzech ścieżek utrzymania. Krótka próba obu bibliotek kosztuje mniej niż przedwczesna migracja. Rozstrzygnąć przez HW-001/002, RSS, licencje i stabilność reconnect.

## DEC-006 — granica operatora

REQ-TERM-01, REQ-STA-01. Typowane polecenia wewnątrz procesu, adapter WWW w Station i lokalne IPC w Terminalu pozwalają ograniczyć powierzchnię dostępu. Koszt średni, dwa adaptery do testowania. Alternatywa zachowania prywatnego HTTP na loopback upraszcza ponowne użycie panelu, lecz wymaga zabezpieczenia przed obcym klientem i dodatkowego nasłuchu. Porównać obie ścieżki pod kątem dostępu, odtwarzania stanu, wydajności i zamknięcia hosta.

## DEC-007 — konfiguracja i dane

REQ-PERF-01 i REQ-SEC-01. Dla małych ustawień proponowane wersjonowane pliki z wymianą atomową i oddzielnymi sekretami. Niski koszt i prosta kopia, trudniejsze transakcje wielu zbiorów. Baza osadzona zapewnia transakcje i indeksy, zwiększa koszt migracji oraz zależności. Rozważyć dla poczty i historii po pomiarach. Porównać utratę zasilania, import poprzednika, wolumen zapisów i odzyskanie danych na wszystkich systemach.

## DEC-008 — pulpit i lokalizacja

REQ-UI-01 i REQ-TERM-01. Ocenić Tauri jako pierwszy wariant dzięki istniejącym zasobom, integracji tray i powiadomieniom. Ryzyka to różnice WebView, koszt pakowania i WebKitGTK. Natywny toolkit może usunąć zależność od przeglądarki, ale wymaga przebudowy interfejsu i sprawdzenia dostępności. Katalogi tekstowe tanio rozszerzają języki, wymagają walidacji zgodności kluczy. Obowiązują [LOC-01–12](../LOCALIZATION.md). Rekomendowane zewnętrzne katalogi wspólne i produktowe. Alternatywą jest pakowanie ich z UI kosztem osobnego wydania interfejsu. Przed wyborem porównać RAM, start, klawiaturę, skalowanie, tłumaczenia i instalację.

## DEC-009 — poziomy wsparcia

REQ-PLAT-01 i REQ-PERF-01. Proponowany podział na cel planowany, kompilowany, uruchomiony i sprzętowo sprawdzony ogranicza nieuzasadnione deklaracje. Koszt ewidencji jest niewielki, ale zakres oficjalny rośnie wolniej. Wymóg pełnej macierzy sprzętowej od pierwszego wydania podnosi pewność kosztem dostępności urządzeń i opóźnień. Zatwierdzić minima dopiero po HW-003/004 i próbie instalacji.

## DEC-010 — CI i wydania

REQ-CI-01. Wspólne kontrole PR i oddzielne zadania wydań z zatwierdzeniem ograniczają uprawnienia i sprzężenie wersji. Więcej konfiguracji niż w jednym zbiorczym workflow, wymagana kontrola etykiet i kompletności pakietów. Jeden workflow z niezależnym wyborem produktu zmniejsza powtórzenia kosztem złożonych warunków i ryzyka pomyłki. Testować brak obcych aktywów, zgodność sum, identyfikację źródeł i budowę wyłącznie wybranego produktu.

## DEC-011 — zakres i zgodność migracji

REQ-F oraz REQ-UI-01. Zachować jako kandydatów tray, autostart, dźwięki i aktualizacje Station ze względu na ciągłość obsługi. Każdy zwiększa liczbę testów OS i ryzyko zmian w systemie. Odroczenie ogranicza koszt utrzymania, ale utrudnia migrację użytkowników. Zaproponować import wyłącznie udokumentowanych pól z raportem pominięć, bez aktywowania WL2K. Pełna zgodność wsteczna ogranicza ręczną pracę operatora, utrwala historyczne klucze i identyfikatory. Zweryfikować próbkami konfiguracji i aktualizacją z obu produktów. Właściciel zatwierdza każde odstępstwo od macierzy.

## DEC-012 — ochrona kont Station

REQ-SEC-01. Proponowane indywidualne ustanowienie dostępu i utrzymywane rozwiązanie haszowania haseł z kosztem dobranym do SBC. Ogranicza własną kryptografię, wymaga zależności i bezpiecznej migracji. Zewnętrzny dostawca tożsamości ułatwia centralną politykę, lecz dodaje usługę i utrudnia autonomiczną instalację. Porównać koszt logowania, pracę bez sieci, odzyskanie dostępu i odmowę operacji bez uprawnień. Nie wybrano biblioteki ani parametrów.

## Zestawienie do przeglądu SP5ME po etapie D

Żadna z poniższych rekomendacji nie jest zatwierdzona. Każdy wariant podlega [ocenie kosztu zasobów i modułowości](../RESOURCE-REQUIREMENTS.md).

ID | Rekomendacja | Alternatywa | Uzasadnienie i konsekwencje
---|---|---|---
DEC-001 | Cargo Workspace | Repozytoria z wersjonowaną biblioteką | Jedna poprawka dla obu aplikacji, wymagana kontrola rozwiązywania zależności
DEC-002 | Moduły wewnątrz Engine i jawny właściciel stanu | Wiele pakietów i zadań | Mniej synchronizacji, trzeba ograniczyć czas obsługi i wykluczyć cykle
DEC-003 | B jako pierwszy wariant do oceny, osobne C4/C5/C6 | A naprawa lub C nowa implementacja | Obserwacje COMP uzasadniają zmianę stanów. Wymagane niezależne próby, audyt praw i pomiar okna
DEC-004 | Kodek na strumień i profile BLE | Dedykowane adaptery urządzeń | Uniknięcie zależności od konkretnego UUID kosztem walidacji profilu
DEC-005 | Najpierw porównanie btleplug i Bluest bez wiązania Engine z backendem | Własne API systemowe | Niższy koszt utrzymania, konieczne testy parowania, MTU, licencji i reconnect
DEC-006 | Typowane polecenia, WWW Station i IPC Terminala | Prywatny HTTP Terminala | Mniejsza powierzchnia dostępu, osobne testy adapterów
DEC-007 | Pliki ustawień z wymianą atomową, osobne sekrety | Baza osadzona | Prosty import i kopie, słabsza atomowość zmian wielu zbiorów
DEC-008 | Porównać najpierw Tauri, zewnętrzne zasoby językowe | Natywny toolkit i katalogi pakowane z UI | Zachowanie zasobów, koszt WebView i testów LOC na systemach
DEC-009 | Stopniowe potwierdzanie platform według dowodów | Pełna kwalifikacja sprzętowa przed pierwszym wydaniem | Mniejszy koszt wejścia, jawne ograniczenia do zakończenia HW
DEC-010 | Wspólne PR z LOC-10, rozdzielone wydania | Jeden parametryzowany workflow | Mniejsze uprawnienia, dodatkowa kontrola tagów i artefaktów
DEC-011 | Etapowanie funkcji i jawny raport importu | Jednoczesny pełny zakres historyczny | Kontrolowana migracja, wymagana zgoda na odroczenia i pominięcia
DEC-012 | Lokalne ustanowienie dostępu i utrzymywane haszowanie | Dostawca tożsamości | Praca offline, konieczny test kosztu na SBC i odzyskania konta
