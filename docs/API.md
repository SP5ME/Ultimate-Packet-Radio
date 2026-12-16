# Kontrakty — propozycja DEC-006

Nie ustanowiono publicznego API, formatu sieciowego ani stabilnego ABI. Poprzednik używa Event w S/T src/link.rs L227–238, Request i Reply w S station.rs L215–225 i 1010. T desktop/src/main.rs L293–305 uruchamia runtime, który wiąże loopback (runtime.rs L85).

| Kierunek | Minimalny sens komunikatu | Obsługa niepowodzenia |
|---|---|---|
| Aplikacja → Engine | Połączenie ze znakiem i trasą na określonym interfejsie i porcie, dane lub rozłączenie identyfikowane przez sesję | Odrzucić błędny znak, nieaktualną sesję i pełną kolejkę bez częściowego przyjęcia |
| Engine → aplikacja | Zmiana stanu, odebrane bajty, zajętość, przyczyna zamknięcia | Oddzielić przyjęcie do kolejki od potwierdzenia AX.25. Po luce zdarzeń odświeżyć stan |
| Transport → Engine | Bajty, otwarcie, błąd, utrata wraz z identyfikatorem generacji połączenia | Pominąć spóźnione zdarzenia zamkniętego połączenia |
| Operator → adapter | Zapytanie o stan lub dozwolona operacja | Station sprawdza uprawnienia przed zmianą. Terminal ogranicza dostęp do lokalnego hosta aplikacji |

Nie udostępniać surowej komendy systemowej ani tajnych pól w migawce. Test kontraktu powinien odtworzyć podwójne rozłączenie, ponowne użycie tego samego slotu i powolnego subskrybenta. Wybór IPC, wersjonowanie i zgodność ze starymi klientami pozostają otwarte.
