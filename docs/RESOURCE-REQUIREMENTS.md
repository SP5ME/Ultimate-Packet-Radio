# Zasoby wszystkich produktów UPR

## Etap 2 — virtual_session, 5736e3c

Debian 13 x86_64, AMD EPYC 9V74, Rust 1.88.0. Po `cargo build --locked --release --example virtual_session` program miał 555 040 B, zero zewnętrznych pakietów Cargo. Wykonano po 11 procesów `target/release/examples/virtual_session N` według metody wait4 opisanej poniżej. Każda sesja tworzy dwa silniki, otwiera łącze, negocjuje parametry, przesyła 256 B i odpowiedź oraz zamyka łącze przez wirtualny KISS.

| Sesje na proces | Czas [ms] mediana / maks. | CPU [ms] mediana / maks. | Szczyt RSS [KiB] mediana / maks. |
|---:|---:|---:|---:|
| 1 | 1,144 / 1,741 | 0,985 / 1,524 | 1116 / 1120 |
| 10 000 | 165,700 / 228,986 | 165,279 / 228,781 | 1120 / 1120 |

To pomiar procesu z kolejnymi sesjami w pamięci. Nie określa przepustowości radia, obciążenia przy pełnych kolejkach ani kosztu na SBC.

Wymaganie REQ-PERF-01. Raspberry Pi Zero 2 W, 3, 4, 5, inny SBC ARM32/64 oraz energooszczędny x86-64 to kandydaci do porównania, bez potwierdzonego wsparcia.

S link.rs L4–9 i transport.rs L158–214 dają punkt odniesienia. Osiem sesji po 16 KiB oznacza 128 KiB limitu danych oczekujących na silnik, dodatkowo 64 KiB zakolejkowanych bajtów na transport. Nie jest to limit RSS. Dochodzą kopie, narzut małych alokacji, drugi kontekst MailBox, historia, panel i TLS. S update.rs L14 dopuszcza upload do 128 MiB. Zmierzyć szczyt podczas aktualizacji. S history.rs L20–26 ogranicza wiersze, a nie długość pojedynczej linii.

## HW-003 — proponowana procedura

1. Zapisać model, RAM, ABI, system, nośnik, zasilanie, wersję programu, tryb budowania oraz zestaw usług.
2. Porównać spoczynek bez panelu, aktywny monitor, kilka TNC, równoległy YAPP i MailBox oraz niedostępny broker. Powtórzyć z wyłączonymi integracjami.
3. Po rozgrzaniu rejestrować RSS i szczyt, CPU, wątki i zadania, rozmiary kolejek, opóźnienie obsługi T1, bajty zapisane na dysk i wzrost katalogów. Porównać medianę oraz 95. percentyl w tych samych warunkach.
4. Przeprowadzić próbę dobową i serię rozłączeń. Po opróżnieniu kolejek sprawdzić stabilizację pamięci, brak utraty sesji niezwiązanych z awarią i poprawność restartu.
5. Oddzielnie przetestować wolny i pełny nośnik na kopii danych. Rotacja logów i okresowe zapisy statystyk powinny zmniejszyć ruch na microSD. Oceniać utratę ostatnich danych po restarcie.

Nie dopuszczać aktywnego oczekiwania ani nieograniczonych kolejek. Odciążyć tyknięcia protokołu od operacji dyskowych. Zmierzone wartości, pliki pomiarowe i progi akceptacji dopisać do DEC-009. Brak pomiarów sprzętowych.

## Obowiązkowy przegląd każdej technologii i produktu

REQ-PERF-01 oraz REQ-MOD-01 obowiązują także Terminal, Engine i przyszłe produkty. Lekkość i modułowość są kryteriami doboru, a nie celem wyłącznie dla ARM. Nie ustalono progów liczbowych. Każdy wariant ma mieć porównywalną kartę kosztu.

| Wskaźnik | Procedura i jednostka | Oczekiwane porównanie |
|---|---|---|
| RAM i CPU | RSS lub właściwy wskaźnik systemowy w MiB, szczyt i CPU procesu wraz z procesami GUI, czas CPU na stały zapis ramek | Pusty profil, bezczynność po rozgrzaniu, ruch i powrót do spoczynku |
| Rozmiar | MiB pobrania, po instalacji, osobno wymagane środowisko systemowe | Ta sama architektura, profil release, wersja narzędzi i funkcje |
| Start | ms od startu procesu do gotowości Engine oraz osobno pierwszej użytecznej odpowiedzi WWW lub pulpitu | Zimny i ciepły start, mediana i p95 w powtarzanych próbach |
| Bezczynność | CPU, wybudzenia, przyrost pamięci, I/O i zadania w ustalonym przedziale | Panel zamknięty i otwarty, brak radia i aktywny nasłuch |
| Zależności i utrzymanie | Liczba bezpośrednich i przechodnich pakietów, zależności systemowe, koszt aktualizacji, licencje i liczba adapterów | Minimalna konfiguracja i wszystkie opcje osobno, opiekun ma móc powtórzyć test |
| Moduły | Graf zależności kompilacji i wywołań, osobne testy kontraktów | Zero cykli, GUI i sterownik oddzielone od protokołu, opcje wyłączone nie uruchamiają usług |
| Rozszerzalność | Próba podłączenia wirtualnego TNC i nowego klienta przez istniejący kontrakt | Bez powielania AX.25 i dodawania zależności GUI do silnika |

Zapisać system, wersje, zakres danych, liczbę prób i źródło pomiaru. Nie porównywać bezpośrednio różnych miar pamięci systemów. Dla sprzętu bez systemu operacyjnego mierzyć odpowiedniki RAM, flash, cykli i czasu gotowości. Dla Station dodatkowo obowiązuje HW-003. Nie zmierzono parametrów nowych produktów.

## Pomiar zadania 1 — fe8a42f, 2026-12-16

Debian 13 x86_64, AMD EPYC 9V74, rustc 1.88.0 (6b00bc388), domyślny profil release. Po `cargo build --locked --release --example virtual_link` rozmiar pliku wynosił 461 376 B. `cargo tree --locked` pokazało tylko upr-engine, zero zewnętrznych pakietów Cargo.

Uruchomiono `target/release/examples/virtual_link N` kolejno 11 razy dla każdego N. Jedna runda obejmuje dwie transmisje UI w przeciwnych kierunkach z kontrolą danych i odbiorem bajtowym. Mierzono od momentu przed fork/exec do powrotu wait4 (CLOCK_MONOTONIC), CPU procesu potomnego jako sumę czasu użytkownika i systemowego, szczyt RSS z ru_maxrss. Wyjście skierowano do pliku. W każdej kolumnie podano medianę i maksimum.

| N | Czas rzeczywisty [ms] | CPU [ms] | Szczyt RSS [KiB] |
|---:|---:|---:|---:|
| 1 | 1,190 / 1,750 | 0,961 / 1,477 | 948 / 996 |
| 100 000 | 108,718 / 127,671 | 105,664 / 127,416 | 924 / 968 |

Wyniki obejmują uruchomienie i zamknięcie procesu, oba kodeki, transport, kontrolę i wypisanie wyniku. Nie wyizolowano kosztu samego kodeka. Różnice RSS między seriami nie dowodzą spadku zużycia przy obciążeniu. Brak pomiarów SBC, pracy ciągłej, bezczynności usług i innych systemów.
