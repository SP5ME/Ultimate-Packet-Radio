# Testy właściciela — wersja robocza

Pobierz artefakt z zakładki Actions, rozpakuj ZIP, sprawdź SHA-256 archiwum według dołączonej sumy i rozpakuj archiwum. Uruchom z konsoli upr-station na Linux albo upr-terminal (Windows upr-terminal.exe). Pakiety są testowe, bez instalatora. Ze źródeł użyj `cargo build --workspace --locked` i katalogu target/debug.

1. Zacznij bez podłączonego nadajnika. Uruchom bez parametrów. Station wypisze adres panelu, Terminal dodatkowo spróbuje otworzyć przeglądarkę (wyłączenie przez UPR_NO_OPEN=1). Użyj całego adresu na tym samym komputerze. Fragment #token daje kontrolę nad radiem, chroń konsolę i historię. Panel słucha na 127.0.0.1. Opcja --port ustala port HTTP zamiast losowego.
2. Sprawdź domyślny angielski, przełącz na polski. Wybierz KISS TCP i adres lokalnego symulatora, np. 127.0.0.1:8001, port KISS 0 i znak. Drugi program podłącz z innym znakiem do drugiego końca symulacji. Uruchomienie TNC umożliwia automatyczne odpowiedzi radiowe. Używaj tylko zaufanych sieci i dozwolonych znaków.
3. Nawiąż sesję do drugiego znaku, wymień tekst w obu kierunkach, rozłącz, sprawdź monitor i listę słyszanych stacji. Przerwij TCP, przywróć serwer i sprawdź powrót bez wznowienia starej sesji. Automatyczny odpowiednik podstawowej wymiany bez RF uruchamia `python3 scripts/smoke.py target/debug` z katalogu projektu.
4. Po zatrzymaniu TNC sprawdź Serial/USB (8N1, np. /dev/ttyUSB0 lub COM3) albo BLE (bezwzględna ścieżka do profilu według scripts/ble/README.md w źródłach). Zanotuj system, model, firmware, port i wynik bez tokenu.
5. Zamknięcie karty pozostawia proces i radio aktywne. Zatrzymaj TNC i zakończ program przez Ctrl+C. Do startu bez obsługi służy --config z nazwą pliku JSON, np. `{"call":"TEST-1","kind":"tcp","endpoint":"127.0.0.1:8001","port":0}` wyłącznie w symulacji.

Panel obsługuje jeden TNC i port na proces. Wersja lokalna nie zastępuje jeszcze zdalnej administracji Station ani natywnego pulpitu Terminala. Pełny MailBox, transfery YAPP, retransmisja przez digipeater w aplikacji, instalatory i pełna zgodność wyglądu pozostają do migracji. Sprawdzenie na fizycznych TNC, BLE i SBC pozostaje otwarte.

W symulacji można dodatkowo uruchomić beacon w ustawieniach po połączeniu TNC. Podaj adresata, tekst 1–256 bajtów UTF-8 i okres 30–86400 sekund. Pierwszej ramki UI oczekuj po pełnym okresie. Zatrzymaj beacon osobnym przyciskiem. Zamknięcie karty nie zatrzymuje nadawania. Utrata TNC wyłącza beacon.
