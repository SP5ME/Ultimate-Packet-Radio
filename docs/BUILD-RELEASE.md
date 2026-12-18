# GitHub Actions

## Audyt S/T

Obie .github/workflows/ci.yml L1–26 uruchamiają testy przy push na main, pull_request i ręcznie, z contents read, anulowaniem nieaktualnego przebiegu, Ubuntu 24.04 i Windows 2022. Wykonują kontrolę publikacji i cargo test --locked --tests. S L27–49 buduje serwer i testuje m.in. instalację oraz HTTP/KISS. T L41–56 osobno sprawdza desktop i licencje na Windows.

Oba release.yml wymagają workflow_dispatch. Sprawdzić odrębność tagów po połączeniu repozytoriów. Operacje publikacji mają contents write w osobnym zadaniu (S L129–130, T L120–121). Akcje checkout i obsługa artefaktów mają przypięte SHA. rustup update stable wprowadza zmienność mimo lockfile.

- S L46–118 weryfikuje wersję, używa cargo-zigbuild 0.23.2 dla x86_64, aarch64 i armv7 musleabihf, sprawdza brak INTERP, pakuje licencje i uruchamia kontener przez QEMU/Buildx z kontrolą /healthz. L149 odmawia nadpisania wydania.
- T L55–109 opisuje MSVC x64 i i686, Linux GNU x64 i universal-apple-darwin. Osobny Cargo.lock, CLI Tauri 2.11.5, instalator Windows sprawdzany przez PowerShell. Brak dowodu wykonania tych workflow w tej sesji.

## Propozycja DEC-010

1. PR z minimalnym odczytem i bez sekretów wydawniczych. Sprawdzić format, Clippy, testy jednostkowe i integracyjne, macierz protokołów, regresje, zależności, zgodność licencji i znane ostrzeżenia bezpieczeństwa. Zmiana Engine testuje oba produkty.
2. Przypiąć wersje toolchainu, akcji i narzędzi. Budować osobno produkty z lockfile i wybranymi funkcjami. Przechowywać SHA źródła i metrykę środowiska. Weryfikować powtarzalność przez drugą budowę i analizę różnic.
3. Testy interoperacyjności programowej oddzielić od ręcznie potwierdzanych testów sprzętowych. Każdy cel oznaczać jako zbudowany, uruchomiony lub zweryfikowany sprzętowo.
4. Niezależne wersje i tagi produktów. Zweryfikować nazwę, architekturę, manifest, zasoby, licencje, instalację i aktualizację z poprzednika. Utworzyć sumy SHA-256, zweryfikować pochodzenie przed promocją artefaktów.
5. Zapis tylko dla zatwierdzonego zadania wydawniczego, ponownie użyć zweryfikowanych artefaktów. Publikacja wyłącznie po zgodzie SP5ME. Wydawanie pozostaje wyłączone.

## Obowiązkowe kontrole docelowe

LOC-10 wymaga w GitHub Actions automatycznej kontroli [katalogów](LOCALIZATION.md) na PR i przed pakowaniem dla obu produktów. Próby negatywne obejmują brak wpisu PL, usunięcie bazowego EN, duplikat i zmianę argumentu. REQ-MOD-01 wymaga sprawdzenia grafu bez cykli, modułów w izolacji oraz minimalnego i pełnego zestawu opcji. Do decyzji o technologii dołączyć [pomiary](RESOURCE-REQUIREMENTS.md). W etapie D zapisano wymagania, bez wdrażania workflow.

## Obowiązkowy plan dystrybucji GPLv3 dla nowych produktów

Przed pierwszą dystrybucją binarną wdrożyć poniższe kontrole dla każdej wersji, platformy i konfiguracji. Dotyczą także instalatorów i aktualizacji. Artefakty testowe CI podlegają kontroli przed jakąkolwiek dalszą dystrybucją.

1. Z dokładnego commitu użytego do budowy przygotować archiwum odpowiedniego kodu źródłowego (Corresponding Source, §1) w preferowanej postaci do modyfikacji. Dołączyć źródła objętych obowiązkiem bibliotek, lokalne poprawki, interfejsy, manifesty, blokady wersji, skrypty i instrukcje budowania, instalacji, uruchamiania oraz modyfikacji. Udokumentować podstawę każdego wyłączenia, np. bibliotek systemowych. Sam Cargo.lock nie zapewnia źródeł.
2. Dołączyć GPLv3, informacje o prawach, zmianach i ich datach, braku gwarancji oraz wymagane noty zewnętrzne (§§4–5). Sprawdzić brak sprzecznych warunków instalatora. Dla produktów użytkowych objętych §6 dostarczyć również wymaganą informację instalacyjną, w tym procedury i klucze potrzebne do instalacji zmodyfikowanej wersji, jeśli wymagane.
3. Dla pobrań sieciowych zastosować §6(d). Obok każdego pliku binarnego umieścić bez dodatkowej opłaty równoważny dostęp do odpowiadającego archiwum źródeł oraz sumy SHA-256 obu plików. Powiązać je z produktem, wersją, platformą i SHA commitu. Utrzymać dostęp przez cały wymagany okres. Dla nośników fizycznych dołączać źródła na trwałym nośniku zgodnie z §6(a).
4. Przed publikacją pobrać archiwum bez uprawnień opiekuna, sprawdzić sumy, zbudować i sprawdzić instalację na czystym środowisku. Zachować dowód weryfikacji. Brak źródeł, not, odpowiedniej informacji instalacyjnej lub dostępu blokuje dystrybucję. Wymagana oddzielna zgoda właściciela.

## Pakiety testowe

[Engine](../.github/workflows/engine.yml) sprawdza kod i dwie sesje w wariantach Station oraz Terminal. [Station Linux](../.github/workflows/station.yml) buduje statyczne archiwa z instalatorem, źródłami, notami i sumami dla trzech architektur. [Terminal desktop](../.github/workflows/desktop.yml) buduje DEB, NSIS i DMG. Zachowaj oddzielne archiwum terminal-source z tym samym SHA co instalator. W PR jest to SHA próbnego scalenia. Artefakty są tymczasowe (14 dni). Nie używać ich jako trwałego kanału udostępniania źródeł. [Instalacja i weryfikacja](MANUAL-TESTS.md).

## Linki pobierania w README

Przed oznaczeniem wydania jako **Latest** sprawdź komplet sześciu pakietów pod stałymi nazwami z README, źródła i `SHA256SUMS`. Wydania pojedynczego produktu nie oznaczaj jako Latest, bo pozostałe linki zwrócą 404. Po publikacji sprawdź pobieranie przez `releases/latest/download/` oraz `sh packaging/station/get.sh --check`. Instalator z `main` wybiera według daty publikacji najnowsze stabilne wydanie z pakietem Station dla danej architektury.
