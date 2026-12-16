# AX.25 — audyt silnika poprzedniej generacji

> Etap D. Pierwsze obserwacje S są historyczne. [Ponowienie na S i T](TEST-VECTORS.md) rozdziela przypadki, poprawia DISC w COMP-001 i zastępuje kryterium stanu dla R. W razie różnic pierwszeństwo ma [zaktualizowana macierz](PROTOCOL-COMPLIANCE.md).

[Rewizje S i T oraz źródło A](REFERENCES.md). Pliki [link.rs](https://github.com/SP5ME/UPR-Station/blob/99365aeca9a0a94be0e50dbadae3c7c69b7e7ae1/src/link.rs), [ax25.rs](https://github.com/SP5ME/UPR-Terminal/blob/9e517ee6426387f38eacc0b2008a9640076ab256/src/ax25.rs) i tests/link.rs są bajtowo identyczne pomiędzy produktami. L oznacza wiersze src/link.rs. Próby dodatkowe wykonano na S. Wspólny kod uzasadnia przegląd obu produktów, ale nie dowodzi identycznego zachowania ich otoczenia.

## Próby różnicowe w pamięci

Rust 1.88, wydanie języka 2024. Tymczasowy program poza repozytorium importował oryginalne moduły ax25 i link przez path. Bez transportu i RF. Czasy w ms, wartości ramek szesnastkowe. Odtworzenie przez Engine::new z domyślnymi parametrami (L263–276), LOCAL i REMOTE bez ścieżki, komenda C=1 u adresata i C=0 u nadawcy, odpowiedź odwrotnie. Każda próba bada zdarzenia silnika, nie fizyczne wyjście.

| ID | Bodziec i zaobserwowany wynik | Ocena i test docelowy |
|---|---|---|
| COMP-001 | LOCAL.connect_on(slot 0, REMOTE, t=0, interfejs 1), przed UA odebrano DISC 53 na tym samym interfejsie w t=1. Silnik zwrócił UA 73 i zamknął sesję (L867–871). | Niezgodne z A §6.3.6.2. Według tekstu DM z F i rozłączenie. Dla R diagram C4.2 wymaga DM i pozostania w stanie 1. Sprawdzić również odwrotną kolejność i równoczesne identyczne komendy. |
| COMP-002 | REMOTE z autonegotiation=true otwiera SABM w t=0, LOCAL odpowiada UA w t=1. W XID z t=2 wpisano w info[15..17] wartość 512 bitów big-endian (PI=6). LOCAL odpowiada XID w t=3, potem send 128 bajtów w t=4 emituje I o długości 128. | Przekroczono limit 64 B z A §6.3.2. L621–671 tworzą odpowiedź i buforują parametry tylko bez sesji. Obsługa odpowiedzi L671–713 działa inaczej. tests/link.rs L394–425 bada drugi kierunek. Wymagać obu kierunków, także z danymi w kolejce. |
| COMP-003 | Kontynuacja COMP-002. RNR 25 potwierdza I w t=6. W t=5006 tick wysyła RR 11. Po każdym poll odpowiedź RNR 35 po 1 ms, kolejny tick po 5000 ms. Po dziesiątej odpowiedzi zamknięcie z limitem prób. Powtórzono na świeżym łączu SABM bez XID, z tym samym wynikiem po dziesiątej odpowiedzi. | A §6.4.9 przewiduje powrót do T3 po RNR na poll. L998–1024 utrzymują T1 i nie zerują prób przy busy, L1069–1078 wyczerpują N2. Testować rozróżnienie ciszy od żywego, zajętego partnera oraz wznowienie RR. |
| COMP-004 | Frame.encode → Frame.decode → receive_on. SABM 3F z niedozwolonym info 80 F0 41 daje UA 73 i Established. DISC 53 z tym samym polem daje UA i zamknięcie. | A §4.3.3.1–3 zabrania pola informacji. Potwierdzono przyjęcie wadliwych wejść. Ustalić reakcję według stanu, bez automatycznego rozszerzania reguły DM. Porównać kontrolę SABME L735–738 z SABM L763–791. |
| COMP-005 | W otwartej sesji powyżej TEST F3 z 80 F0 41 nie emituje zdarzeń. | Brak echa wymaganego przez A §4.3.3.8 dla badanego przypadku. Testować również pustą treść, P/F i brak zmiany numeracji na poprawnie otwartym łączu. |
| COMP-006 | Drugi SABM 3F bez danych od REMOTE na interfejsie 2 przy zajętym 1 nie emituje zdarzeń. Następnie na 1 ramka I 00 z PID 08 i 80 F0 41 daje status o PID i RR 21 bez Data. | Ograniczenie izolacji oraz brak ścieżki składania. To obserwacja obsługi PID, nie test pełnej procedury po negocjacji v2.2. |

## Stany i przejścia

Porównanie z A §§6.3–6.5 i modelem SDL. Brak slotu reprezentuje rozłączenie. Stan odzyskiwania częściowo ukryty w polling, pending, busy i deadline. Sama liczba wariantów enum nie przesądza zgodności.

| Stan i zdarzenie | Działanie kodu | Pozostałe warunki do weryfikacji |
|---|---|---|
| Brak slotu, lokalne connect | L337–393 sprawdza zajętość, ścieżkę i partnera, inicjuje SABM(E) | Równoległe porty, odrzucenie własnego znaku |
| Brak slotu, SABM(E) lub DISC | L714–810 przyjmuje lub odmawia, odwraca trasę, DISC bez łącza daje DM | Limity wejść, niepełna ścieżka, niepoprawne pola U |
| Connecting, UA z F | L876–920 przechodzi do Negotiating lub Connected | UA bez F, spóźniona odpowiedź po zmianie trybu |
| Connecting, DM/FRMR | L833–866 ograniczony powrót z SABME do SABM | Polityka kompatybilności, nie uniwersalna reguła. L1217–1290 testuje brak pętli |
| Connecting, lokalne anulowanie | L438–458 usuwa podstawową próbę, rozszerzona przechodzi przez DISC | Sprawdzić asymetrię i kolizje COMP-001 |
| Negotiating, XID, DM/FRMR lub czas | L671–713, 812–832, 1080–1097 kończą negocjację. L928 dopuszcza odbiór I. Wysyłka czeka na Connected | Zmiana N1 po zakolejkowaniu, błędna odpowiedź, zgodność trybu |
| Connected, I/S | L928–1040 aktualizują ACK, V(R), REJ i zajętość. Nieprawidłowe N(R) inicjuje reset | Sprawdzić utratę danych i komunikaty po resecie, wielokrotne REJ |
| Connected, timeout | L1102–1114 RR z P. Odpowiedź F steruje ponowieniem | COMP-003, utrata poll i opóźniony F |
| Connected, FRMR lub ponowny SABM(E) | L1041–1056 ponowienie ustanawiania, L714–800 nowy stan sekwencji | Sprawdzić sygnalizację utraty kolejki i kolejność zdarzeń |
| Disconnecting, UA/DM lub timeout | L867–925, 1069–1078, 1101 zamknięcie lub ponowienie DISC | Jednoczesny DISC, późne I i powtórzone UA |
| Utrata transportu | L1121–1147 rozróżnia całość i pojedynczy interfejs | Brak zdarzeń ze starego połączenia po odtworzeniu slotu |

## Numeracja, okna i czasy

- L4–9 i 525–581. Osiem slotów na Engine, 16 KiB kolejki na sesję, RX N1 256, okno 1. V(S) rośnie przy nowej I modulo 8/128. Oczekująca para (seq, data) pełni rolę granicy V(A), brak niezależnego okna wielu ramek. ACK równy V(S) usuwa pending, równy jego seq nie przesuwa okna. Retransmisja odtwarza N(S) z bieżącym V(R). Nie wystarczy zwiększyć stałej okna.
- L929–995. N(S)=V(R) przesuwa odbiór, pozostałe wywołują REJ z tłumieniem powtórzeń. RR jest natychmiastowe. T2 opcjonalny (§6.7.1.2). L935 i 1025–1036 wyróżniają SREJ bez ACK i selektywne powtórzenie pojedynczej ramki. Brak bufora do porządkowania wielu ramek. L130–158 oferuje implicit REJ. Brak potwierdzenia generowania RNR dla lokalnego przeciążenia (§6.4.10).
- L263–276, 543–575 i 1063–1118. Domyślne T1=5 s, T3=180 s, N2=10, paclen=128. Jeden termin zależy od stanu. Brak osobnego TR210. Zegar dostarczany jako now umożliwia kontrolę granicy przed, w chwili i po timeout. Testować opóźnienie rzeczywistego wyjścia względem Event::Transmit i skok czasu SBC.
- L34–186. Parser XID sprawdza format grup i parametry, łączy N1 przez minimum, T1 i próby przez maksimum, k ogranicza do jedności. L329–335 i 658–670 bufor do 32 ofert na 30 s wyszukuje tylko po partnerze. Zweryfikować przenikanie XID między portami. L459–482 dzieli dane przed wysłaniem, więc ponownie sprawdzić limit po negocjacji.
- A §§2.4, 6.6, C6. Podział strumienia na N1 z PID F0 (L287, 475–478) nie zachowuje granic jednostki warstwy wyższej. L961–974 przekazuje wyłącznie F0. Oddzielnie przetestować flagę pierwszego segmentu, licznik pozostałych, wewnętrzny PID, TR210, utratę, duplikaty, limit pamięci oraz niezależność sesji. Mechanizm dotyczy właściwego profilu v2.2.
- L355–362, 585–614. Zdalny znak z SSID jest unikalny w silniku. Sprawdzenie interfejsu następuje po wyszukaniu. S src/station.rs L866–874 i 925–935 filtruje port i wybiera osobny silnik skrzynki. Ryzyko błędnego wyboru długości pola sterującego przy rozszerzeniu do wielu tras. Propozycja DEC-003.

Nie przeprowadzono wyczerpującej eksploracji wszystkich kombinacji SDL, korekt późniejszych rewizji ani weryfikacji bitowej na antenie. [Macierz i dalsze próby](PROTOCOL-COMPLIANCE.md).
