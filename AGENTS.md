# Ultimate Packet Radio · instrukcje dla agentów

Właścicielem jest SP5ME. Przed pracą przeczytaj [indeks](docs/README.md), [stan](docs/PROJECT-STATUS.md), [rejestr](docs/REGISTER.md), właściwe wymagania i zatwierdzone ADR. Sprawdź gałąź i lokalne zmiany. Pracuj na osobnej gałęzi w istniejącej kopii. Zachowaj pracę użytkownika.

## Zasady właściciela

1. Przed rozpoczęciem zadania zapoznaj się z właściwą dokumentacją projektu.
2. Przestrzegaj zatwierdzonej architektury.
3. Nie zmieniaj samodzielnie fundamentalnych założeń projektu.
4. Nie dodawaj niezamówionych funkcji.
5. Nie duplikuj wspólnego kodu.
6. Nie stosuj obejść maskujących błędy.
7. Nie usuwaj testów w celu uzyskania poprawnej kompilacji.
8. Nie pozostawiaj atrap funkcjonalności w kodzie produkcyjnym.
9. Nie deklaruj ukończenia niezaimplementowanych funkcji.
10. Nie deklaruj wykonania testów, których nie przeprowadzono.
11. Aktualizuj dokumentację wraz ze zmianami kodu.
12. Uwzględniaj kompatybilność platformową.
13. Przestrzegaj właściwych specyfikacji protokołów.
14. Dokumentuj odstępstwa i ograniczenia.
15. Nie publikuj wydań bez zgody właściciela.
16. Nie modyfikuj starych repozytoriów.
17. Nie zapisuj sekretów w Git.
18. Wykonuj możliwie małe i logiczne zmiany.
19. Każda istotna zmiana musi mieć uzasadnienie.
20. Przedstawiaj wyniki, ograniczenia i nierozwiązane problemy.
21. Nie wprowadzaj nowych zależności bez analizy ich przydatności, utrzymania, bezpieczeństwa i licencji.
22. Nie traktuj poprawnej kompilacji jako dowodu poprawnego działania.
23. Nie traktuj działania na jednym systemie jako dowodu wieloplatformowości.
24. W przypadku niejednoznacznych wymagań przedstaw możliwe rozwiązania zamiast samodzielnie przyjmować nieodwracalne decyzje.

Dokumentacja i zatwierdzone decyzje właściciela projektu mają pierwszeństwo przed wcześniejszymi założeniami agentów.

## Dowody i ciągłość

- W sprawach protokołów pierwszeństwo mają właściwe specyfikacje i TAPR. Ustal rewizję oraz status korekty. Rozbieżności z urządzeniami rejestruj oddzielnie. Zachowanie poprzedników porównuj ze specyfikacją przed adaptacją.
- Każdą istotną propozycję opisz według wzorca ADR. Zapisz alternatywy, koszty, skutki dla SBC i pracy jednego opiekuna. Tylko właściciel zatwierdza decyzję. Uzasadniaj każdą granicę modułu.
- Zachowaj jeden silnik Rust niezależny od GUI, izolację produktów i obsługę wielu profili BLE. Testuj bez nadawania na antenie. Brak sprzętu oznacz w rejestrze.
- Dokumentuj źródło, SHA, ścieżki, zakresy, warunki i wyniki prób. Rozróżnij analizę statyczną, symulację, wykonanie programu i sprzęt. Nie kopiuj materiałów bez ustalenia praw.
- Na zakończenie zaktualizuj stan, wymagania, wyniki, rejestr, ADR i historię zmian stosownie do zakresu. Zapisz ograniczenia i następne zadanie. Sprawdź odnośniki oraz diff.
- W etapie fundamentów zachowaj główny README i stare projekty bez zmian. Bez implementacji, przenoszenia kodu, zależności, produkcyjnych workflow, zmian licencji lub widoczności, publikacji i scalania do main. Późniejsze zadania wymagają wyraźnego zakresu od właściciela.

## Wymagania etapu D

- Przed pracami AX.25 przeczytaj [profil](docs/AX25-PROFILE.md), [źródła](docs/STANDARDS.md) i [wektory](docs/TEST-VECTORS.md). Podaj wersję i rewizję. Dla v2.2 w razie konfliktu uwzględnij pierwszeństwo SDL. Zapisuj pozostające sprzeczności. Nie obcinaj docelowego zakresu do mechanizmów pierwszego wydania.
- W każdym produkcie wymagaj lekkich, niezależnie testowalnych modułów bez cykli. Uzasadniaj koszt CPU, RAM, rozmiaru, startu, bezczynności, zależności i utrzymania. Opisz wyłączenie opcji, wpływ na SBC i możliwość ponownego użycia.
- Stosuj [LOC-01–12](docs/LOCALIZATION.md). EN jest domyślny i zastępczy, EN/PL obowiązkowe. Współdziel katalogi, stosuj stabilne angielskie klucze i ręczny wybór. Wymagaj kontroli w Actions. Nigdy nie uzależniaj danych radiowych od języka UI.

## Po akceptacji fundamentów

Przed zmianami sprawdź [zakres decyzji SP5ME](docs/REGISTER.md), [warunki dotyczące kodu referencyjnego](docs/LICENSING.md) oraz [plan zadania 1](docs/FIRST-TASK.md). Wariant B oznacza przeprojektowanie maszyny stanów i selektywne zachowanie zweryfikowanych części. SP5ME zatwierdził zadanie 1 i GPL-3.0-only dla własnego kodu nowej generacji. Przed importem potwierdź prawa do konkretnego materiału. Po zmianach silnika wykonaj kontrole z sekcji 4 zadania 1. Odroczenie wyboru biblioteki BLE, trwałości i GUI nie uchyla wymagań produktów.

Dla własnego kodu wymagaj SPDX GPL-3.0-only, dziedziczenia licencji workspace i kontroli `python3 scripts/check-license.py`. Przed przyjęciem zależności sprawdź zgodność z GPL-3.0-only. Zachowuj cudze noty i licencje. Przed dystrybucją sprawdź [plan udostępnienia źródeł](docs/BUILD-RELEASE.md).

## Od etapu 2 — większe etapy funkcjonalne

SP5ME upoważnia do samodzielnych, odwracalnych decyzji implementacyjnych w ramach zatwierdzonej architektury. Zmiany fundamentalnej architektury, licencji, zakresu produktów i obowiązkowych wymagań pozostają do jego zatwierdzenia. Dziel etap na logiczne zadania i commity, wykonuj niezależne prace równolegle, jeśli środowisko pozwala. Nie czekaj na akceptację każdego podzadania. Usuwaj wykryte błędy i powtarzaj kontrole lokalne. Pełne CI wykorzystuj do weryfikacji gotowego etapu. Korzystaj z dotychczasowych audytów bez ich powtarzania. Dokumentuj istotne informacje dla implementacji i utrzymania. Na końcu przedstaw jeden zbiorczy raport z wynikami i ograniczeniami.

## Migracja Station i Terminala — decyzja SP5ME

Priorytetem jest szybkie uruchomienie obu aplikacji na wspólnym UPR Engine z zachowaniem funkcji i ergonomii poprzedników. Domyślnie zachowuj i adaptuj sprawdzone rozwiązania, gdy pozwalają na to wymagania techniczne i licencyjne.

- Zacznij od [audytu](docs/LEGACY-AUDIT.md) i [mapy modułów](docs/SOURCE-MAP.md). Dostosuj komponent do [kontraktów Engine](docs/API.md). Wspólną logikę utrzymuj w jednym miejscu. Każda aplikacja korzysta z własnej instancji silnika.
- Przed użyciem kodu, testów lub zasobów sprawdź poprawność, pochodzenie, prawa i zgodność warunków z GPL-3.0-only. Zachowaj autorstwo, licencje i wymagane noty. Nie modyfikuj repozytoriów źródłowych.
- Wykorzystuj istniejące testy po sprawdzeniu ich oczekiwań. Przy zmianach toru radiowego uruchamiaj niezależne wektory i regresje COMP-001–006. Nie przenoś błędnych zachowań AX.25.
- Pisz od podstaw, gdy brakuje odpowiedniej implementacji lub adaptację wyklucza konkretna przeszkoda. Zapisz powód. Po migracji odnotuj źródło, SHA, zakres zmian, wynik kontroli praw, testy i pozostałe różnice względem poprzednika.

SP5ME [potwierdził prawa](docs/LICENSING.md) do adaptacji własnych źródeł, testów, UI, tłumaczeń i grafik z obu produktów na GPL-3.0-only. Nie pytaj o te prawa ponownie. Nadal weryfikuj pochodzenie każdego importu i warunki materiałów zewnętrznych.
