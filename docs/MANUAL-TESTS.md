# Testy użytkowe Station i Terminala

Użyj kopii całego profilu, w tym konfiguracji WWW, sekretów, wiadomości i plików. Zatrzymaj poprzednią aplikację. Nie współdziel działającego profilu. Zacznij bez nadajnika. Sprawdź znak, porty, zgody na połączenia, automatyczne odpowiedzi i beacony przed podłączeniem radia.

## Najważniejsze próby właściciela

### Konfigurator i dezinstalacja — do odbioru na Windows

Na kopii profilu, bez podłączonego nadajnika:

1. Nowy profil: przejdź konfigurator i poradnik, sprawdź EN/PL oraz powrót Wstecz. TNC pozostaje wyłączony po zapisie. Włącz go osobno po sprawdzeniu parametrów.
2. Pomiń każdy etap i uruchom aplikację ponownie. Nie powinien sam wracać; szkic nie może zmieniać konfiguracji. Otwórz ponownie w Aplikacja → Konfiguracja.
3. Aktualizacja istniejącej instalacji: zachowane konfiguracja, wiadomości, pliki, autostart i stan poradnika; brak narzuconego konfiguratora.
4. Dezinstalacja bez zaznaczenia usuwania danych: po ponownej instalacji ustawienia i dane pozostają.
5. Dezinstalacja z zaznaczeniem: znika profil bieżący, starszy profil i preferencje WebView. Po instalacji pojawia się pusty konfigurator. Pozostały plik `station.conf.setup-required` jest celową blokadą migracji, nie starą konfiguracją.
6. Powtórz z kopią starego profilu w LocalAppData, z autostartem i z zewnętrznym katalogiem YAPP. Kopie i pliki poza katalogami aplikacji mają pozostać. Zablokowany plik podczas czyszczenia ma wywołać komunikat błędu.

- [ ] **Station** — uruchom usługę bez GUI. Sprawdź odmowę dostępu bez logowania, zmianę hasła, dostęp przez tunel SSH i wylogowanie.
- [ ] **Terminal** — uruchom bez Station. Sprawdź autostart, zasobnik, dźwięk, powiadomienie i pełne zakończenie procesu.
- [ ] **Oba produkty** — przełącz EN/PL, zmień ustawienie i uruchom ponownie. Sprawdź zachowanie profilu, danych i czytelność interfejsu.
- [ ] **Wybór TNC** — w ustawieniach dodaj interfejs. Dla Serial odśwież listę po podłączeniu USB i wybierz port. Dla BLE włącz skanowanie, po 10 s włącz radio i sprawdź licznik oraz listę. Wyłącz i włącz skanowanie, wybierz urządzenie i sprawdź zatrzymanie skanu oraz automatyczny profil Ferrite lub Nordic UART i tryb KISS urządzenia. Dla innego GATT wybierz parę RX/TX. Dla TCP sprawdź adres i port. Przed zapisem potwierdź brak nadawania, po restarcie sprawdź wybór. Station wykrywa urządzenia serwera.
- [ ] **Łączność** — na dostępnych TNC sprawdź TCP, Serial/USB i BLE. Wymień tekst w obie strony. Odłącz jeden z dwóch TNC. Druga sesja ma działać, a stara nie może wrócić po ponownym podłączeniu.
- [ ] **Usługi radiowe** — sprawdź monitor i MHeard, odczytaj wiadomość MailBox, porównaj sumy pliku YAPP i sprawdź trasę oraz beacon w kontrolowanych warunkach.
- [ ] **Integracje Station** — sprawdź status MQTT i powiadomienie Telegram. Po utracie dostępu do brokera radio powinno nadal działać.

W zgłoszeniu podaj produkt, commit lub nazwę pakietu, system, TNC i firmware, kroki, wynik oczekiwany i rzeczywisty. Dołącz tylko istotny fragment logu bez sekretów. Próby bez dostępnego sprzętu oznacz jako niewykonane.

## Station

[Pakiety Linux i usługa](../packaging/station/README.md) obejmują x86_64, ARM64 i ARMv7 hard-float. Z katalogu projektu można też uruchomić `cargo run --locked -p upr-station`. Domyślny adres to http://127.0.0.1:8080. Przy świeżej instalacji zaloguj się jako `admin` z hasłem `packet`. Aktualizacja zachowuje dotychczasowe konto i hasło. Możesz zmienić hasło na własne (12–1024 bajtów). Inne stare skróty migrują do Argon2id przy poprawnym logowaniu. Zachowaj kopię sprzed migracji.

Do pracy zdalnej użyj tunelu SSH opisanego w instrukcji pakietu. Wbudowany HTTP nie szyfruje danych. Przy nasłuchu poza loopback logowanie jest obowiązkowe, token API musi mieć przynajmniej 32 znaki. Nie udostępniaj portu w Internecie. Sprawdź odmowę dostępu do /api/state bez logowania, zmianę hasła, wylogowanie i zachowanie ustawień po restarcie. MQTT i Telegram testuj tylko z własnym brokerem i botem, po świadomym włączeniu.

## Terminal

Wybierz [instalator desktopowy](../apps/desktop/README.md) oraz terminal-source z tego samego przebiegu Actions. Wersje testowe są niepodpisane. Terminal uruchamia własny silnik. Sprawdź konfigurację na osobnym profilu, autostart, powiadomienia i dźwięk. Zamknięcie okna może pozostawić proces w zasobniku. Zakończ go z menu aplikacji.

Na Windows uruchom instalator 0.1.9 przy zainstalowanej wersji 0.1.5 lub 0.1.7. Sprawdź, czy domyślnie zaznaczono „Nie odinstalowuj”, a po aktualizacji program uruchamia się z dotychczasowym profilem i ustawieniami. Osobno sprawdź ponowne uruchomienie instalatora tej samej wersji oraz odmowę instalacji starszej wersji.

## Radio

1. Zweryfikuj EN i PL, dwa TNC o różnych nazwach i sesje do tego samego znaku na obu trasach. Wyłącz jeden TNC. Drugi ma działać dalej. Powrót pierwszego nie może odtwarzać poprzedniej sesji.
2. Rozróżnij bajty oczekujące na ACK, ramki KISS w kolejce i zapisane do strumienia oraz potwierdzone ramki I. Zapis do strumienia lub mostu BLE nie potwierdza emisji RF.
3. Sprawdź monitor, MHeard, UI przez digipeater, MailBox, transfer YAPP z porównaniem sum, statystyki, komendy i beacon. [Profile i rozpoznawanie BLE](../scripts/ble/README.md) wymagają osobnej weryfikacji dla każdego firmware. Starsze profile T1 powyżej 65535 ms wymagają korekty w kopii przed startem.
4. Test bez RF uruchamiają kolejno `cargo build --locked -p upr-station`, `cargo build --locked -p upr-runtime --no-default-features --example radio_host` oraz `python3 scripts/smoke.py target/debug`. Drugi proces używa runtime Terminala bez WebView. Test nie obejmuje instalacji ani transmisji radiowej.

### TNC Proxy

1. W Ustawieniach → Interfejsy TNC rozwiń właściwy interfejs. Zaznacz **TNC Proxy · KISS TCP**, podaj osobny port TCP (np. 8100) i zapisz. Nasłuch działa tylko przy połączonym TNC. Sprawdź liczbę klientów i ewentualny błąd zajętego portu w Interfejsach TNC.
2. Podłącz dwa programy do 127.0.0.1:8100, KISS port 0. Wyłącz automatyczne nadawanie i używaj różnych SSID. Oba programy powinny widzieć odbiór oraz ramki zakolejkowane przez UPR. Na testowym TNC sprawdź przekazanie ramki klienta do wybranego radia i pozostałych klientów, bez echa do nadawcy i bez ruchu na innym interfejsie.
3. Dla zaufanej sieci włącz dodatkowo LAN i wskaż prywatny IPv4 komputera z UPR (np. 192.168.1.42). Ogranicz zaporą dostęp do zaufanych klientów. KISS nie zapewnia logowania ani szyfrowania. Każdy dopuszczony klient może nadawać. Nie przekierowuj portu z internetu. Sprawdź połączenie z drugiego komputera i odcięcie po wyłączeniu LAN.
4. Odłącz TNC. Klienci powinni zostać rozłączeni. Po powrocie TNC połącz ich ponownie. Sprawdź trwałość ustawień po restarcie.

Maksymalnie 8 klientów na interfejs. Wirtualny port 0 odpowiada skonfigurowanemu portowi KISS TNC. Proxy przyjmuje wyłącznie dane o długości 15–4096 bajtów. Komendy zmiany parametrów są ignorowane. Przeciążony klient może zostać rozłączony. Kopia ramki TX nie potwierdza nadania ani ACK.

### AX.25 i KISS — SR5DDD / Ferrite

Po bezczynności sprawdź komunikaty rozłączenia w rozmowie. W Diagnostyce kliknij Odśwież i rozwiń wpis AX.25. Zachowywanych jest do 100 ostatnich zdarzeń w pamięci. KISS RX +N oznacza liczbę błędów dekodera KISS w danym odczycie. RX AX.25 HEX przedstawia bajty po usunięciu opakowania KISS, do pierwszego oktetu sterującego włącznie.

Zanotuj wersję Ferrite i czas UTC. Porównaj tę samą ramkę z niezależnym odbiorem radiowym, zwłaszcza bity C/R i DM (0F). Przy różnicy sprawdź również surowy strumień KISS przed dekodowaniem. Powtórz próbę z innym TNC. Bez porównania nie można wskazać źródła rozbieżności. Rozłączenie BBS po bezczynności nie przesądza o przyczynie resetu.

### Mail Beacon

- Na odbiorcy ustaw własny znak i kanały powiadomień w kategorii MailBox. Odbiór działa przy wyłączonej lokalnej skrzynce. Ramka UI z PID F0 do `MAIL` z własnym znakiem na liście pokazuje nadawcę BBS w Terminalu. Powtórzenie z tego BBS, również na innym interfejsie, odświeża wpis. Wpis znika po 30 minutach ciszy. Powiadomienie dla danego BBS pojawia się raz na uruchomienie UPR i znak operatora. Sprawdź ponowny beacon po 45 minutach. Wpis wraca bez kolejnego dźwięku. Po osiągnięciu limitu 256 nadawców UPR pokazuje kolejne wpisy bez powiadomień. Znak bez SSID pasuje do własnego znaku bazowego. Jawny SSID musi się zgadzać.
- Przycisk **Połącz z BBS** otwiera okno połączenia. Jeśli interfejs odbiorczy jest dostępny, okno uzupełnia także powrotną trasę przez przekaźniki. Operator zatwierdza nadanie.
- Na nadawcy włącz MailBox oraz rozgłaszanie MAIL. Wybierz interfejsy i trasę w ustawieniach beaconu. Domyślne `Mail For:` możesz zmienić. Nagłówek przy odbiorze może kończyć się dwukropkiem lub końcem wiersza. Ramki przenoszą znaki odbiorców nieprzeczytanych wiadomości osobistych i ruchu. Każda część listy ma osobny nagłówek, bez tematu i treści wiadomości. Znaki odbiorców będą widoczne na kanale radiowym.
- Okres pochodzi z ustawień beaconu. Pierwsze ogłoszenie i ponowne odliczanie po ręcznym beaconie stacji zaczynają się po połowie okresu. Opcja ogłaszania nowej poczty uruchamia wcześniejszą próbę z opóźnieniem i odstępem co najmniej minuty po poprzedniej liście. Nadawanie jest domyślnie wyłączone.

Format `MAIL` i `Mail For:` porównano z procedurą SendMailFor w [LinBPQ](https://github.com/g8bpq/linbpq/blob/master/UIRoutines.c).
