# Ultimate Packet Radio (UPR)

[English version](#english-version)

Ultimate Packet Radio to rodzina aplikacji packet radio dla krótkofalowców. W tym repozytorium rozwijamy nową generację UPR Station i UPR Terminal na wspólnym silniku AX.25/KISS napisanym w Rust.

| Aplikacja | Przeznaczenie | Pakiety testowe |
| --- | --- | --- |
| **UPR Terminal** | Samodzielna aplikacja desktopowa operatora. Łączy się bezpośrednio z TNC. | Windows x64 (`*-setup.exe`), Linux (`.deb`) i macOS (`.dmg`). [Terminal desktop][desktop-ci] |
| **UPR Station** | Stacja bez środowiska graficznego, zarządzana przez panel WWW. | Linux x86_64, ARM64 i ARMv7, w tym odpowiednie konfiguracje Raspberry Pi. [Station Linux][station-ci] |

## Pobieranie i pierwsze uruchomienie

Otwórz ostatni udany przebieg odpowiedniego workflow dla wersji, którą chcesz sprawdzić. W sekcji **Artifacts** pobierz pakiet pasujący do systemu i architektury. GitHub udostępnia artefakty czasowo jako archiwa ZIP i może wymagać zalogowania. W Windows wypakuj ZIP i uruchom `*-setup.exe`. To kompilacje do testów, których stan opisuje [status projektu](docs/PROJECT-STATUS.md).

W ustawieniach wpisz własny znak wywoławczy i skonfiguruj interfejs TNC. Aplikacje obsługują KISS przez TCP/IP, Serial/USB i BLE oraz pozwalają korzystać z wielu interfejsów i sesji AX.25. Angielski jest językiem domyślnym, a polski można wybrać w ustawieniach.

Natywne skanowanie BLE pozwala wybrać urządzenie z listy i rozpoznać znany profil GATT. Właściciel potwierdził na Windows połączenie z Radtelem z firmware Ferrite i dwukierunkową wymianę wiadomości z BBS. Wyniki dla innych urządzeń i pełna zgodność AX.25 wymagają osobnej weryfikacji.

## TNC Proxy

W ustawieniach wybranego interfejsu możesz włączyć **TNC Proxy · KISS TCP**, aby inne programy mogły współdzielić ten TNC. Proxy jest domyślnie wyłączone. Po włączeniu nasłuchuje lokalnie, np. na `127.0.0.1:8100`. Klient używa portu KISS 0. Dostęp z LAN wymaga osobnego włączenia i wskazania prywatnego adresu IPv4 komputera. KISS nie uwierzytelnia klientów, a podłączony program może nadawać. Więcej w [instrukcji testów](docs/MANUAL-TESTS.md#tnc-proxy).

Zobacz też [dokumentację desktopową](apps/desktop/README.md) i [zasady licencjonowania](docs/LICENSING.md). Własny kod nowej generacji UPR jest objęty licencją [GPL-3.0-only](LICENSE).

## English version

Ultimate Packet Radio is a suite of amateur packet radio applications. This repository hosts the new generation of UPR Station and UPR Terminal, built on a shared Rust AX.25/KISS engine.

| Application | Purpose | Test packages |
| --- | --- | --- |
| **UPR Terminal** | Standalone desktop operator application that connects directly to a TNC. | Windows x64 (`*-setup.exe`), Linux (`.deb`) and macOS (`.dmg`). [Terminal desktop][desktop-ci] |
| **UPR Station** | Headless station managed through a web panel. | Linux x86_64, ARM64 and ARMv7, including suitable Raspberry Pi configurations. [Station Linux][station-ci] |

### Download and setup

Open the latest successful workflow run for the version you want to test. Under **Artifacts**, download the package for your operating system and architecture. GitHub serves artifacts as ZIP archives for a limited time and may require sign-in. On Windows, extract the ZIP and run `*-setup.exe`. These are test builds. See the [project status](docs/PROJECT-STATUS.md) for current validation results.

In settings, enter your callsign and configure a TNC interface. Both applications support KISS over TCP/IP, serial/USB and BLE, with multiple TNC interfaces and AX.25 sessions. English is the default language. Polish is available in settings.

Native BLE scanning lists nearby devices and recognizes known GATT profiles. The project owner verified a Windows connection to a Radtel radio running Ferrite and exchanged messages with a BBS in both directions. Other devices and full AX.25 conformance need separate validation.

### TNC Proxy

Enable **TNC Proxy · KISS TCP** on an individual interface to share its TNC with other applications. The proxy is off by default. When enabled, it listens on loopback, for example `127.0.0.1:8100`. Clients use KISS port 0. LAN access requires explicit opt-in and the computer's private IPv4 address. KISS clients are unauthenticated and can transmit. See the [manual tests](docs/MANUAL-TESTS.md#tnc-proxy) for details.

See the [desktop documentation](apps/desktop/README.md) and [licensing notes](docs/LICENSING.md). UPR-owned code in the new generation is licensed under [GPL-3.0-only](LICENSE).

[desktop-ci]: https://github.com/SP5ME/Ultimate-Packet-Radio/actions/workflows/desktop.yml
[station-ci]: https://github.com/SP5ME/Ultimate-Packet-Radio/actions/workflows/station.yml
