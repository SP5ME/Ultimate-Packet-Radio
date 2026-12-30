# Konfigurator i poradnik — Terminal / Station

Zakres zatwierdzony przez SP5ME: konfigurator przy pierwszym uruchomieniu, opcjonalny poradnik i usunięcie danych po zaznaczeniu opcji dezinstalatora. Prace na `dev`, bez publikacji wydania i bez scalania z `main`.

## Zachowanie

- Brak znaku stacji i brak wcześniejszej decyzji uruchamia konfigurator. Istniejąca skonfigurowana stacja nie dostaje go po aktualizacji. W Station wymagane jest wcześniejsze uwierzytelnienie operatora.
- Etapy: dane stacji i język, TNC, usługi, układ sesji, podsumowanie. Pola znaków są puste, bez przykładów. Przy ręcznym ponownym uruchomieniu pokazują rzeczywiste wartości.
- Szkic pozostaje w pamięci do zatwierdzenia. „Pomiń” i Escape odrzucają szkic, zapamiętują pominięcie i proponują poradnik. Równoległa zmiana konfiguracji powoduje odmowę zapisu starego szkicu. Aktywne sesje blokują konfigurator.
- Nowy profil zapisuje TNC jako wyłączony, z wyłączonym beaconem i digipeaterem. Operator włącza transport w ustawieniach po sprawdzeniu radia. Kreator wykorzystuje istniejący test TCP, listę portów oraz skaner BLE/GATT; nie wysyła testowej wiadomości radiowej. Istniejące profile zachowują transporty i pozostałe ustawienia usług.
- Poradnik opisuje menu, TNC, sesje, potwierdzenia AX.25, MHeard, monitor, MailBox/YAPP i ustawienia. Nie wykonuje połączeń ani transmisji. Można go przerwać w dowolnym kroku.
- Oba narzędzia są dostępne ponownie w **Ustawienia → Aplikacja → Konfiguracja**. Teksty mają wspólne katalogi EN/PL. Układ sesji pozostaje dotychczasową preferencją lokalną przeglądarki.

## Decyzja implementacyjna

Wspólny moduł `web/onboarding.js` używa istniejącego API konfiguracji i kontrolera TNC. `src/onboarding.rs` zapisuje stan przy konfiguracji, jako `<nazwa-pliku>.onboarding`. Nie używa cookies ani localStorage do rozpoznawania pierwszego uruchomienia. Osobne stany konfiguratora i poradnika to `pending`, `completed`, `skipped`, `existing`.

Alternatywa: stan wyłącznie w przeglądarce. Odrzucona, ponieważ Terminal używa zmiennego portu lokalnego, a Station może mieć wiele klientów. Alternatywa: odrębny konfigurator natywny. Odrzucona ze względu na duplikację logiki. Wybrany wariant nie dodaje zależności, procesów ani własnego cyklicznego odpytywania. Szkic i okno istnieją tylko podczas używania funkcji; koszt dla SBC ogranicza się do niewielkiego zasobu WWW i pliku stanu. Pominięcie wyłącza automatyczne uruchamianie, zachowując możliwość ręcznego powrotu.

Przy integracji usunięto wyścig inicjalizacji pól MQTT: pola Station są wypełniane przed zapamiętaniem czystego formularza, a nie późniejszym timerem. Inaczej nietknięty formularz blokował otwieranie konfiguratora jako „niezapisany”.

## Dezinstalacja Windows

Tauri czyści własne katalogi identyfikatora pakietu. Hook dodatkowo usuwa standardowe profile `%APPDATA%\UltimatePR Station` i `%LOCALAPPDATA%\UltimatePR Station`, wyłącznie przy zaznaczonym **Usuń dane aplikacji** i poza trybem aktualizacji. Przy aktualizacji zachowany jest również starszy wpis autostartu. Niepowodzenie czyszczenia zgłasza komunikat i kod błędu.

Po czyszczeniu pozostaje znacznik `station.conf.setup-required`, zapobiegający odtworzeniu starego profilu przez migrację. Nie jest konfiguracją użytkownika. Niestandardowe ścieżki `--config`, zewnętrzne katalogi YAPP i kopie poza katalogami aplikacji nie są usuwane. Dezinstalacja Station na Linux pozostaje zgodna z `packaging/station/README.md`: usuwa usługę i program, zachowuje dane.

## Weryfikacja i ograniczenia

- Testy Rust: stan po pominięciu/zapisie, istniejący profil, odrzucenie nieprawidłowego stanu, konflikt szkiców i zablokowanie odtwarzania starego profilu po usunięciu danych.
- `scripts/test-onboarding.py`: rzeczywisty host obu produktów i Chromium; pierwsze uruchomienie, uwierzytelnienie Station, odmowa dostępu anonimowego, EN/PL, pominięcie bez zapisu, ponowne otwarcie, zapis usług/TNC/wyglądu, ukończenie poradnika, drugi kontekst przeglądarki, małe okno i zerowy licznik TX.
- `scripts/test-tnc.py`: istniejące testy kontrolera TNC z symulacją urządzeń. Bez prób radiowych i sprzętowych BLE/Serial.
- Nie uruchomiono natywnej dezinstalacji na Windows. Jej odbiór wymaga macierzy z `MANUAL-TESTS.md`; test migracji na Linux nie zastępuje tej próby.
- Uszkodzona konfiguracja nadal zatrzymuje start z błędem; nie jest automatycznie nadpisywana pustym profilem. Jej naprawa lub przywrócenie kopii pozostaje świadomą operacją operatora.
