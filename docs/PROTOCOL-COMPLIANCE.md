# Macierz zgodności

## Etap 2 — sesje

[Wektory wejściowe](TEST-VECTORS.md) odtworzono [bez kodera UPR](../crates/upr-engine/tests/comp.rs). Wszystkie siedem testów przeszło. Wynik dotyczy wymienionych ścieżek.

| ID | Sprawdzony wynik UPR |
|---|---|
| COMP-001 | DISC podczas SABM w R daje DM z F=P i zachowuje próbę połączenia według C4.2. |
| COMP-002 | N1 partnera 64 B i k=1 przed i po UA, lokalne N1 256 B. Pozostałe interfejsy i porty izolowane. |
| COMP-003 | Odpowiadający RNR po pełnym ACK przechodzi na T3. Jedenaście cykli poll i wznowienie przez RR. |
| COMP-004 | SABM i DISC z zabronionym info generują błąd bez zwykłego UA. V ma odrębną obsługę FRMR. |
| COMP-005 | TEST w v2.2 zwraca oryginalne bajty i F=P, bez przesunięcia numeracji. |
| COMP-006 | Niezależne sesje tych samych znaków oraz jedno dostarczenie 257 B po dwóch I modulo 128 przy jawnie włączonym C6. |

[Implementacja C4](../crates/upr-engine/src/link/c4.rs) obejmuje REJ i pojedynczy SREJ. F=0 nie potwierdza wcześniejszych I. Przy luce poza oknem selektywnym stosowany jest REJ. [C5](../crates/upr-engine/src/xid.rs) obsługuje półdupleks, kierunkowe N1/k i większe T1/N2. Wobec rozbieżności R §6.3.2 i C5.3 inicjator może negocjować przed połączeniem albo po UA. Przed połączeniem po odmowie lub wyczerpaniu TM201 próbuje SABM z ograniczeniami V, po UA zachowuje potwierdzone limity. Bez zmiany modulo w czynnej sesji.

[C6](../crates/upr-engine/src/segment.rs) używa PID 08 i do 128 segmentów. Sygnalizacja bitu 22 jest jawnym wariantem interoperacyjności według rys. 4.5 R. Nie stanowi potwierdzonej uniwersalnej interpretacji. Licznik wykrywa niespójny porządek, a integralność samych bajtów zależy od FCS po stronie TNC. Wielokrotny SREJ i rozszerzony PID poza profilem. Nie potwierdzono każdego przejścia SDL, czasów rzeczywistego medium ani pełnej zgodności V/J/R. [Próby niezależne](TESTING.md).

## upr-engine — zakres zadania 1

Oznaczenia [źródeł](STANDARDS.md) oraz [wyniki testów](TESTING.md). Potwierdzenie dotyczy wymienionych wektorów. Pełna zgodność protokołów pozostaje niezweryfikowana.

| Moduł i podstawa | Sprawdzony zakres | Granice |
|---|---|---|
| [AX.25](../crates/upr-engine/src/ax25.rs), V/J/R rozdz. 3–4 | AX-01–03, adresy, EA, C/R, H, SSID, trasy odpowiednio do 8/2/8, I/S modulo 8 i 128 w v2.2, U z jednym oktetem sterowania | Profil i modulo podaje wywołujący. V tylko modulo 8. Bez HDLC, FCS, rozszerzonego PID i wielokrotnego SREJ. XID i FRMR mają surową treść |
| COMP-004 i COMP-005 | Odrzucenie nadmiarowego info w badanych ramkach sterujących i zachowanie danych TEST w v2.2 | Bez reakcji sesji ani generowania odpowiedzi. Wszystkie COMP-001–006 pozostają otwarte |
| [KISS](../crates/upr-engine/src/kiss.rs), K §§2–4 | K-01, INT-01, porty 0–15, typy 0/1/2/3/5, przezroczystość także typu, powrót po przepełnieniu | Limit odbioru domyślnie 4096 bajtów z typem po dekodowaniu. Brak nadawania 4/6/FF. Każdy interfejs wymaga własnego dekodera. [feed](API.md) przetwarza cały fragment, InvalidEscape zachowuje składanie |
| [Transport](../crates/upr-engine/src/transport.rs) | VT-01, dwie ograniczone kolejki FIFO, atomowy zapis, izolacja i utrata połączenia | Jednowątkowy. Porzucenie końca usuwa kolejki. Przy ponownym połączeniu użytkownik biblioteki musi utworzyć świeży dekoder lub wywołać reset. Bez sprzętu i testów interoperacyjności |

## Macierz zgodności poprzedniej generacji

Punkty dotyczą [A](REFERENCES.md). W obu produktach identyczne pliki w src, o ile nie podano inaczej. Wynik dotyczy jedynie wskazanego przypadku. [Próby COMP](AX25-AUDIT.md) mają pierwszeństwo przed ogólną oceną testów. Zakres wydania pozostaje otwarty.

| Wymaganie i źródło | Dowód | Wynik i brakujący test |
|---|---|---|
| REQ-AX25-01 adresy, SSID, EA, H, C/R, §3.12 | ax25.rs 9–32, 100–153, 260–283, digipeat.rs 6–25, tests/link.rs 157–176 | Częściowy. Przesunięcie znaków, maska SSID, granica 10 adresów i odwrócenie trasy. Zweryfikować padding, bity zarezerwowane i długość trasy dla wersji. |
| REQ-AX25-01 I/S/U, PID, P/F §§3–4 | ax25.rs 93–99, 154–192, 301–410 | Przeszły round-trip i błędna długość extended. Wymagać niezależnych wektorów, nie tylko własnego kodera. Sprawdzić PID rozszerzony i granicę 256 B. |
| REQ-AX25-02 SABM/E, UA, DM, DISC §§4.3.3, 6.3 | link.rs 714–928, tests/link.rs 227–282, 471–489 | Częściowy. COMP-001 niezgodny, COMP-004 brak walidacji. Sprawdzić wszystkie kolizje i odpowiedzi F. |
| REQ-AX25-02 TEST i UI §§4.3.3.6, 4.3.3.8 | COMP-005, automation.rs 391–443, S station.rs 875–935 | TEST bez echa także po powtórzeniu z poprawnym SABM. UI beacon działa w e2e. Sprawdzić UI z P w różnych stanach. |
| REQ-AX25-02 FRMR, reset §§6.3.2, 6.5 | link.rs 812–866, 1041–1056, 1248–1271 | Obsługa odbioru i fallback częściowe. Nie ustalono zgodności wszystkich przypadków v2.0. |
| REQ-AX25-03 XID §§4.3.3.7, 6.3.2 | link.rs 34–186, 621–713, tests/link.rs 283–470 | COMP-002 niezgodny. Testować brakujące i powtórzone PI, jednostki bit/oktet, k, N1, T1, N2, tryb, REJ i dupleks. |
| REQ-AX25-04 I, NR, NS, RR, REJ §§6.4.1–8 | link.rs 525–581, 929–995, tests/link.rs 47–105, 144–226 | Działa badany profil k=1. Brak wielu niepotwierdzonych I. Sprawdzić pełne zawinięcia w obu trybach z utratą ACK. |
| REQ-AX25-04 SREJ §4.3.2.4 | link.rs 564–568, 935–936, 1025–1036 | Selektywne powtórzenie przy k=1 przetestowane. Nie potwierdzono generowania SREJ ani buforowania luk. Decyzja o profilu. |
| REQ-AX25-04 RNR §§6.4.9–10 | COMP-003 | Rozbieżność timera przy odpowiedzi busy. Sprawdzić lokalne przeciążenie i odblokowanie bez utraty danych. |
| REQ-AX25-05 timery §§6.4.11, 6.7 | link.rs 1063–1118, tests/link.rs 70–96, 133–156 | Uproszczone. Potwierdzono ponowienia i limit w wybranych przypadkach. T2 zalecany. Testy T1/T3 przy opóźnieniu, N2=granica. |
| REQ-AX25-06 segmentacja §§6.6, 6.7.1.13, C6 | COMP-006 | Brak składania 08 w badanym torze. Sprawdzić dwa równoległe strumienie po XID oraz TR210. |
| REQ-CORE-02 wiele łączy §§2.4–2.6, C3/C4 | tests/link.rs 106–132, COMP-006 | Osiem wejść i odmowa dziewiątego przetestowane. Druga droga do tego samego partnera ograniczona. |
| REQ-KISS-01 obramowanie i port | kiss.rs 1–88, transport.rs 158–214 | Testy escape i przepełnienia przeszły. Ocena względem K poniżej. Dodać port 12, wszystkie granice i nieznane polecenia. |


Kryterium dla nowego silnika obejmuje ślad wejść, wyjść i zmian stanów zgodny ze zweryfikowaną rewizją oraz niezależną próbę interoperacyjności. Dziedziczenie wyniku z S/T jest niedopuszczalne.

## Etap D — wynik ponownej weryfikacji

Poniższe oceny uściślają wcześniejszy przegląd A. Zastosowano [V, J, R, K](STANDARDS.md). Niezależne wejścia i pełny opis [prób na obu poprzednikach](TEST-VECTORS.md). Brak oceny pełnej zgodności któregokolwiek produktu.

ID | V z 1984 | J z 1998 | R z 2017, wynik i rozstrzygnięcie
---|---|---|---
COMP-001 | §2.4.3.5.2 DM i rozłączenie dla różnych komend | §6.3.6.2 również DM i rozłączenie w tekście | C4.2 s.89 ma pierwszeństwo nad §6.3.6.2. Dla DISC w Awaiting Connection F=P, DM i pozostanie w 1. S/T UA i usunięcie sesji. Niezgodność odpowiedzi we wszystkich trzech porównaniach. Sprawdzić osobno odwrotny kierunek w C4.3.
COMP-002 | Brak XID v2.2 | §6.3.2 dowolny moment, przyjęty limit 64 B przekroczony | §6.3.2 i C5.3 rozbieżne czasowo. C5.1 uwzględnia N1. Przed SABM wynik 64 poprawny, po UA 128 mimo odpowiedzi na XID. Nie oceniać samego momentu jako bezspornego naruszenia. Przenikanie N1 między interfejsami narusza REQ-CORE-02.
COMP-003 | §2.4.4.7 i .9 określają T1 i poll, bez identycznego kryterium T3 | §6.4.9 powrót do T3 | C4.5b s.95 po RNR F=1 i pełnym ACK uruchamia T3, RC=0. S/T zamykają sesję mimo odpowiedzi. Niezgodne w badanej ścieżce v2.2.
COMP-004 | §§2.3.4.3.1–3 zakazują info i uwzględniają FRMR | §§4.3.3.1–3 zakazują info | C4.1 s.88 i C4.4a s.91 rozróżniają błąd M. Normalne przyjęcie obu komend w S/T jest błędem. Nie narzucać FRMR z V w v2.2.
COMP-005 | Nie potwierdzono obowiązku TEST | §4.3.3.8 odpowiedź TEST | R §4.3.3.8 i rys. 4.5 bit 13. Brak echa w S/T dla krótkiego poprawnego TEST. Dotyczy silnika, bez próby pełnego toru radiowego.
COMP-006 | Brak podstaw do wymagania C6 | §§2.4, 6.6 i C6 dla v2.2 | R C6.2 rozróżnia I i UI. Dwa I w modulo 128 potwierdzone bez złożenia. Brak funkcji docelowej, nie dowód złamania wynegocjowanej opcji. Druga droga to osobny wymóg UPR.
REQ-AX25-01 | do 8 przekaźników | do 2 | R do 8. S/T ax25.rs L134 dopuszcza 10 adresów razem z końcami. Brak potwierdzenia ograniczenia TX w profilu J.
REQ-AX25-04 | REJ | wariant mieszany | R §4.3.2.4 SREJ jako odpowiedź. L935–936 S/T badają P/F, brak potwierdzenia pełnej walidacji roli C/R i zmiany kolejności dla k większego od 1.
REQ-KISS-01 | K §§2–3 | K §4 | K1 zaliczony na S/T. kiss.rs L52–64 nadaje wyłącznie typ danych. S station.rs L866 filtruje polecenia. Nie wykazano nadawania 1/2/3/5 przez tę ścieżkę. Dotychczasowy zakres częściowy, K2/K3 i fizyczne TNC niezweryfikowane.

## Kontrola po zgłoszeniu KISS TCP i utraty sesji (9abd879)

Zakres kontroli obejmuje ścieżkę KISS TCP, modulo 8, RR, retransmisję przez digi i utratę interfejsu. Źródła J/R i KISS według [STANDARDS](STANDARDS.md). Bez próby RF i bez logu serwera Dire Wolf.

- **Potwierdzona niezgodność, otwarta.** W profilu R po wyczerpaniu N2 w stanie Recovery na sprawnym interfejsie silnik kończy sesję bez DM. Przedmowa daje SDL pierwszeństwo nad §§6.4.11 i 6.5 (reset). R, rys. C4.5c, s. 96 wymaga DM jako odpowiedzi z F=0 (0x0F) przed przejściem do stanu rozłączonego. Wektor dla [C4](../crates/upr-engine/src/link/c4.rs) z użyciem open z tests/link.rs: N2=2, T1=5000 ms, jedna I z PID F0 w t=0, brak RX. W t=5000 i 10000 wyszło RR P=1, w t=15000 jedynie Fault(Timeout) i Closed. Nie stosować tej procedury po utracie transportu.
- **Ryzyko czasowe.** J/R §6.7.1.1 zaleca uwzględnić liczbę digi i czas wymiany maksymalnej ramki. T1 z konfiguracji (domyślnie 5 s) nie skaluje się automatycznie z trasą. Silnik uruchamia go przy wystawieniu I, przed zapisem KISS. Monitor TX oznacza przyjęcie do kolejki, bez dowodu emisji RF. Brak danych do doboru optymalnego T1 dla zgłoszenia.
- **Odtworzono** w teście routed_poll_missing_ack_then_tnc_reconnect skrzyżowanie zapytań RR, ponowienie I po odpowiedzi F=1 z N(R)=0, późniejsze ACK i DM F=1 po utracie sesji. To inny przypadek niż DM F=0 powyżej.
- **Odtworzono** na lokalnym TCP w teście idle_tcp_is_not_eof_and_peer_fin_ends_the_session zamknięcie kierunku nadawczego przez serwer. Odczyt 0 bajtów powoduje EOF, reset interfejsu i usunięcie sesji. Brak danych (WouldBlock) tego nie powoduje. Transport odrzuca też kompletne ramki z bieżącej partii, jeśli kolejny odczyt tej partii zwróci EOF. Warto rozdzielić zachowanie zapisu diagnostycznego i usuwanie spóźnionych zdarzeń sesji.
- **Nieustalone** źródło EOF i wcześniejszego ostrzeżenia o ramce nadzorczej. Monitor rozpoznaje długość pola sterującego I/S według lokalnej sesji. Bez kontekstu modulo 128 drugi oktet RR może wyglądać jak dane. Potrzebne bajty KISS oraz log Dire Wolf i kierunek FIN/RST z tego samego czasu.
