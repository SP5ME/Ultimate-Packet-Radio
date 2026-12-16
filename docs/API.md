# Kontrakty — propozycja DEC-006

Nie ustanowiono publicznego API, formatu sieciowego ani stabilnego ABI. Poprzednik używa Event w S/T src/link.rs L227–238, Request i Reply w S station.rs L215–225 i 1010. T desktop/src/main.rs L293–305 uruchamia runtime, który wiąże loopback (runtime.rs L85).

| Kierunek | Minimalny sens komunikatu | Obsługa niepowodzenia |
|---|---|---|
| Aplikacja → Engine | Połączenie ze znakiem i trasą na określonym interfejsie i porcie, dane lub rozłączenie identyfikowane przez sesję | Odrzucić błędny znak, nieaktualną sesję i pełną kolejkę bez częściowego przyjęcia |
| Engine → aplikacja | Zmiana stanu, odebrane bajty, zajętość, przyczyna zamknięcia | Oddzielić przyjęcie do kolejki od potwierdzenia AX.25. Po luce zdarzeń odświeżyć stan |
| Transport → Engine | Bajty, otwarcie, błąd, utrata wraz z identyfikatorem generacji połączenia | Pominąć spóźnione zdarzenia zamkniętego połączenia |
| Operator → adapter | Zapytanie o stan lub dozwolona operacja | Station sprawdza uprawnienia przed zmianą. Terminal ogranicza dostęp do lokalnego hosta aplikacji |

Nie udostępniać surowej komendy systemowej ani tajnych pól w migawce. Test kontraktu powinien odtworzyć podwójne rozłączenie, ponowne użycie tego samego slotu i powolnego subskrybenta. Wybór IPC, wersjonowanie i zgodność ze starymi klientami pozostają otwarte.

## KISS w zadaniu 1 — zmiana API przed scaleniem PR #2

`decoder.feed(chunk, |event| …)` synchronicznie przekazuje kolejne `Result<Packet, Error>`. Zwykły powrót z funkcji odbiorcy kończy obsługę jednego zdarzenia. Po powrocie z feed cały fragment jest przetworzony, także początek kolejnej ramki. Odbiorca powinien obsługiwać błędy bez paniki i ograniczać własne kolejki. Dekoder przechowuje tylko stan jednej ramki na połączenie. Nie gromadzi wyników dla całego odczytu. Zbiorczy Vec uzależniłby pamięć od liczby zdarzeń, a wcześniejszy iterator pozwalał pominąć końcówkę odczytu.

Według [K §3](STANDARDS.md) po FESC błędny kod inny niż FEND zgłaszamy jako InvalidEscape(bajt), pomijamy ten kod i kontynuujemy składanie. Odbiorca może dostać diagnostykę i później pakiet z tej samej ramki. FEND zachowuje funkcję granicy. W UPR po urwanym FESC zgłaszamy TruncatedEscape i odrzucamy niedokończoną ramkę. Overflow zgłaszamy raz i czekamy na FEND. Przy rozłączeniu wywołać reset lub wymienić dekoder.

## AX.25 — wymagania do następnego zadania, bez zmiany API w PR #2

[Codec::decode](../crates/upr-engine/src/ax25.rs) zwraca przy błędzie tylko kategorię. Przykładowo SABM z P=1 i dodatkowym bajtem (sterowanie i dane 3F 00) kończy się UnexpectedInfo. Wywołujący traci już odczytane adresy, rolę i P/F. Tak samo TooLong z końcowego check gubi gotowy nagłówek. Truncated nie wskazuje etapu. Sama kategoria nie wystarczy do wyboru reakcji C4.

Propozycja do oceny przed implementacją sesji — zwracać przyczynę, etap i częściowy kontekst z jednego przebiegu parsera. Alternatywa to osobny odczyt nagłówka i walidacja treści, przydatne do doboru modulo z sesji, ale wymagające kontroli spójności obu etapów. Nie powielać parsera w maszynie stanów. Ograniczony kontekst zwiększa rozmiar błędu, pozwala jednak uniknąć kopiowania treści i ponownej interpretacji wadliwych bajtów.

- Zachować tylko potwierdzone pola celu, źródła, SSID, trasy i roli C/R oraz dostępne oktety sterujące, rozpoznany typ i P/F. Odróżniać brak wartości od zera. Przy równych bitach C/R zachować surowe bity bez przypisania roli. Nie wyprowadzać sterowania przed pewnym EA. Dla U i modulo 8 P/F to bit 4 pierwszego oktetu, dla I/S modulo 128 bit 0 drugiego. Przy ucięciu drugiego P/F pozostaje nieznane.
- Warstwa wywołująca dołącza interfejs, generację połączenia i port KISS. Powiązać lokalny i zdalny adres z właściwą sesją przed interpretacją I/S. Bez wiarygodnego kontekstu nie inicjować odpowiedzi ani zmiany sesji. Reakcję na błąd ustalać według profilu, stanu i SDL, bez automatycznego TX z kodeka.
- Próby odbioru z nagłówkiem AX-01 — 3F 00 zachowuje SABM, komendę i P=1 mimo błędu. 03 bez PID zachowuje UI i P=0. Samo 10 w rozszerzonej ramce I nie dowodzi P=1. Sprawdzić również ucięty adres, błędne C/R oraz zbyt długie I na dwóch portach z identycznymi znakami.

### Rozdzielenie limitów

Obecny max_info w oktetach obejmuje wspólnie I/UI oraz TEST, XID i FRMR. W V dodatkowo obowiązuje pułap 256. Błąd TooLong nie wskazuje źródła ograniczenia. Przed sesjami rozdzielić następujące kontrole zgodnie z [profilem](AX25-PROFILE.md) i [źródłami](STANDARDS.md).

| Warstwa | Wymaganie i próba |
|---|---|
| Ochrona odbioru | Ograniczyć rozmiar wejścia przed alokacją, trasę i kolejki na interfejs. Limit KISS obejmuje typ i całe AX.25 po usunięciu escape. Nie utożsamiać go z N1 ani MTU. Rozróżnić błąd zasobów i naruszenie protokołu. |
| Dane użytkownika | Oddzielić długość wiadomości aplikacji od budżetu jednej I lub UI. Uwzględnić właściwy narzut segmentacji. UI bez sesji ma własny profil interfejsu. Sprawdzić granicę i jeden oktet ponad nią. |
| Informacja sterująca | Weryfikować obecność, strukturę i długość według typu i rewizji, odrębnie dla TEST, XID i FRMR. Zmiana limitu danych I nie może sama odrzucić poprawnej informacji sterującej. Zachować COMP-004/005. |
| N1 i sesja | Oddzielić lokalny limit odbioru i limit odbiorcy ograniczający TX. W XID przeliczać bity na oktety bez zaokrąglania w górę i przepełnienia. Sprawdzić wartości graniczne i niepodzielne przez 8 według wybranej rewizji. Po zmianie ponownie sprawdzić oczekujące dane przed TX. |
| Izolacja | Dwie sesje o limitach 64 i 128 B na różnych drogach. Sprawdzić 64/65 i 128/129 B, zmianę tylko jednego kierunku, reconnect i brak przeniesienia parametrów. Nie zmieniać ustawień całego TNC w wyniku negocjacji jednej sesji. |
