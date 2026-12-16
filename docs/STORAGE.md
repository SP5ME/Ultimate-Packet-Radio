# Trwałość danych

S/T src/storage.rs L9–90 zapewnia funkcje kopii i atomowej wymiany pliku, history.rs L20–26 ogranicza liczbę zakończonych wierszy do 500, mheard.rs L116–218 wczytuje i przycina wpisy, statistics.rs L43–179 zawiera retencję. S web_config.rs L266 testuje ciągłą historię przy braku ustawienia. Liczba wierszy nie wyznacza limitu bajtów.

Propozycja DEC-007 oddziela konfigurację i sekrety od wiadomości, odebranych plików i odtwarzalnych statystyk. Priorytet zachowania mają wiadomości i ustawienia. Statystyki mogą być zapisywane partiami w ramach uzgodnionej utraty. Limity na plik, sumę danych, pojedynczy wpis i wiek ustalić po pomiarach. Zapobiec usuwaniu poczty w ramach rotacji logów.

Testować przerwanie zapisu przed i po podmianie, restart, pełny dysk, brak uprawnień i równoległy dostęp. Wynik powinien zachować kompletną poprzednią lub nową wersję i wskazywać odrzucone zmiany. Nie potwierdzono trwałości po fizycznej utracie zasilania. Nie wybrano bazy ani formatu migracji.
