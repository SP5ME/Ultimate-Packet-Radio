# Ultimate Packet Radio · instrukcje dla agentów

Właścicielem jest SP5ME. Sprawdź gałąź i lokalne zmiany. Pracuj na osobnej gałęzi w istniejącej kopii. Zachowaj pracę użytkownika. Wznawiaj pracę od [stanu projektu](docs/PROJECT-STATUS.md).

## Zasady właściciela

1. Analizuj tylko pliki istotne dla zadania. Korzystaj z istniejących decyzji, audytów i wyników testów. Nie powtarzaj zakończonych analiz ani nie czytaj ponownie całej dokumentacji i historii bez konkretnej potrzeby.
2. Przestrzegaj zatwierdzonej architektury.
3. Nie zmieniaj samodzielnie fundamentalnych założeń projektu.
4. Nie dodawaj niezamówionych funkcji.
5. Nie duplikuj wspólnego kodu.
6. Nie stosuj obejść maskujących błędy.
7. Nie usuwaj testów w celu uzyskania poprawnej kompilacji.
8. Nie pozostawiaj atrap funkcjonalności w kodzie produkcyjnym.
9. Nie deklaruj ukończenia niezaimplementowanych funkcji.
10. Nie deklaruj wykonania testów, których nie przeprowadzono.
11. Aktualizuj tylko dokumenty, których treść faktycznie się zmieniła.
12. Uwzględniaj kompatybilność platformową.
13. Przestrzegaj właściwych specyfikacji protokołów.
14. Dokumentuj odstępstwa i ograniczenia.
15. Bez zgody właściciela nie scalaj PR ani nie publikuj wydań.
16. Nie modyfikuj starych repozytoriów.
17. Nie zapisuj sekretów w Git.
18. Wprowadzaj małe, celowane poprawki w logicznych commitach. Nie przepisuj działających modułów bez uzasadnienia.
19. Każda istotna zmiana musi mieć uzasadnienie.
20. Raport końcowy do 200 słów obejmuje zmiany, wyniki testów, commit, PR, artefakty i rzeczywiste ograniczenia.
21. Nie wprowadzaj nowych zależności bez analizy ich przydatności, utrzymania, bezpieczeństwa i licencji.
22. Nie traktuj poprawnej kompilacji jako dowodu poprawnego działania.
23. Nie traktuj działania na jednym systemie jako dowodu wieloplatformowości.
24. W przypadku niejednoznacznych wymagań przedstaw możliwe rozwiązania zamiast samodzielnie przyjmować nieodwracalne decyzje.

Dokumentacja i zatwierdzone decyzje właściciela projektu mają pierwszeństwo przed wcześniejszymi założeniami agentów.

## Historia zmian

Przed zakończeniem każdego zadania sprawdź wpływ zmian na użytkowników. W tym samym PR uzupełnij [Unreleased](docs/CHANGELOG.md#unreleased) o istotne zmiany i poprawki po polsku i angielsku. Podaj kategorię i komponent (Engine, Station, Terminal lub Shared). Przy wydaniu porównaj wpisy ze zmianami od poprzedniego tagu, przenieś je pod numer wersji z datą i zachowaj pustą sekcję Unreleased.

## Dowody i ciągłość

- W sprawach protokołów pierwszeństwo mają właściwe specyfikacje i TAPR. Ustal rewizję oraz status korekty. Rozbieżności z urządzeniami rejestruj oddzielnie. Zachowanie poprzedników porównuj ze specyfikacją przed adaptacją.
- Każdą istotną propozycję opisz według wzorca ADR. Zapisz alternatywy, koszty, skutki dla SBC i pracy jednego opiekuna. Tylko właściciel zatwierdza decyzję. Uzasadniaj każdą granicę modułu.
- Zachowaj jeden silnik Rust niezależny od GUI, izolację produktów i obsługę wielu profili BLE. Testuj bez nadawania na antenie. Brak sprzętu oznacz w rejestrze.
- Dokumentuj źródło, SHA, ścieżki, zakresy, warunki i wyniki prób. Rozróżnij analizę statyczną, symulację, wykonanie programu i sprzęt. Nie kopiuj materiałów bez ustalenia praw.
- Utrzymuj zwięzły PROJECT-STATUS.md jako punkt wznowienia pracy. Zapisuj bieżący stan, ograniczenia i następny krok. Sprawdź zmienione odnośniki oraz diff.

## Wymagania etapu D

- Przy zmianach AX.25 sprawdź właściwe fragmenty dokumentów — [profil](docs/AX25-PROFILE.md), [źródła](docs/STANDARDS.md) i [wektory](docs/TEST-VECTORS.md). Podaj wersję i rewizję. Dla v2.2 w razie konfliktu uwzględnij pierwszeństwo SDL. Zapisuj pozostające sprzeczności. Nie obcinaj docelowego zakresu do mechanizmów pierwszego wydania.
- W każdym produkcie wymagaj lekkich, niezależnie testowalnych modułów bez cykli. Uzasadniaj koszt CPU, RAM, rozmiaru, startu, bezczynności, zależności i utrzymania. Opisz wyłączenie opcji, wpływ na SBC i możliwość ponownego użycia.
- Stosuj [LOC-01–12](docs/LOCALIZATION.md). EN jest domyślny i zastępczy, EN/PL obowiązkowe. Współdziel katalogi, stosuj stabilne angielskie klucze i ręczny wybór. Wymagaj kontroli w Actions. Nigdy nie uzależniaj danych radiowych od języka UI.

## Po akceptacji fundamentów

W zakresie istotnym dla zadania uwzględnij [zakres decyzji SP5ME](docs/REGISTER.md), [warunki dotyczące kodu referencyjnego](docs/LICENSING.md) oraz [plan zadania 1](docs/FIRST-TASK.md). Wariant B oznacza przeprojektowanie maszyny stanów i selektywne zachowanie zweryfikowanych części. SP5ME zatwierdził zadanie 1 i GPL-3.0-only dla własnego kodu nowej generacji. Przed importem potwierdź prawa do konkretnego materiału. Przed odbiorem zmian silnika wykonaj kontrole z sekcji 4 zadania 1. Odroczenie wyboru biblioteki BLE, trwałości i GUI nie uchyla wymagań produktów.

Dla własnego kodu wymagaj SPDX GPL-3.0-only, dziedziczenia licencji workspace i kontroli `python3 scripts/check-license.py`. Przed przyjęciem zależności sprawdź zgodność z GPL-3.0-only. Zachowuj cudze noty i licencje. Przed dystrybucją sprawdź [plan udostępnienia źródeł](docs/BUILD-RELEASE.md).

## Oszczędny tryb pracy i stabilizacja

- Samodzielnie podejmuj odwracalne decyzje w zatwierdzonej architekturze. Zmiany fundamentalne, licencji, zakresu produktów lub obowiązkowych wymagań zatwierdza SP5ME.
- Podczas stabilizacji odtwarzaj błędy z prób właściciela i dodawaj testy regresyjne. Nie rozpoczynaj dużych przebudów bez zlecenia.
- Uruchamiaj wielu agentów równolegle tylko przy rzeczywistej potrzebie. Ogranicz wyniki narzędzi do istotnych informacji. Nie pobieraj pełnych logów udanych zadań CI.
- Podczas implementacji testuj zmieniane komponenty. Przed odbiorem etapu wykonaj pełny wymagany zestaw testów. Oszczędność nie obniża wymagań jakości, bezpieczeństwa, licencji ani zgodności z protokołami.
- Unikaj rozbudowanych planów, raportów i podsumowań pośrednich.

## Migracja Station i Terminala — decyzja SP5ME

Priorytetem jest szybkie uruchomienie obu aplikacji na wspólnym UPR Engine z zachowaniem funkcji i ergonomii poprzedników. Domyślnie zachowuj i adaptuj sprawdzone rozwiązania, gdy pozwalają na to wymagania techniczne i licencyjne.

- Zacznij od [audytu](docs/LEGACY-AUDIT.md) i [mapy modułów](docs/SOURCE-MAP.md). Dostosuj komponent do [kontraktów Engine](docs/API.md). Wspólną logikę utrzymuj w jednym miejscu. Każda aplikacja korzysta z własnej instancji silnika.
- Przed użyciem kodu, testów lub zasobów sprawdź poprawność, pochodzenie, prawa i zgodność warunków z GPL-3.0-only. Zachowaj autorstwo, licencje i wymagane noty. Nie modyfikuj repozytoriów źródłowych.
- Wykorzystuj istniejące testy po sprawdzeniu ich oczekiwań. Przy zmianach toru radiowego uruchamiaj niezależne wektory i regresje COMP-001–006. Nie przenoś błędnych zachowań AX.25.
- Pisz od podstaw, gdy brakuje odpowiedniej implementacji lub adaptację wyklucza konkretna przeszkoda. Zapisz powód. Po migracji odnotuj źródło, SHA, zakres zmian, wynik kontroli praw, testy i pozostałe różnice względem poprzednika.

SP5ME [potwierdził prawa](docs/LICENSING.md) do adaptacji własnych źródeł, testów, UI, tłumaczeń i grafik z obu produktów na GPL-3.0-only. Nie pytaj o te prawa ponownie. Nadal weryfikuj pochodzenie każdego importu i warunki materiałów zewnętrznych.
