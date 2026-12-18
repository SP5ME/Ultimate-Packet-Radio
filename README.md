# Ultimate Packet Radio (UPR)

[English](#english-version) · [Pobieranie](#pobieranie) · [Instalacja Station](#station-linux) · [Wydania][releases] · [Zgłoś błąd][issues]

Ultimate Packet Radio to rodzina aplikacji packet radio dla krótkofalowców. W tym repozytorium rozwijamy nową generację UPR Station i UPR Terminal na wspólnym silniku AX.25/KISS napisanym w Rust.

## Pobieranie

**Wydania testowe** · Pobieranie bez konta GitHub · [Źródła i sumy SHA-256][releases]

| Aplikacja | System | Pobierz |
| --- | --- | --- |
| **Terminal** · aplikacja operatora | Windows x64 | [Instalator EXE][exe] · poprawki Monitora `766cf05` |
| Terminal | Debian / Ubuntu x86_64 | [Pakiet DEB][deb] |
| Terminal | macOS Apple Silicon | [Obraz DMG][dmg] |
| **Station** · serwer z panelem WWW | Linux i Raspberry Pi | [Instalacja przez curl](#station-linux) |

Terminal łączy się bezpośrednio z TNC. Station może pracować bez monitora i środowiska graficznego. Obie aplikacje działają niezależnie.

### Terminal — instalacja w Windows x64

1. Pobierz `UPR-Terminal-766cf05-setup.exe`. To instalator dla bieżącego użytkownika Windows x64. Terminal działa samodzielnie, bez serwera Station.
2. Przy aktualizacji otwórz folder danych z menu ikony Terminala obok zegara, zakończ aplikację z tego menu i skopiuj folder w bezpieczne miejsce. Obie kompilacje mogą pokazywać wersję `0.1.5-dev.1`. Sprawdź oznaczenie `766cf05` w nazwie instalatora.
3. Instalator jest niepodpisany. W folderze pobierania otwórz PowerShell i wpisz `Get-FileHash .\UPR-Terminal-766cf05-setup.exe -Algorithm SHA256`. Porównaj wynik z [SHA256SUMS](https://github.com/SP5ME/Ultimate-Packet-Radio/releases/download/terminal-0.1.5-dev.1-766cf05/SHA256SUMS). Jeśli suma się różni, nie uruchamiaj pliku.
4. Uruchom EXE, przejdź przez kreator i otwórz **UPR Terminal** z menu Start. Jeśli instalator poprosi o Microsoft Edge WebView2 Runtime, zainstaluj ten składnik.
5. W **Settings** wybierz **Language → Polski**, wpisz swój znak i zapisz ustawienia. Sprawdź automatyczne nadawanie przed podłączeniem radia. W ustawieniach interfejsów TNC wybierz TCP, Serial/USB lub BLE. Dla BLE włącz skanowanie, wybierz radio z listy i zapisz ustawienia.

<a id="station-linux"></a>

### Station na Linux i Raspberry Pi — instalacja przez curl

Pakiety do instalacji ręcznej · [x86_64][x86_64] · [ARM64][aarch64] · [ARMv7 hard-float][armv7]

Na świeżym Debianie, Ubuntu lub Raspberry Pi OS z systemd wklej poniższe polecenie na komputerze stacji. Wymaga `curl`, `jq`, certyfikatów CA i uprawnień `sudo` lub roota. Brakujące narzędzia zainstalujesz przez `sudo apt install curl jq ca-certificates`.

```sh
curl -fsSL https://raw.githubusercontent.com/SP5ME/Ultimate-Packet-Radio/09be069be88d91e78bd5fc0328b9565516629410/packaging/station/get.sh | sh
```

[Skrypt](packaging/station/get.sh) dobiera x86_64, ARM64 lub ARMv7, pobiera najnowszy opublikowany pakiet Station dla tej architektury (także testowy), sprawdza jego SHA-256 według GitHub API i uruchamia usługę z autostartem. Istniejącej instalacji nie nadpisuje. Przed podłączeniem radia sprawdź ustawienia nadawania.

1. Na stacji odczytaj hasło początkowe poleceniem `sudo cat /var/lib/upr-station/operator.initial`.
2. Gdy stacja działa na innym urządzeniu, na swoim komputerze otwórz tunel `ssh -N -L 8080:127.0.0.1:8080 użytkownik@adres-stacji`. Podstaw własny login i adres. Zostaw sesję otwartą.
3. Otwórz [panel lokalny](http://127.0.0.1:8080), zaloguj się jako `admin` i zmień hasło. Panel nasłuchuje tylko lokalnie.

[Sprawdzenie pakietu, uprawnienia TNC, aktualizacja i usuwanie](packaging/station/README.md#curl)

W ustawieniach wpisz własny znak wywoławczy i skonfiguruj interfejs TNC. Aplikacje obsługują KISS przez TCP/IP, Serial/USB i BLE oraz pozwalają korzystać z wielu interfejsów i sesji AX.25. Angielski jest językiem domyślnym, a polski można wybrać w ustawieniach.

Natywne skanowanie BLE pozwala wybrać urządzenie z listy i rozpoznać znany profil GATT. Właściciel potwierdził na Windows połączenie z Radtelem z firmware Ferrite i dwukierunkową wymianę wiadomości z BBS. Wyniki dla innych urządzeń i pełna zgodność AX.25 wymagają osobnej weryfikacji.

## TNC Proxy

W ustawieniach wybranego interfejsu możesz włączyć **TNC Proxy · KISS TCP**, aby inne programy mogły współdzielić ten TNC. Proxy jest domyślnie wyłączone. Po włączeniu nasłuchuje lokalnie, np. na `127.0.0.1:8100`. Klient używa portu KISS 0. Dostęp z LAN wymaga osobnego włączenia i wskazania prywatnego adresu IPv4 komputera. KISS nie uwierzytelnia klientów, a podłączony program może nadawać. Więcej w [instrukcji testów](docs/MANUAL-TESTS.md#tnc-proxy).

### Pomoc i zgłoszenia

[Zgłoś błąd][issues]. Podaj wersję, system, model TNC i kroki odtworzenia. Usuń hasła, tokeny i prywatną korespondencję z logów oraz zrzutów. [Testy użytkowe](docs/MANUAL-TESTS.md) · [Wyniki CI][ci]

Zobacz też [dokumentację desktopową](apps/desktop/README.md) i [zasady licencjonowania](docs/LICENSING.md). Własny kod nowej generacji UPR jest objęty licencją [GPL-3.0-only](LICENSE).

## English version

Ultimate Packet Radio is a suite of amateur packet radio applications. This repository hosts the new generation of UPR Station and UPR Terminal, built on a shared Rust AX.25/KISS engine.

### Downloads

**Preview builds** · No GitHub account required · [Sources and SHA-256 checksums][releases]

| Application | Platform | Download |
| --- | --- | --- |
| **Terminal** · desktop client | Windows x64 | [EXE installer][exe] · Monitor fixes `766cf05` |
| Terminal | Debian / Ubuntu x86_64 | [DEB package][deb] |
| Terminal | macOS Apple Silicon | [DMG image][dmg] |
| **Station** · web-managed server | Linux and Raspberry Pi | [Install with curl](#station-linux-en) |

Terminal connects directly to a TNC. Station runs headless. Both applications work independently.

#### Terminal — Windows x64 installation

1. Download `UPR-Terminal-766cf05-setup.exe`. It installs for the current Windows x64 user. Terminal runs independently of Station.
2. If upgrading, open the data folder from the Terminal tray menu, quit Terminal from that menu and back up the folder. Both builds may display `0.1.5-dev.1`. Check for `766cf05` in the installer filename.
3. The installer is unsigned. Open PowerShell in the download folder and run `Get-FileHash .\UPR-Terminal-766cf05-setup.exe -Algorithm SHA256`. Compare the result with [SHA256SUMS](https://github.com/SP5ME/Ultimate-Packet-Radio/releases/download/terminal-0.1.5-dev.1-766cf05/SHA256SUMS). Stop if the hash differs.
4. Run the EXE, follow the wizard and launch **UPR Terminal** from Start. Install Microsoft Edge WebView2 Runtime if prompted.
5. In **Settings**, choose your language, enter your callsign and save. Check automatic transmissions before connecting a radio. Select TCP, Serial/USB or BLE in the TNC interface settings. For BLE, start scanning, select the radio and save.

<a id="station-linux-en"></a>

#### Station on Linux and Raspberry Pi — install with curl

Manual installation packages · [x86_64][x86_64] · [ARM64][aarch64] · [ARMv7 hard-float][armv7]

On a fresh Debian, Ubuntu or Raspberry Pi OS system with systemd, run this on the station host. Requires curl, jq, CA certificates and sudo or root. Install missing tools with `sudo apt install curl jq ca-certificates`.

```sh
curl -fsSL https://raw.githubusercontent.com/SP5ME/Ultimate-Packet-Radio/09be069be88d91e78bd5fc0328b9565516629410/packaging/station/get.sh | sh
```

The [installer](packaging/station/get.sh) selects x86_64, ARM64 or ARMv7, downloads the most recently published Station package for that architecture (including previews), verifies its SHA-256 against the GitHub API and starts the service at boot and immediately. It refuses to overwrite an existing installation. Check transmit settings before connecting a radio.

1. Read the initial password on the host with `sudo cat /var/lib/upr-station/operator.initial`.
2. For a remote station, run `ssh -N -L 8080:127.0.0.1:8080 user@station-host` on your computer with your SSH login and hostname. Keep this session open.
3. Open the [local panel](http://127.0.0.1:8080), sign in as `admin` and change the password. The panel listens on loopback only.

[Verification, TNC permissions, updates and removal](packaging/station/README.md#curl)

In settings, enter your callsign and configure a TNC interface. Both applications support KISS over TCP/IP, serial/USB and BLE, with multiple TNC interfaces and AX.25 sessions. English is the default language. Polish is available in settings.

Native BLE scanning lists nearby devices and recognizes known GATT profiles. The project owner verified a Windows connection to a Radtel radio running Ferrite and exchanged messages with a BBS in both directions. Other devices and full AX.25 conformance need separate validation.

### TNC Proxy

Enable **TNC Proxy · KISS TCP** on an individual interface to share its TNC with other applications. The proxy is off by default. When enabled, it listens on loopback, for example `127.0.0.1:8100`. Clients use KISS port 0. LAN access requires explicit opt-in and the computer's private IPv4 address. KISS clients are unauthenticated and can transmit. See the [manual tests](docs/MANUAL-TESTS.md#tnc-proxy) for details.

### Support

[Report a bug][issues] with the build, OS, TNC model and steps to reproduce. Remove passwords, tokens and private messages from logs and screenshots. [Manual tests](docs/MANUAL-TESTS.md) · [CI results][ci]

See the [desktop documentation](apps/desktop/README.md) and [licensing notes](docs/LICENSING.md). UPR-owned code in the new generation is licensed under [GPL-3.0-only](LICENSE).

[releases]: https://github.com/SP5ME/Ultimate-Packet-Radio/releases
[issues]: https://github.com/SP5ME/Ultimate-Packet-Radio/issues/new/choose
[ci]: https://github.com/SP5ME/Ultimate-Packet-Radio/actions
[exe]: https://github.com/SP5ME/Ultimate-Packet-Radio/releases/download/terminal-0.1.5-dev.1-766cf05/UPR-Terminal-766cf05-setup.exe
[deb]: https://github.com/SP5ME/Ultimate-Packet-Radio/releases/download/v0.1.5-dev.1/upr-terminal-linux-amd64.deb
[dmg]: https://github.com/SP5ME/Ultimate-Packet-Radio/releases/download/v0.1.5-dev.1/UPR-Terminal-macOS-arm64.dmg
[x86_64]: https://github.com/SP5ME/Ultimate-Packet-Radio/releases/download/v0.1.5-dev.1/upr-station-x86_64.tar.gz
[aarch64]: https://github.com/SP5ME/Ultimate-Packet-Radio/releases/download/v0.1.5-dev.1/upr-station-aarch64.tar.gz
[armv7]: https://github.com/SP5ME/Ultimate-Packet-Radio/releases/download/v0.1.5-dev.1/upr-station-armv7.tar.gz
