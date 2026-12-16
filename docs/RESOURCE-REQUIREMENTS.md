# Profil zasobów Station

Wymaganie REQ-PERF-01. Raspberry Pi Zero 2 W, 3, 4, 5, inny SBC ARM32/64 oraz energooszczędny x86-64 to kandydaci do porównania, bez potwierdzonego wsparcia.

S link.rs L4–9 i transport.rs L158–214 dają punkt odniesienia. Osiem sesji po 16 KiB oznacza 128 KiB limitu danych oczekujących na silnik, dodatkowo 64 KiB zakolejkowanych bajtów na transport. Nie jest to limit RSS. Dochodzą kopie, narzut małych alokacji, drugi kontekst MailBox, historia, panel i TLS. S update.rs L14 dopuszcza upload do 128 MiB. Zmierzyć szczyt podczas aktualizacji. S history.rs L20–26 ogranicza wiersze, a nie długość pojedynczej linii.

## HW-003 — proponowana procedura

1. Zapisać model, RAM, ABI, system, nośnik, zasilanie, wersję programu, tryb budowania oraz zestaw usług.
2. Porównać spoczynek bez panelu, aktywny monitor, kilka TNC, równoległy YAPP i MailBox oraz niedostępny broker. Powtórzyć z wyłączonymi integracjami.
3. Po rozgrzaniu rejestrować RSS i szczyt, CPU, wątki i zadania, rozmiary kolejek, opóźnienie obsługi T1, bajty zapisane na dysk i wzrost katalogów. Porównać medianę oraz 95. percentyl w tych samych warunkach.
4. Przeprowadzić próbę dobową i serię rozłączeń. Po opróżnieniu kolejek sprawdzić stabilizację pamięci, brak utraty sesji niezwiązanych z awarią i poprawność restartu.
5. Oddzielnie przetestować wolny i pełny nośnik na kopii danych. Rotacja logów i okresowe zapisy statystyk powinny zmniejszyć ruch na microSD. Oceniać utratę ostatnich danych po restarcie.

Nie dopuszczać aktywnego oczekiwania ani nieograniczonych kolejek. Odciążyć tyknięcia protokołu od operacji dyskowych. Zmierzone wartości, pliki pomiarowe i progi akceptacji dopisać do DEC-009. Brak pomiarów sprzętowych.
