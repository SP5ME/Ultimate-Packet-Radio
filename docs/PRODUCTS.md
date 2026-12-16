# Rodzina UPR

Engine jest komponentem technicznym. Station uruchamia własną instancję jako niezależną usługę Linux, Terminal lokalną wewnątrz aplikacji desktopowej. Terminal nie jest klientem Station. Przyszły UPR TNC powinien współpracować z klientami innych autorów. Elektronika, DSP, firmware i nowe produkty pozostają poza inicjalizacją.

## Macierz właściciela do zatwierdzenia

Identyfikator REQ-F-xx jest stały. Kolumna weryfikacji podaje planowany test akceptacyjny nowej generacji, a nie deklarację dostępności. Dla każdej pozycji „nie” sprawdzić też brak operacji w API i zależności produktu.

ID | Funkcja | Terminal | Station | Próba
---|---|---|---|---
REQ-F-01 | AX.25 | tak | tak | Połącz, wymień dane, rozłącz
REQ-F-02 | KISS TCP | tak | tak | Wznowienie po EOF
REQ-F-03 | KISS Serial/USB | tak | tak | Odłączenie portu w trakcie zapisu
REQ-F-04 | KISS BLE | tak | tak | HW-001 i HW-002
REQ-F-05 | Wiele TNC | tak | tak | Zerwij tylko jeden transport
REQ-F-06 | Wiele sesji | tak | tak | Dwie sesje z różnymi zegarami
REQ-F-07 | Monitor | tak | tak | Pokaż ramkę i prawidłowy port
REQ-F-08 | MHeard | tak | tak | Aktualizacja trasy i czasu
REQ-F-09 | YAPP | tak | tak | Porównaj pliki w obie strony i przerwij transfer
REQ-F-10 | Lokalny MailBox | tak | tak | Dostarcz wiadomość do właściwej skrzynki
REQ-F-11 | Digipeater | tak | tak | Oznacz tylko własny następny H
REQ-F-12 | Beacon | tak | tak | Brak TX przed konfiguracją
REQ-F-13 | Komendy radiowe | tak | tak | Odrzuć nieznaną operację
REQ-F-14 | Automatyka radiowa | tak | tak | Reakcja na połączenie bez panelu
REQ-F-15 | Zaawansowane reguły | nie | tak | Harmonogram i anulowanie
REQ-F-16 | Rozbudowane statystyki | nie | tak | Retencja po restarcie
REQ-F-17 | Historia | tak | tak | UTF-8 rozcięte pomiędzy ramkami
REQ-F-18 | Telegram | nie | tak | Awaria usługi nie blokuje ACK
REQ-F-19 | MQTT | nie | tak | Symulowany broker offline
REQ-F-20 | Panel WWW | nie | tak | Zamknij panel przy aktywnej sesji
REQ-F-21 | Autoryzacja WWW | nie | tak | Odmowa operacji bez uprawnień
REQ-F-22 | Natywne powiadomienia | tak | nie | Wyłączone powiadomienie nie pojawia się
REQ-F-23 | Usługa systemowa | nie | tak | Start i zatrzymanie bez logowania

Podstawowa automatyka dotyczy pracy radiowej. Rozszerzenia harmonogramowe i integracje należą do Station. Lokalny mechanizm IPC pozostaje dopuszczalny w Terminalu. [Dodatkowe funkcje znalezione w kodzie](LEGACY-AUDIT.md) wymagają DEC-011. Wzmianka o UPR Node w historycznym README nie ustanawia zakresu prac.
