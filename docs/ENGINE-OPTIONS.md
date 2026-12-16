# DEC-003 — trzy sposoby budowy silnika

**SP5ME zatwierdził kierunek B po etapie D.** Porównanie dotyczy przede wszystkim maszyny stanów. Podstawą są [audyt](AX25-AUDIT.md), [wyniki D](TEST-VECTORS.md) i [wymagany profil](AX25-PROFILE.md). Koszty są oceną względną dla jednego opiekuna, bez pomiarów nowej implementacji.

| Kryterium | A. Naprawa i refaktoryzacja | B. Nowa maszyna, sprawdzone komponenty | C. Nowy silnik według specyfikacji |
|---|---|---|---|
| Zaleta | Najkrótsza droga do poprawy konkretnego błędu i zachowania dotychczasowych wywołań | Jawne stany i ograniczona migracja przy zachowaniu sprawdzonych granic | Jednolity model wersji i niezależność od ukrytych założeń poprzednika |
| Wada | Pojedynczy pending i deadline, polling i wyszukiwanie po znaku przenikają wiele przejść | Dwie semantyki podczas migracji, wymagane kontrakty adapterów | Ponowne opracowanie formatów i obsługi przypadków już poznanych |
| Ryzyko błędów | Wysokie przy k>1, zmianie trybu i C6. Mała poprawka może zmienić współdzielony timer | Średnie. Szczególnie interpretacja PID, kierunku N1 i starych zdarzeń | Wysokie początkowo. Koszt wykrycia błędów kodera i różnic wobec urządzeń |
| Ponowne użycie | Większość link.rs po przebudowie, kodeki i testy po audycie | Kandydaci to Call, część Frame, KISS, dane testowe i zegar. Zastąpić model sesji, XID i okna. Każdy import wymaga LIC-001 | Kod silnika od początku. Stare zachowanie jako porównanie, niezależne wektory i doświadczenia terenowe |
| Koszt wdrożenia | Niski dla COMP-001, wysoki dla docelowej obsługi wielu ramek i dróg | Średni do wysokiego, etapami według granic protokołu | Najwyższy do uzyskania porównywalnego pokrycia |
| Utrzymanie | Wysokie, dopóki kombinacje flag pozostają niejawne | Umiarkowane, jeśli moduły mają pojedynczą odpowiedzialność | Początkowo wysokie. Długoterminowo zależy od liczby własnych abstrakcji i testów |
| Niezależne testowanie | Podawany czas pomaga. Trudniej oddzielić przejścia od kolejek | Testy przejść C4, negocjacji C5 i C6 bez GUI i fizycznego TNC | Możliwe od pierwszego dnia, wymaga pełnej bazy bodźców i niezależnych oczekiwań |
| Zgodność | Ryzyko zachowania historycznych odstępstw. Weryfikować każdy tryb osobno | Można śledzić przejście do diagramu i jednocześnie porównywać ze starym zachowaniem | Największa swoboda odwzorowania SDL, bez gwarancji poprawnej interpretacji rozbieżności |
| RAM, CPU, rozmiar i start | Małe obecne okno redukuje pamięć i przepustowość. Rozbudowa może mnożyć kopie | Pule lub limity per sesja, koszt buforów SREJ i C6 zależny od k i N1. Ryzyko kopiowania na granicach | Swoboda doboru struktur i alokacji, ale ryzyko nadmiarowych warstw oraz zależności |

**Przyjęty kierunek — B.** Powód stanowi jednoczesna potrzeba zmiany stanów i izolacji XID przy już działających testach kodeków. Jeżeli komponent wymaga odtworzenia większości logiki albo ma niejasne prawa, ocenić C. A pozostaje kandydatem przy wykazaniu, że rozszerzenie okna i identyfikacji nie zwiększa liczby wyjątków.

Weryfikacja szczegółów wariantu B obejmuje ten sam zestaw COMP, dwa profile wersji, niezależne wektory ramek, porównanie limitów pamięci i pomiarów na SBC oraz zestawienie utrzymywanych zależności. Nie wykonano prototypów ani benchmarków. A i C pozostają wariantami porównawczymi. Zmiana kierunku wymaga decyzji SP5ME.
