# Zadanie 1 — działający tor AX.25 przez KISS w pamięci

**Wykonano w PR #2.** [Wyniki](TESTING.md), [pomiary](RESOURCE-REQUIREMENTS.md), [zakres licencji](LICENSING.md).

## Pierwotne kryteria odbioru
 Wynikiem ma być biblioteka Rust oraz uruchamialny przykład przesyłający ramkę UI między dwoma wirtualnymi końcami. Przykład ma sprawdzić wynik i zwrócić błąd przy rozbieżności. Nie wymaga sieci, radia, kont, GUI ani konfiguracji operatora. Poniższe szczegóły są proponowanym zakresem pierwszego PR z kodem.

## 1. Baza i granice zmian

- Sprawdzić stan PR #1. Na osobnej gałęzi programistycznej korzystać z wersji zawierającej zatwierdzoną dokumentację. Jeśli PR #1 nadal otwarty, utworzyć gałąź od jego aktualnego HEAD i kierować różnicę do gałęzi dokumentacji. Po scaleniu przez właściciela użyć aktualnego main. Nie scalać ani nie zmieniać historii PR #1.
- Przeczytać [decyzje](REGISTER.md), [profil](AX25-PROFILE.md), [źródła](STANDARDS.md), [macierz](PROTOCOL-COMPLIANCE.md) i [ograniczenia prawne](LICENSING.md). DEC-003 B dotyczy przeprojektowania maszyny stanów i selektywnego zachowania zweryfikowanych części. Nie importować link.rs ani innych plików hurtowo.
- Dla każdego fragmentu i testu z poprzedników zamknąć kontrolę pochodzenia przed użyciem. Przy braku potwierdzenia opracować kod i oczekiwania od podstaw z dokumentów normatywnych. Nie przenosić zapożyczeń przez transliterację. Nie ustanawiać licencji G bez oddzielnej zgody.
- Poza zadaniem pozostają sesje C4/C5/C6, negocjowanie XID, timery, składanie segmentów, fizyczne TCP, Serial/USB i BLE, aplikacje, trwałość danych, wybór GUI, wydania i instalatory. Nie tworzyć atrap tych elementów. Zachować pełny [zakres docelowy](REQUIREMENTS.md).

## 2. Kolejność i kontrakty

1. **Workspace.** Wirtualny manifest główny z resolverem 3, wydanie języka Rust 2024, jeden pakiet biblioteczny crates/upr-engine, publish wyłączone. Zapisać Cargo.lock i przypiąć konkretny wspierany stabilny toolchain z rustfmt i Clippy po sprawdzeniu dostępności na trzech runnerach. Zacząć od biblioteki standardowej bez dodatkowych zależności. Moduły ax25, kiss i transport mają oddzielne testy. Tylko przykład i test integracyjny łączą wszystkie trzy. Brak cykli, pustych pakietów produktów i zależności od UI.
2. **Najpierw dane odniesienia.** W testach integracyjnych umieścić ręcznie wyprowadzone oktety z opisem pól, rewizji, punktu źródła i oczekiwanego błędu. Oddzielić przypadki poprawne od odrzuconych. Sprawdzić dekoder na stałych wejściach i koder względem stałego wyjścia. Round-trip stanowi uzupełnienie. Nie generować oczekiwań za pomocą tych samych kodeków, S/T ani śladów historycznych błędów.
3. **AX.25.** Kodować i dekodować bajty między polem adresowym i końcem informacji, bez flag HDLC, bit stuffing i FCS. Zwracać typowane wyniki i błędy. Jawnie przekazywać profil V/J/R oraz tryb dla I/S. Nie zgadywać modulo z długości. Model obejmuje adresy, SSID, EA, C/R, H, trasę, typ ramki, P/F, N(S), N(R), PID i binarne info. Walidować znaki, dopełnienie, zakończenie listy, limity trasy, zakresy numeracji, długości pól i limit informacji przed alokacją. U obsłużyć z jednym oktetem sterowania także w trybie rozszerzonym. Zakres kodera obejmuje UI, SABM, SABME, UA, DM, DISC, TEST, I, RR, RNR, REJ i pojedynczy SREJ dla właściwego profilu. Dla XID i FRMR rozpoznawać typ i zachować surową treść diagnostyczną bez negocjacji ani automatycznej odpowiedzi. Odróżnić nieobsługiwane warianty od wadliwej ramki.
4. **KISS.** Dekoder strumieniowy na interfejs zachowuje stan między odczytami, przyjmuje dowolne porcje i zwraca zero lub wiele wyników w kolejności. Kodować cały bajt typu z portem 0–15, także gdy wymaga escape. Obsłużyć dane oraz parametry 1, 2, 3 i 5 według K §4 z kontrolą długości i kierunku. Nieznane typy pomijać bez wykonywania poleceń, opcjonalne 4/6/FF pozostawić poza nadawaniem. Oddzielić format KISS od interpretacji danych AX.25. Przyjąć konfigurowalny limit zdekodowanych bajtów łącznie z typem, domyślnie 4096 w tej próbie. Po przepełnieniu zgłosić pojedynczy błąd i odzyskać synchronizację na FEND. Uszkodzone escape sprawdzić według K §3. Brak nieograniczonego buforowania.
5. **Transport wirtualny.** Para połączonych końców, po jednej ograniczonej kolejce FIFO bajtów na kierunek. Jawna pojemność i maksymalny rozmiar odczytu. Zapis całości albo sygnał braku miejsca bez zmiany kolejki. Rozróżniać brak danych, przepełnienie i rozłączenie. Zerwanie usuwa niepełne dane tej pary, unieważnia stary dekoder i uniemożliwia powtórny TX po odtworzeniu pary. Dwie pary działają niezależnie. Bez wątków, zegara ściennego, losowych portów i uśpień. Transport nie interpretuje AX.25 ani KISS.
6. **Przykład virtual_link.** Zbudować UI, opakować KISS, przesłać w porcjach po jednym bajcie, zdekodować i porównać adresy, port, PID oraz treść z oczekiwaniami. Powtórzyć w drugą stronę po odwróceniu adresów. Wynik techniczny podawać jako pola, bez lokalizowanych tekstów w logice silnika. Bajty radiowe nie zależą od ustawień języka.

## 3. Niezależne przypadki odbioru

Wartości w hex. Dane wzorcowe pochodzą z zasad adresowania i sterowania J/R §§3.12 i 4.3 oraz K §§2–4. Przed kodowaniem drugi raz rozłożyć oktety na pola i zapisać tę kontrolę w teście. LOCAL i REMOTE mają SSID 0. Znak przesunięty o jeden bit, dopełnienie spacją, bit C celu ustawiony, EA źródła ustawiony.

- AX-01. UI jako komenda REMOTE → LOCAL, bez trasy. Oczekiwane bajty `98 9E 86 82 98 40 E0 A4 8A 9A 9E A8 8A 61 03 F0 41 C0 DB`. Treść `41 C0 DB` ma pozostać binarna.
- INT-01. Dla AX-01 i portu 12 oczekiwane KISS `C0 DB DC 98 9E 86 82 98 40 E0 A4 8A 9A 9E A8 8A 61 03 F0 41 DB DC DB DD C0`. Sprawdzić każdy pojedynczy punkt podziału, odczyt bajtowy i dwa kolejne pakiety w jednym odczycie.
- AX-02. Dla tego samego nagłówka i I z P=1, N(S)=7 i N(R)=0 w modulo 8 sterowanie 1E. Dla N(S)=127 i N(R)=0 w modulo 128 sterowanie FE 01. Oba z PID F0. RR z P=1 i N(R)=1 ma odpowiednio 31 oraz 01 03. Sprawdzić granice 0, 7/8 i 127/128, role C/R, P/F, RNR, REJ oraz SREJ z F=0/1. U pozostaje jednooktetowe.
- AX-03. Trasy 0, 2, 3, 8, 9 przekaźników, granice J=2, V/R=8, H w pośrednim adresie. Odrzucić brak EA, niepełny adres, nielegalny znak, SSID 16 na wejściu kodera, brak PID UI/I, ucięte drugie pole sterujące i niedozwolone info z COMP-004. TEST z COMP-005 dekodować z niezmienionym info. Reakcje maszyny stanów pozostają poza tym testem.
- K-01. [K1–K3](TEST-VECTORS.md), puste FEND, ucięte FESC, dane przed synchronizacją, nieznane polecenie, porty 0/12/15 i 16 na wejściu kodera. Sprawdzić dokładnie limit, limit+1 i poprawną następną ramkę. Dekoder po błędzie nie miesza danych dwóch interfejsów.
- VT-01. Przepełnić pierwszą parę, potwierdzić brak częściowego zapisu, przesłać poprawną ramkę drugą parą. Odłączyć pierwszą w środku escape. Po utworzeniu świeżej pary odebrać tylko nową ramkę. Powtórzyć całość deterministycznie.
- Kontrola jakości testu. Lokalnie zmienić jeden oczekiwany oktet w osobnej próbie, wykazać niepowodzenie odpowiedniego testu i cofnąć wyłącznie tę zmianę. Zachować wynik próby, do PR dołączyć poprawne wektory.

## 4. Podstawowe GitHub Actions i odbiór

Jeden workflow kontroli na pull_request, push do main i workflow_dispatch. Wyłącznie contents read, bez sekretów, wydawania i uprawnień zapisu. Przypiąć akcje do sprawdzonych SHA, wyłączyć zachowanie poświadczeń checkout. Linux wykonuje kontrolę formatu i Clippy. Macierz natywna Ubuntu, Windows i macOS buduje, testuje i uruchamia przykład na tym samym toolchainie. Zarejestrować OS, architekturę i wersję rustc. Nie utożsamiać trzech runnerów z całą macierzą CPU/SBC.

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets --locked -- -D warnings`
- `cargo build --workspace --all-targets --locked`
- `cargo test --workspace --locked`
- `cargo run --locked -p upr-engine --example virtual_link`

Zweryfikować faktyczne wykonanie testów kodeków i integracji, brak ignorowanych przypadków odbioru oraz skuteczność kontroli negatywnej. Zmierzyć rozmiar przykładu release, czas wykonania ustalonej serii, użycie pamięci i liczbę zależności na opisanym hoście. Oddzielić koszt procesu od samego kodeka. Kontrola LOC-10 pozostaje wymagana od pierwszych katalogów UI, bez tworzenia pustego zadania CI.

**Gotowe**, gdy przykład działa lokalnie i na trzech runnerach, niezależne wektory przechodzą, błędne wejścia nie powodują paniki ani przekroczenia granic buforów, a PR z kodem zawiera wyniki i ograniczenia. Uzupełnić TESTING, PROTOCOL-COMPLIANCE, REGISTER, PROJECT-STATUS i CHANGELOG. Nie zamykać COMP dotyczących sesji na podstawie kodeka. Nie deklarować pełnej zgodności, nie publikować i nie scalać bez zgody właściciela.
