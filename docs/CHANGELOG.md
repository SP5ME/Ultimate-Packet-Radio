# Historia zmian

## Unreleased

## v0.1.9

- **Terminal, Station** — Uporządkowano zakładki ustawień: interfejsy TNC są przed AX.25, powiadomienia pozostają rozwinięte, a pola wyboru mają jednolity kolor. Język, import i eksport konfiguracji oraz diagnostyka są w zakładce Aplikacja. / Settings tabs now place TNC interfaces before AX.25, show notification controls without collapsing, and use one checkbox color. Language, configuration import and export, and diagnostics are in Application.
- **Terminal** — Instalator Windows domyślnie wybiera aktualizację bez odinstalowania starszej wersji. / The Windows installer defaults to upgrading an older installation in place.
- **Terminal, Station** — Zachowano obsługę istniejących konfiguracji z `check_updates`. / Existing configurations containing `check_updates` remain supported.

## v0.1.8

- **Station** — Świeża instalacja udostępnia panel lokalnie i używa `admin` / `packet` bez wymuszania zmiany hasła. Aktualizacja zachowuje konto i adres nasłuchu. / A fresh installation binds the panel to loopback and uses `admin` / `packet` with optional password changes. Updates keep the existing account and bind address.
- Instrukcja instalacji i aktualizacji dla systemd i Alpine OpenRC. / Installation and update instructions for systemd and Alpine OpenRC.

## v0.1.7

- Ustawienia zachowują edycję między sekcjami i proszą o decyzję przed opuszczeniem widoku. / Settings retain edits between sections and prompt before leaving.

- Błędy formularzy wyświetlają się jako zamykane dymki w każdej zakładce. / Form errors appear as dismissible notices on all tabs.

## v0.1.6

### Added / Dodano
- Add MAIL beacons for unread personal mail and traffic, with deduplicated reception alerts and manual BBS connection. / Dodano beacony MAIL i powiadomienia o poczcie z możliwością ręcznego połączenia z BBS.
- Optional one-time GitHub release check at startup with a direct download link. / Opcjonalne sprawdzenie wydania na GitHubie raz przy starcie z przyciskiem pobierania.

- **Terminal, Station** — Ping AX.25 TEST z wyborem TNC i opcjonalną trasą digi. Jedna lub cztery próby bez otwierania sesji. Limit 15 s na próbę i odstęp 2 s między próbami to ustawienia UPR. RTT liczymy od zakolejkowania do odbioru odpowiedzi. Pusta odpowiedź nie potwierdza echa.

- **Terminal, Station** — Monitor i eksport oznaczają prefiksem `PROXY` ramki klientów zakolejkowane do TNC oraz ramki odebrane z TNC zakolejkowane dla klientów. Liczniki TX uwzględniają ruch klientów.

- **Terminal, Station** — W zakładce Interfejsy TNC można ponownie połączyć wybrany TNC bez przerywania pracy pozostałych. Reset kończy sesje AX.25 i połączenia proxy tego interfejsu.

### Changed / Zmieniono
- Station starts with lowercase admin and packet on fresh installations on the LAN and requires a password change. / Świeża instalacja w LAN Station używa admin i packet oraz wymaga zmiany hasła.
- Removed the extra line above Terminal and MHeard. / Usunięto dodatkową linię nad sesjami i MHeard.
- Ping with your own callsign checks for a repeat over the full digi path. / Ping własnego znaku sprawdza powrót ramki przez całą trasę digi.
- Removed sample callsigns and paths from forms. / Usunięto przykładowe znaki i trasy z formularzy.

- **Terminal, Station** — Po nawiązaniu połączenia wychodzącego kursor trafia do pola wiadomości w wybranej sesji. Połączenia przychodzące nie zmieniają położenia kursora.

- **Terminal, Station** — Po błędach BLE kolejne próby następują po 1–30 s. Monitor pokazuje numer próby, czas oczekiwania i dostępny opis błędu. Windows ponawia też wyszukiwanie zapisanego urządzenia i żąda utrzymania aktywnego połączenia GATT, jeśli system na to pozwala.

- **Terminal, Station** — Beacon MailBoxa przypada w połowie interwału stacji. Ręczne wysłanie nadaje tylko beacon stacji i rozpoczyna nowy cykl, jeśli automatyka jest włączona.

### Fixed / Naprawiono
- Mail Beacon alerts are deduplicated for the entire run. / Mail Beacon powiadamia o danym BBS raz na uruchomienie.
- AX.25 September 2017 uses the first clean UA to estimate RTT and increases T1 after timeout. / AX.25 w rewizji z 2017 r. szacuje RTT po UA bez ponowienia i wydłuża T1 po przekroczeniu czasu.
- Show release notices even with settings open. / Powiadomienia o aktualizacji pojawiają się także w ustawieniach.
- Distinguish link recovery from a new connection and localize duplicate session notices. / Rozróżniono przywrócenie łącza po resecie i nowe połączenie oraz przetłumaczono komunikat o istniejącej sesji.
- AX.25 v2.2 sends DM on recovery exhaustion. T1 accounts for digi hops and completed KISS writes. TNC diagnostics include discarded RX counts and the monitor flags ambiguous S frames.
- AX.25 v2.2 wysyła DM po wyczerpaniu prób odzyskania sesji. T1 uwzględnia trasę digi i pełny zapis KISS. Diagnostyka TNC podaje liczbę odrzuconych ramek RX, a monitor oznacza niejednoznaczne ramki S.

- **Terminal, Station** — Błędy ustawień pojawiają się w dymku u góry okna. Można go zamknąć ręcznie. Znika też po 10 sekundach lub po zmianie zakładki.

## v0.1.5

Pierwsze wspólne wydanie Terminala i Station. Dodano instalator Station przez curl z weryfikacją SHA-256, uzupełniono tłumaczenia Monitora i opublikowano instrukcje instalacji PL/EN.

## Modernizacja — pakiety testowe, bez wydania

Station i Terminal współdzielą obsługę radia, panel EN/PL, monitor, MHeard, połączenia, ramki UI i cykliczny beacon. Dodano zarządzanie KISS TCP, Serial/USB i mostem BLE. [Próby właściciela](MANUAL-TESTS.md).

## Etap 2, 2026-12-16 — bez wydania

Dodano link::Engine, kontekst błędów, kierunkowe limity, XID, C6, testy COMP i przykład virtual_session. CI uruchamia oba przykłady i anuluje zastąpione przebiegi. [Granice profilu](PROTOCOL-COMPLIANCE.md).

## Poprawki PR #2, 2026-12-16

Zmieniono Decoder::feed na synchroniczne wywołania funkcji odbiorcy. Dodano InvalidEscape z błędnym oktetem, cztery testy oraz [analizę błędów i limitów AX.25](API.md). Bez zmiany kodeka AX.25.

## Zmiana licencji w PR #2, 2026-12-16

SP5ME zastąpił wcześniejszą decyzję o Apache-2.0 wyborem GPL-3.0-only dla własnego kodu nowej generacji. Wcześniejsze skutecznie udzielone licencje pozostają w mocy. Zaktualizowano LICENSE, Cargo i SPDX, dodano kontrolę CI oraz plan dystrybucji źródeł. Po ostrzeżeniu o Node.js 20 przypięto actions/checkout v7.0.1 (Node.js 24) do pełnego SHA. Bez zmian funkcji silnika.

## Zadanie 1, 2026-12-16 — bez wydania

Dodano workspace Rust, upr-engine z niezależnymi modułami AX.25, KISS i transportu w pamięci, przykład virtual_link, wektory, testy regresji oraz CI na trzech systemach. Pierwotnie zapisano zgodę SP5ME na Apache-2.0 dla własnego kodu, LICENSE, SPDX i [pomiary](RESOURCE-REQUIREMENTS.md).

## Inicjalizacja A–C, 2026-12-16 według środowiska

- Zapisano wymagania SP5ME, reguły współpracy i sposób wznowienia pracy.
- Porównano Station v0.1.3 i Terminal v0.1.4. Utrwalono wyniki testów, inwentarz zależności oraz sześć grup obserwacji COMP.
- Dodano propozycje architektury, warianty decyzji i rejestr nieweryfikowanych zagadnień. Brak zmian w aplikacjach, licencji i procesie wydawania.

Kolejne wpisy powinny wskazywać ID wymagań, decyzję lub wynik, którego dotyczą, oraz ograniczenia dowodu.

## Etap D, 2026-12-16 według środowiska

- Porównano V/J/R/K. Skorygowano interpretację COMP-001 wg C4.2, rozdzielono moment XID i potwierdzono RISK-005 dla drugiego interfejsu. Powtórzono sześć grup COMP i K1 na S i T.
- Dodano AX25-PROFILE, ENGINE-OPTIONS, TEST-VECTORS i LOCALIZATION. Doprecyzowano REQ-PERF-01, REQ-MOD-01 oraz LOC-01–12. Zestawiono wszystkie decyzje do przeglądu SP5ME.

## Akceptacja fundamentów przez SP5ME, 2026-12-16

Zapisano dziewięć zatwierdzonych kierunków, w tym DEC-003 B, oraz trzy odroczenia. Dodano FIRST-TASK i kontrolę źródeł kodeków, a Apache-2.0 przedstawiono do osobnej decyzji. Zamknięto fazę dokumentacyjną bez implementacji i bez scalenia PR #1.
