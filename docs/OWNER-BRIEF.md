# Materiał źródłowy SP5ME

Pierwotne założenia, sekcje 3–19. Zachowano brzmienie i numerację. Polecenia dotyczą kontekstu inicjalizacji. Propozycje i tabela funkcji nadal wymagają decyzji. Uzupełnienia i status obowiązujący opisują REQUIREMENTS, AGENTS i REGISTER.

## 3. Wizja projektu

Ultimate Packet Radio jest modułowym, rozwijanym ekosystemem aplikacji, bibliotek, narzędzi oraz urządzeń przeznaczonych do krótkofalarskiej komunikacji packet radio.

Projekt nie jest ograniczony wyłącznie do obecnie planowanych aplikacji.

Architektura powinna umożliwiać rozwijanie kolejnych produktów i komponentów bez konieczności przebudowy podstawowego silnika radiowego.

Rozszerzalność nie może jednak prowadzić do nieuzasadnionego komplikowania architektury ani implementowania funkcjonalności, które nie mają określonego zastosowania.

Należy zachować nazwę Ultimate Packet Radio, skrót UPR, nazwy istniejących produktów oraz dotychczasową tożsamość graficzną projektu.

## 4. Rodzina produktów

### UPR Engine

Wspólny silnik packet radio, wykorzystywany przez aplikacje należące do rodziny UPR.

Jest komponentem technicznym, a niekoniecznie samodzielnym produktem przeznaczonym dla użytkownika końcowego.

Silnik powinien:

- Być napisany w Rust.
- Być niezależny od GUI.
- Zawierać wspólne implementacje protokołów radiowych.
- Zapewniać wspólną obsługę transportów TNC.
- Zarządzać sesjami radiowymi.
- Udostępniać typowane polecenia, zdarzenia i informacje o stanie.
- Umożliwiać wykorzystanie wspólnych modułów przez różne aplikacje.
- Być testowalny bez fizycznego sprzętu radiowego.
- Umożliwiać testowanie z rzeczywistymi urządzeniami.

Nie należy powielać implementacji silnika w poszczególnych produktach.

### UPR Station

Autonomiczna aplikacja serwerowa packet radio.

Założenia:

- Przeznaczona dla systemów Linux.
- Niewymagająca środowiska graficznego.
- Obsługiwana przez przeglądarkę WWW.
- Przeznaczona do pracy całodobowej.
- Możliwość pracy jako usługa systemowa.
- Niezależność pracy radiowej od otwarcia przeglądarki.
- Autoryzacja dostępu operatorskiego.
- Funkcje administracyjne i diagnostyczne.
- Zaawansowana automatyzacja.
- Integracje MQTT i Telegram.
- Rozbudowane statystyki.
- Obsługa wielu interfejsów TNC i sesji AX.25.

UPR Station ma posiadać własną instancję wspólnego silnika radiowego.

### UPR Terminal

Lokalna aplikacja desktopowa packet radio przeznaczona dla operatora.

Platformy docelowe:

- Windows.
- Linux ze środowiskiem graficznym.
- macOS.

Założenia:

- Samodzielna aplikacja desktopowa.
- Własna lokalna instancja wspólnego silnika radiowego.
- Praca wyłącznie na komputerze, na którym została uruchomiona.
- Brak zdalnego interfejsu operatorskiego.
- Brak funkcji klienta zdalnej UPR Station.
- Brak publicznie dostępnego panelu WWW.
- Brak serwerowego systemu użytkowników.
- Brak integracji Telegram i MQTT.
- Brak zaawansowanej automatyzacji serwerowej.
- Brak rozbudowanych długoterminowych statystyk.
- Powiadomienia systemowe i integracja z pulpitem.

Lokalny mechanizm IPC lub lokalne API może zostać wykorzystane wewnętrznie, jeżeli będzie to uzasadnione architekturą i bezpieczeństwem.

Ograniczenia UPR Terminal dotyczą przede wszystkim funkcji serwerowych i administracyjnych, a nie podstawowych możliwości komunikacji radiowej.

### UPR TNC

Przyszły projekt własnego modemu packet radio.

Może obejmować:

- Elektronikę.
- Firmware.
- Przetwarzanie sygnałów cyfrowych.
- Modulację i demodulację.
- Sterowanie PTT.
- Interfejsy komunikacyjne.
- Obsługę KISS.

UPR TNC powinien docelowo współpracować również z aplikacjami innych autorów.

Projekt UPR TNC nie jest przedmiotem bieżącej implementacji.

### Pozostałe produkty UPR

W przyszłości mogą powstawać kolejne aplikacje, biblioteki, narzędzia diagnostyczne, rozwiązania sieciowe, aplikacje mobilne, urządzenia oraz inne komponenty związane z packet radio.

Nie należy obecnie przesądzać ich nazw, architektury ani zakresu funkcjonalności.

## 5. Wstępny podział funkcjonalności

Poniższa tabela stanowi aktualną koncepcję funkcjonalną. Wymaga dalszej analizy, doprecyzowania i zatwierdzenia po zapoznaniu się z dokumentacją protokołów oraz poprzednią generacją UPR.

| Funkcja | Terminal | Station |
|---|---|---|
| AX.25 – połączenia i komunikacja | TAK | TAK |
| KISS TCP | TAK | TAK |
| KISS Serial / USB | TAK | TAK |
| KISS BLE | TAK | TAK |
| Wiele interfejsów TNC | TAK | TAK |
| Wiele sesji AX.25 | TAK | TAK |
| Monitor ramek | TAK | TAK |
| MHeard | TAK | TAK |
| Transfer plików YAPP | TAK | TAK |
| Lokalna skrzynka MailBox | TAK | TAK |
| Digipeater | TAK | TAK |
| Beacon automatyczny | TAK | TAK |
| Komendy radiowe | TAK | TAK |
| Podstawowa automatyka radiowa | TAK | TAK |
| Zaawansowana automatyzacja stacji | NIE | TAK |
| Rozbudowane statystyki | NIE | TAK |
| Historia komunikacji | TAK | TAK |
| Telegram | NIE | TAK |
| MQTT | NIE | TAK |
| Panel WWW | NIE | TAK |
| Autoryzacja użytkowników WWW | NIE | TAK |
| Natywne powiadomienia desktopowe | TAK | NIE |
| Praca jako usługa systemowa | NIE | TAK |

Podstawowa automatyka radiowa obejmuje funkcje związane bezpośrednio z działaniem protokołów, automatycznym beaconem, digipeaterem, MailBox i obsługą połączeń.

Zaawansowana automatyzacja oznacza dodatkowe harmonogramy, reguły, procedury oraz działania wyzwalane zdarzeniami.

Komendy radiowe nie oznaczają dostępu do powłoki systemowej ani możliwości wykonywania dowolnych poleceń na komputerze.

Przeanalizuj również zasadność funkcji występujących w starej generacji, które nie zostały wymienione w tabeli.

Nie usuwaj ani nie dodawaj samodzielnie funkcji bez przedstawienia uzasadnienia właścicielowi projektu.

## 6. Standardy i dokumentacja techniczna

Nadrzędnym wymaganiem jest zgodność implementacji z właściwymi specyfikacjami packet radio, w szczególności dokumentacją TAPR.

Podstawowe materiały referencyjne:

- TAPR: https://tapr.org/
- Archiwum dokumentacji TAPR: https://web.tapr.org/tech_docs/
- AX.25 v2.2: https://files.tapr.org/tech_docs/AX25/AX25.2.2.pdf
- Dokumentacja i poprawione materiały referencyjne AX.25: https://www.ax25.net/
- Specyfikacja KISS TNC autorstwa Mike'a Chepponisa i Phila Karna.

Zweryfikuj aktualność, pochodzenie, status i wersje dokumentacji.

Ustal właściwe dokumenty normatywne oraz opisz ewentualne różnice pomiędzy rewizjami.

Nie traktuj nieoficjalnych rozszerzeń, implementacji innych aplikacji ani poradników internetowych jako automatycznego zastępstwa specyfikacji protokołu.

W przypadku różnic pomiędzy dokumentacją a praktyką istniejących urządzeń należy udokumentować problem oraz zaproponować rozwiązanie zapewniające interoperacyjność.

Przeanalizuj między innymi:

- AX.25 v2.0.
- AX.25 v2.2.
- Modulo 8.
- Modulo 128.
- Tryb połączeniowy.
- Tryb bezpołączeniowy.
- Ramki I, S i U.
- Adresowanie.
- Znaki i SSID.
- Ścieżki digipeaterów.
- Bity C/R, P/F i H.
- RR, RNR, REJ i SREJ.
- SABM, SABME, UA, DM i DISC.
- UI, TEST, FRMR i XID.
- Negocjowanie parametrów połączenia.
- Timery protokołu.
- Retransmisje.
- Kontrolę przepływu.
- Numerację ramek.
- Segmentację danych.
- Maszyny stanów SDL.
- Zarządzanie wieloma połączeniami.
- Zachowanie w sytuacjach błędów protokołu.

Rozróżnij wymagania obowiązkowe, opcjonalne, rozszerzenia i elementy wymagające dalszej decyzji.

Nie zakładaj, że wszystkie wymienione funkcje muszą zostać zaimplementowane w pierwszej wersji.

Nie deklaruj pełnej zgodności z AX.25 bez odpowiedniego audytu i testów.

## 7. Transporty i komunikacja z TNC

Wspólny silnik musi docelowo obsługiwać następujące transporty:

- KISS TCP.
- KISS Serial / USB.
- KISS Bluetooth Low Energy.

Transporty powinny być równorzędnymi komponentami architektury.

Warstwa AX.25 nie powinna zależeć od konkretnego sposobu komunikacji z TNC.

Należy oddzielić:

- Kodowanie i dekodowanie KISS.
- Zarządzanie transportem.
- Logikę protokołu AX.25.
- Zarządzanie połączeniami radiowymi.
- Usługi aplikacyjne.
- Interfejs użytkownika.

Należy uwzględnić:

- Obsługę wielu jednoczesnych interfejsów TNC.
- Indywidualną konfigurację interfejsów.
- Identyfikację interfejsów i portów.
- Parametry KISS.
- Kolejki nadawcze.
- Ograniczenia wielkości buforów.
- Kontrolę przepływu danych.
- Fragmentację strumienia.
- Obsługę niekompletnych i uszkodzonych danych.
- Automatyczne ponowne połączenie.
- Poprawną obsługę utraty transportu.
- Diagnostykę połączeń.
- Izolowanie błędów poszczególnych interfejsów.

Rozważ transport wirtualny do testowania połączeń AX.25 bez fizycznego TNC.

## 8. Bluetooth Low Energy

Obsługa BLE jest jednym z istotnych wymagań nowej generacji UPR.

W szczególności należy uwzględnić:

- Radtel RT-950 Pro.
- Firmware Ferrite.
- Inne urządzenia udostępniające KISS przez BLE.

Repozytorium referencyjne Ferrite:

https://github.com/FerriteFW/ferrite

Dodatkowym materiałem do analizy jest aplikacja APRSBox Lite autorstwa SQ9MDD, o ile dostępna jest publiczna dokumentacja lub kod źródłowy.

Nie pozyskuj prywatnego kodu ani nie zakładaj dostępności źródeł.

Należy przeanalizować:

- Wykrywanie urządzeń BLE.
- Identyfikację usług i charakterystyk GATT.
- UUID usług.
- UUID charakterystyk nadawczych i odbiorczych.
- Powiadomienia i wskazania GATT.
- Metody zapisu danych.
- Negocjowanie lub ustalanie MTU.
- Fragmentację danych KISS.
- Składanie strumienia danych z wielu powiadomień.
- Kolejkowanie nadawania.
- Rozłączanie i ponowne łączenie.
- Parowanie, jeżeli jest wymagane.
- Różnice pomiędzy Windows, Linux i macOS.
- Możliwość definiowania profili różnych TNC BLE.

Nie należy zakładać, że wszystkie urządzenia BLE wykorzystują identyczne usługi, UUID lub sposób komunikacji.

Nie należy również zakładać, że działająca komunikacja APRS potwierdza pełną obsługę połączeniowego AX.25.

Wymagana będzie osobna weryfikacja rzeczywistych ramek AX.25 oraz sesji połączeniowych z wykorzystaniem Ferrite.

Wybór bibliotek BLE powinien wynikać z analizy kompatybilności, stabilności, licencji i obsługiwanych systemów.

Biblioteka btleplug może zostać przeanalizowana jako jeden z kandydatów, ale nie jest jeszcze obowiązkową zależnością.

## 9. Platformy docelowe

### UPR Station

Szeroka obsługa systemów Linux, niezależnie od obecności środowiska graficznego.

Należy przeanalizować między innymi:

- Debian.
- Ubuntu.
- Linux Mint.
- Raspberry Pi OS.
- Fedora.
- Arch Linux.
- openSUSE.
- Alpine Linux.
- Inne dystrybucje Linux.

Architektury do analizy:

- x86-64.
- ARM64.
- ARM32.
- Inne architektury, jeżeli istnieje uzasadniona potrzeba i dostępny toolchain.

Należy uwzględnić:

- glibc.
- musl.
- systemd.
- OpenRC.
- Możliwość ręcznego uruchomienia.
- Kontenery Docker lub zgodne rozwiązania.
- Systemowe uprawnienia do portów szeregowych.
- Dostęp do Bluetooth i BlueZ.
- Pracę bez GUI.

Celem jest możliwie szeroka kompatybilność z Linuksem.

Nie deklaruj obsługi wszystkich dystrybucji i architektur bez faktycznej weryfikacji.

### UPR Terminal

Docelowe platformy desktopowe:

- Windows.
- Linux ze środowiskiem graficznym.
- macOS.

Należy przeanalizować dostępność i ograniczenia:

- Windows x64, x86 i ARM64.
- Linux x64 i ARM64.
- macOS Intel i Apple Silicon.

Minimalne wersje systemów operacyjnych oraz faktycznie obsługiwane architektury wymagają ustalenia.

Wybór technologii GUI musi uwzględniać:

- Wieloplatformowość.
- Niezawodność.
- Wydajność.
- Zużycie zasobów.
- Obsługę natywnych powiadomień.
- Integrację z systemem.
- Dostępność.
- Lokalizację językową.
- Możliwości pakowania aplikacji.
- Łatwość utrzymania projektu.

Przeanalizuj dotychczasowe wykorzystanie Tauri. Nie zmieniaj technologii GUI bez przedstawienia uzasadnienia.

## 10. Architektura repozytorium

Preferowany model organizacji to monorepo w głównym repozytorium Ultimate-Packet-Radio.

Wspólne biblioteki Rust i niezależne aplikacje powinny korzystać z Cargo Workspace, jeżeli analiza nie wykaże istotnych przeciwwskazań.

Proponowana struktura:

```text
Ultimate-Packet-Radio/
├── AGENTS.md
├── README.md
├── LICENSE
├── Cargo.toml
├── Cargo.lock
├── crates/
│   ├── upr-engine/
│   ├── upr-ax25/
│   ├── upr-kiss/
│   ├── upr-transport/
│   └── pozostałe-komponenty/
├── apps/
│   ├── upr-station/
│   └── upr-terminal/
├── ui/
│   ├── shared/
│   ├── station/
│   └── terminal/
├── docs/
├── tests/
├── assets/
├── deploy/
├── scripts/
└── .github/
    └── workflows/
```

Jest to struktura koncepcyjna, a nie ostateczny obowiązkowy podział katalogów i bibliotek.

Nie twórz zbędnych bibliotek tylko po to, aby odtworzyć proponowane drzewo katalogów.

Podział powinien wynikać z odpowiedzialności modułów i rzeczywistych zależności.

Niezależne aplikacje muszą mieć możliwość oddzielnego budowania, testowania, wersjonowania, instalowania i wydawania.

Nie należy tworzyć dwóch kopii wspólnego silnika.

Nie należy umieszczać w Terminalu funkcji serwerowych jedynie po to, żeby ukryć je w GUI.

Rozważ wykorzystanie odpowiednio wydzielonych bibliotek oraz Cargo Features tam, gdzie jest to uzasadnione.

## 11. Audyt poprzedniej generacji

Przed przeniesieniem kodu przeprowadź analizę repozytoriów UPR Station i UPR Terminal.

Uwzględnij:

- Strukturę katalogów.
- Architekturę.
- Historię rozwoju.
- Powielony kod.
- Różnice pomiędzy aplikacjami.
- Implementacje protokołów.
- Zarządzanie sesjami.
- Transporty TCP i Serial.
- Mechanizmy konfiguracji.
- Przechowywanie danych.
- API.
- Bezpieczeństwo.
- Zależności.
- Licencje.
- Zasoby graficzne.
- Tłumaczenia.
- Instalatory.
- Mechanizmy aktualizacji.
- GitHub Actions.
- Istniejące testy.
- Znane błędy.
- Potencjalny dług techniczny.

Każdy istotny komponent sklasyfikuj jako:

- Zachować.
- Zachować po audycie.
- Refaktoryzować.
- Przeprojektować.
- Zastąpić.
- Pozostawić poza zakresem.
- Wymaga dalszej decyzji.

W szczególności przeprowadź analizę zgodności istniejącej implementacji AX.25 z dokumentacją referencyjną.

Nie uznawaj istniejących testów za wystarczający dowód pełnej zgodności.

Wyniki audytu muszą wskazywać konkretne pliki, moduły i fragmenty kodu.

## 12. Kompilowanie i GitHub Actions

Oficjalne kompilacje aplikacji, testy CI, pakowanie i przygotowywanie wydań mają odbywać się za pomocą GitHub Actions.

Nie uzależniaj procesu wydawniczego od komputera właściciela projektu.

Należy zapewnić docelowo:

- Automatyczne testy przy Pull Requestach.
- Kontrolę formatowania Rust.
- Analizę statyczną.
- Testy jednostkowe.
- Testy integracyjne.
- Testy protokołów.
- Testy interoperacyjności.
- Testy regresji.
- Kontrolę zależności.
- Kontrolę bezpieczeństwa.
- Niezależne kompilacje Station i Terminal.
- Macierze systemów i architektur.
- Powtarzalne procesy budowania.
- Weryfikację kompletności pakietów.
- Sumy kontrolne artefaktów.
- Przygotowywanie instalatorów.
- Oddzielne wydania poszczególnych produktów.

Przeanalizuj istniejące workflow poprzedniej generacji.

Nie przenoś ich automatycznie bez weryfikacji.

Stosuj minimalne wymagane uprawnienia GitHub Actions.

Nie zapisuj sekretów, tokenów ani danych prywatnych w repozytorium.

Nie publikuj oficjalnych wydań bez wyraźnej zgody właściciela projektu.

Kompilacje i testy wykonywane przez Codexa w środowisku roboczym mogą uzupełniać GitHub Actions, ale nie zastępują oficjalnego procesu CI/CD.

## 13. Testowanie i interoperacyjność

Testowanie powinno stanowić integralną część projektu.

Należy zaplanować:

- Testy kodowania i dekodowania ramek.
- Testy maszyn stanów AX.25.
- Testy negocjacji parametrów.
- Testy retransmisji.
- Testy błędnych i niekompletnych ramek.
- Testy utraty danych.
- Testy utraty połączenia z TNC.
- Testy przeciążenia kolejek.
- Testy wielu sesji.
- Testy wielu interfejsów.
- Testy fragmentacji BLE.
- Testy ponownego łączenia.
- Testy konfiguracji.
- Testy migracji danych.
- Testy bezpieczeństwa.
- Testy długotrwałej pracy.

Potencjalne rozwiązania referencyjne do testowania interoperacyjności:

- Dire Wolf.
- LinBPQ / BPQ32.
- QtTermTCP.
- UZ7HO SoundModem.
- Linux AX.25.
- Sprzętowe TNC KISS.
- Radtel RT-950 Pro z Ferrite.
- Przyszłe urządzenia UPR.

Zgodność z innymi aplikacjami musi zostać potwierdzona testami.

Wyraźnie rozróżniaj testy wykonane automatycznie, testy symulowane, testy programowe i testy na rzeczywistym sprzęcie.

Codex nie może deklarować wykonania testów sprzętowych, których faktycznie nie przeprowadzono.

## 14. Bezpieczeństwo i niezawodność

Należy uwzględnić bezpieczeństwo danych pochodzących z radia, TNC, sieci i interfejsów użytkownika.

W szczególności:

- Walidację danych wejściowych.
- Ograniczenia rozmiaru ramek i buforów.
- Odporność na nieprawidłowe dane.
- Bezpieczne przechowywanie konfiguracji.
- Ochronę tokenów i haseł.
- Bezpieczeństwo panelu WWW.
- Autoryzację operacji operatorskich.
- Ograniczenie lokalnych interfejsów Terminala do właściwego zakresu dostępu.
- Bezpieczeństwo odbieranych plików.
- Zapobieganie zapisywaniu plików poza przeznaczonym katalogiem.
- Ograniczenia dostępu do systemu operacyjnego.
- Bezpieczne aktualizacje.
- Kontrolę zużycia zasobów.
- Poprawne kończenie pracy.
- Odporność na awarie transportu.

Komendy odbierane drogą radiową nie mogą prowadzić do wykonywania dowolnych poleceń systemowych.

Nie należy automatycznie rozpoczynać nadawania przed prawidłowym skonfigurowaniem znaku stacji i interfejsu radiowego.

## 15. Interfejs użytkownika i branding

Zachowaj dotychczasową tożsamość projektu Ultimate Packet Radio.

Przeanalizuj istniejące:

- Logotypy.
- Ikony.
- Kolorystykę.
- Nazewnictwo.
- Zasoby graficzne.
- Tłumaczenia.
- Rozwiązania interfejsu użytkownika.

UPR Station i UPR Terminal powinny zachowywać spójność wizualną, ale być dostosowane do swojego przeznaczenia.

Nie należy automatycznie kopiować całego starego GUI.

Interfejs powinien być projektowany niezależnie od implementacji protokołów radiowych.

Należy przewidzieć co najmniej język polski i angielski oraz możliwość dodawania kolejnych tłumaczeń bez przebudowy kodu.

## 16. Dokumentacja projektu

Dokumentacja ma stanowić podstawę implementacji i być utrzymywana razem z kodem.

Zaproponuj strukturę obejmującą następujące obszary:

- VISION.md – wizja projektu.
- PRODUCTS.md – rodzina produktów i ich przeznaczenie.
- REQUIREMENTS.md – wymagania funkcjonalne i techniczne.
- ARCHITECTURE.md – architektura systemu.
- STANDARDS.md – dokumenty normatywne i referencyjne.
- PROTOCOL-COMPLIANCE.md – macierz zgodności protokołów.
- LEGACY-AUDIT.md – analiza poprzedniej generacji.
- TRANSPORTS.md – transporty TNC.
- BLE.md – wymagania i profile Bluetooth LE.
- PLATFORMS.md – platformy docelowe.
- API.md – kontrakty komunikacyjne i IPC.
- CONFIGURATION.md – konfiguracja.
- STORAGE.md – przechowywanie danych.
- SECURITY.md – bezpieczeństwo.
- TESTING.md – strategia testowania.
- BUILD-RELEASE.md – kompilowanie i wydawanie.
- ROADMAP.md – kolejność rozwoju.
- CHANGELOG.md – historia zmian.
- DECISIONS – rejestr decyzji architektonicznych ADR.

Nie twórz sztucznie pustych dokumentów ani dokumentacji zawierającej niezweryfikowane informacje.

Każde wymaganie powinno mieć możliwość powiązania z implementacją i odpowiednim testem.

Dokumentacja powinna odróżniać:

- Ustalenia zatwierdzone.
- Wymagania obowiązkowe.
- Propozycje.
- Otwarte decyzje.
- Ograniczenia.
- Wyniki rzeczywistej weryfikacji.

## 17. Zasady pracy Codexa

Przygotuj nadrzędny plik AGENTS.md określający zasady pracy wszystkich agentów programistycznych.

Powinien uwzględniać co najmniej następujące reguły:

1. Przed rozpoczęciem zadania zapoznaj się z właściwą dokumentacją projektu.
2. Przestrzegaj zatwierdzonej architektury.
3. Nie zmieniaj samodzielnie fundamentalnych założeń projektu.
4. Nie dodawaj niezamówionych funkcji.
5. Nie duplikuj wspólnego kodu.
6. Nie stosuj obejść maskujących błędy.
7. Nie usuwaj testów w celu uzyskania poprawnej kompilacji.
8. Nie pozostawiaj atrap funkcjonalności w kodzie produkcyjnym.
9. Nie deklaruj ukończenia niezaimplementowanych funkcji.
10. Nie deklaruj wykonania testów, których nie przeprowadzono.
11. Aktualizuj dokumentację wraz ze zmianami kodu.
12. Uwzględniaj kompatybilność platformową.
13. Przestrzegaj właściwych specyfikacji protokołów.
14. Dokumentuj odstępstwa i ograniczenia.
15. Nie publikuj wydań bez zgody właściciela.
16. Nie modyfikuj starych repozytoriów.
17. Nie zapisuj sekretów w Git.
18. Wykonuj możliwie małe i logiczne zmiany.
19. Każda istotna zmiana musi mieć uzasadnienie.
20. Przedstawiaj wyniki, ograniczenia i nierozwiązane problemy.
21. Nie wprowadzaj nowych zależności bez analizy ich przydatności, utrzymania, bezpieczeństwa i licencji.
22. Nie traktuj poprawnej kompilacji jako dowodu poprawnego działania.
23. Nie traktuj działania na jednym systemie jako dowodu wieloplatformowości.
24. W przypadku niejednoznacznych wymagań przedstaw możliwe rozwiązania zamiast samodzielnie przyjmować nieodwracalne decyzje.

Dokumentacja i zatwierdzone decyzje właściciela projektu mają pierwszeństwo przed wcześniejszymi założeniami agentów.

## 18. Licencje i pochodzenie kodu

Przeanalizuj licencję dotychczasowego kodu oraz zależności.

Zachowaj wymagane informacje o autorstwie i licencjach.

Nie kopiuj kodu z innych projektów bez sprawdzenia warunków licencyjnych.

Publiczna dostępność kodu źródłowego nie oznacza automatycznie zgody na jego dowolne wykorzystanie.

W przypadku korzystania z dokumentacji i kodu referencyjnego rejestruj źródła.

Nie zmieniaj samodzielnie licencji głównego projektu.

## 19. Preferowana kolejność rozwoju

Proponowana kolejność prac:

1. Inwentaryzacja repozytoriów poprzedniej generacji.
2. Analiza dokumentacji normatywnej.
3. Audyt istniejącej implementacji.
4. Doprecyzowanie wymagań funkcjonalnych.
5. Opracowanie architektury.
6. Zatwierdzenie decyzji technicznych.
7. Przygotowanie struktury projektu.
8. Przygotowanie środowiska CI.
9. Implementacja lub kontrolowana migracja wspólnych protokołów.
10. Implementacja warstwy transportowej.
11. Testy TCP i Serial.
12. Implementacja oraz testy BLE.
13. Weryfikacja z Ferrite.
14. Rozwój wspólnego silnika.
15. Implementacja usług packet radio.
16. Implementacja UPR Station.
17. Implementacja UPR Terminal.
18. Testy wieloplatformowe.
19. Testy interoperacyjności.
20. Przygotowanie instalatorów i wydań.

Kolejność może zostać zmieniona po analizie zależności technicznych i zatwierdzeniu przez właściciela.
