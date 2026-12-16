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

- W sprawach protokołów pierwszeństwo mają właściwe specyfikacje i TAPR. Ustal rewizję oraz status korekty. Rozbieżności z urządzeniami rejestruj oddzielnie. Stary kod jest materiałem porównawczym.
- Każdą istotną propozycję opisz według wzorca ADR. Zapisz alternatywy, koszty, skutki dla SBC i pracy jednego opiekuna. Tylko właściciel zatwierdza decyzję. Uzasadniaj każdą granicę modułu.
- Zachowaj jeden silnik Rust niezależny od GUI, izolację produktów i obsługę wielu profili BLE. Testuj bez nadawania na antenie. Brak sprzętu oznacz w rejestrze.
- Dokumentuj źródło, SHA, ścieżki, zakresy, warunki i wyniki prób. Rozróżnij analizę statyczną, symulację, wykonanie programu i sprzęt. Nie kopiuj materiałów bez ustalenia praw.
- Na zakończenie zaktualizuj stan, wymagania, wyniki, rejestr, ADR i historię zmian stosownie do zakresu. Zapisz ograniczenia i następne zadanie. Sprawdź odnośniki oraz diff.
- W etapie fundamentów zachowaj główny README i stare projekty bez zmian. Bez implementacji, przenoszenia kodu, zależności, produkcyjnych workflow, zmian licencji lub widoczności, publikacji i scalania do main. Późniejsze zadania wymagają wyraźnego zakresu od właściciela.
