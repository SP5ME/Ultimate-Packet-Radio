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

## Etap 2 — sesje AX.25

[Engine](../crates/upr-engine/src/link.rs) jest synchroniczny. Jeden lokalny znak na instancję. Po attach kluczem drogi są Interface, Port KISS i Generation. Po detach wymagaj większej generacji. SessionId zachowuje ważność do Closed, także podczas resetu łącza. Dla odroczonych zdarzeń używać receive_for z identyfikatorem sesji. Z samych bajtów RF nie da się rozpoznać starej generacji. Dla nowego połączenia transportowego wymienić również dekoder KISS.

- [Przykład](../crates/upr-engine/examples/virtual_session.rs) łączy dwa silniki. connect używa ustawień portu, connect_mode wybiera modulo partnera. connect_negotiated rozpoczyna XID przed SABM(E). negotiate rozpoczyna XID po UA. send przyjmuje dane do kolejki. busy sygnalizuje lokalne RNR/RR. ui i test działają bez sesji. disconnect rozpoczyna zwalnianie łącza.
- tick przyjmuje niemalejący czas w ms od zera. Każdy timer obsłużyć najwyżej raz na wywołanie. Obsłużyć w kolejności wszystkie zwrócone zdarzenia, także z tick. Tx oznacza ramkę bez FCS przekazaną do wysłania, bez potwierdzenia partnera. Odpowiedzialność wywołującego obejmuje ograniczenie kolejki transportu i odrzucenie zdarzeń starej generacji. Reset czyści dane oczekujące i niepotwierdzone. Nie odtwarzać ich automatycznie.
- Codec::decode_with zachowuje częściowy nagłówek w DecodeError, w tym dostępne oktety, etap walidacji, adresy, C/R, typ i P/F. Nieznane pola pozostają None. Engine wybiera modulo z sesji i stosuje osobne limity ramki, I, UI i sterowania. Zwykłe decode zachowuje wcześniejszy kontrakt.
- Ograniczenia implementacyjne na instancję to 32 pary interfejs/port (historia generacji pozostaje po detach) i 32 konteksty partnerów łącznie z oczekiwaniem XID i składaniem UI. Domyślnie 16 wiadomości w kolejce na sesję, konfigurowalnie 1–128, jednostka do 65 536 B. Okno i bufor luk zależą od k. Brak wątków i gromadzenia historii zdarzeń.
- Limit bezpieczeństwa AX.25 wynosi 8300 B, UI 256 B, informacje sterujące do 1024 B z ograniczeniami rewizji, N1 do 8191 oktetów w profilu XID. Przy większych ramkach odpowiednio dobrać limit KISS (typ + cała ramka). Domyślne 4096 B KISS nie pokrywa maksimum AX.25.
- T1, T3, TM201 i TR210 są niezależne między sesjami. Natychmiastowe ACK zamiast opcjonalnego T2. Przy zmniejszeniu N1/k sprawdzić oczekujące dane przed nadaniem. Odrzucić zmianę sprzeczną z ramkami już wysłanymi lub rozpoczętym podziałem. Bez uzgodnionego C6 tylko F0 może być dzielony jako strumień oktetów. Przyjąć PID 08 w I wyłącznie przy lokalnym params.segment, w UI osobno przy ui_segment. Obie opcje domyślnie wyłączone.
