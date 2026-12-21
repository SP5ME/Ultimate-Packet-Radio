# Ultimate Packet Radio (UPR)

[English](#english-version) · [Pobieranie](#pobieranie) · [Instalacja i aktualizacja Station](#station-linux) · [Wydania][releases] · [Zgłoś błąd][issues]

Ultimate Packet Radio to rodzina aplikacji packet radio dla krótkofalowców. W tym repozytorium rozwijamy nową generację UPR Station i UPR Terminal na wspólnym silniku AX.25/KISS napisanym w Rust.

## Pobieranie

**Najnowsze stabilne wydanie** · Pobieranie bez konta GitHub · [Źródła i sumy SHA-256][releases]

| Aplikacja | System | Pobierz |
| --- | --- | --- |
| **Terminal** · aplikacja operatora | Windows x64 | [Instalator EXE][exe] |
| Terminal | Debian / Ubuntu x86_64 | [Pakiet DEB][deb] |
| Terminal | macOS Apple Silicon | [Obraz DMG][dmg] |
| **Station** · serwer z panelem WWW | Linux i Raspberry Pi | [Instalacja i aktualizacja](#station-linux) |

Terminal łączy się bezpośrednio z TNC. Station może pracować bez monitora i środowiska graficznego. Obie aplikacje działają niezależnie.

### Terminal — instalacja w Windows x64

1. Pobierz `UPR-Terminal-Windows-x64-setup.exe`. To instalator dla bieżącego użytkownika Windows x64. Terminal działa samodzielnie, bez serwera Station.
2. Przy aktualizacji otwórz folder danych z menu ikony Terminala obok zegara, zakończ aplikację z tego menu i skopiuj folder w bezpieczne miejsce.
3. Instalator jest niepodpisany. W folderze pobierania otwórz PowerShell i wpisz `Get-FileHash .\UPR-Terminal-Windows-x64-setup.exe -Algorithm SHA256`. Porównaj wynik z [SHA256SUMS](https://github.com/SP5ME/Ultimate-Packet-Radio/releases/latest/download/SHA256SUMS). Jeśli suma się różni, nie uruchamiaj pliku.
4. Uruchom EXE, przejdź przez kreator i otwórz **UPR Terminal** z menu Start. Jeśli instalator poprosi o Microsoft Edge WebView2 Runtime, zainstaluj ten składnik.
5. W **Settings** wybierz **Language → Polski**, wpisz swój znak i zapisz ustawienia. Sprawdź automatyczne nadawanie przed podłączeniem radia. W ustawieniach interfejsów TNC wybierz TCP, Serial/USB lub BLE. Dla BLE włącz skanowanie, wybierz radio z listy i zapisz ustawienia.

<a id="station-linux"></a>

### UPR Station na Linuksie — instalacja i aktualizacja

Jeden instalator obsługuje Debian, Ubuntu, Raspberry Pi OS (dawniej Raspbian) i inne dystrybucje z systemd oraz Alpine Linux z OpenRC. Dostępne architektury to x86_64, ARM64 i 32-bitowy ARMv7 hard-float. Starsze urządzenia ARMv6 są poza zakresem obsługi.

| System | Instalacja zależności |
| --- | --- |
| Debian, Ubuntu, Raspberry Pi OS | `sudo apt update && sudo apt install curl jq ca-certificates` |
| Alpine Linux | `apk add curl jq ca-certificates` jako root |
| Inna dystrybucja z systemd | Zainstaluj `curl`, `jq` i certyfikaty CA swoim menedżerem pakietów. |

Na komputerze stacji użyj konta z `sudo` lub `doas`, albo wykonaj polecenia jako root. Na Alpine możesz wykonać całą procedurę jako root.

**Nowa instalacja**

```sh
curl -fsSL https://raw.githubusercontent.com/SP5ME/Ultimate-Packet-Radio/main/packaging/station/get.sh -o get.sh &&
  sh get.sh --install
```

Instalator dobiera architekturę, pobiera najnowszy stabilny pakiet Station, sprawdza jego SHA-256 i uruchamia usługę z autostartem. Program trafia do `/opt/upr-station`, a dane i konfiguracja do `/var/lib/upr-station`.

**Aktualizacja istniejącej instalacji**

Dla instalacji wykonanej przez `get.sh` zrób kopię `/var/lib/upr-station`, a następnie pobierz aktualny skrypt i uruchom go z opcją `--update`. Aktualizacja zachowuje konfigurację, dane i konto operatora.

```sh
curl -fsSL https://raw.githubusercontent.com/SP5ME/Ultimate-Packet-Radio/main/packaging/station/get.sh -o get.sh &&
  sh get.sh --update
```

Po udanej aktualizacji uruchom usługę ponownie poleceniem właściwym dla systemu.

| System | Polecenie |
| --- | --- |
| systemd | `sudo systemctl restart upr-station` |
| Alpine z OpenRC | `rc-service upr-station restart` jako root |

Aby przy aktualizacji jawnie przełączyć domyślne `127.0.0.1:8080` na `0.0.0.0:8080`, uruchom `sh get.sh --update-lan`. Opcja zapisuje kopię `web.conf`, restartuje usługę i zachowuje konto operatora.

Dla instalacji ręcznej lub poprzedniej generacji UPR Station skorzystaj z [instrukcji pakietu i migracji](packaging/station/README.md).

**Sprawdzenie i logowanie**

Na stacji wykonaj `curl -fsS http://127.0.0.1:8080/healthz`. Działająca usługa odpowie `ok`. Po świeżej instalacji z nasłuchem `0.0.0.0:8080` otwórz `http://ADRES_IP_STACJI:8080` w zaufanej sieci lokalnej. Po aktualizacji panel używa dotychczasowego adresu. Jeśli nasłuchuje na `127.0.0.1`, użyj lokalnej przeglądarki lub tunelu `ssh -N -L 8080:127.0.0.1:8080 użytkownik@adres-stacji`.

Dane pierwszego logowania podaje instalator. W wydaniach z domyślnym hasłem jest to `admin` / `packet`. Jeśli instalator wskazuje plik `operator.initial`, odczytaj hasło na stacji przez `sudo cat /var/lib/upr-station/operator.initial` lub wykonaj `cat` jako root. Po aktualizacji zaloguj się dotychczasowym kontem. Hasło możesz zmienić w panelu.

Pakiety do instalacji ręcznej · [x86_64][x86_64] · [ARM64][aarch64] · [ARMv7 hard-float][armv7]. [Sprawdzenie pakietu, uprawnienia TNC i odinstalowanie](packaging/station/README.md#curl)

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

**Latest stable release** · No GitHub account required · [Sources and SHA-256 checksums][releases]

| Application | Platform | Download |
| --- | --- | --- |
| **Terminal** · desktop client | Windows x64 | [EXE installer][exe] |
| Terminal | Debian / Ubuntu x86_64 | [DEB package][deb] |
| Terminal | macOS Apple Silicon | [DMG image][dmg] |
| **Station** · web-managed server | Linux and Raspberry Pi | [Install and update](#station-linux-en) |

Terminal connects directly to a TNC. Station runs headless. Both applications work independently.

#### Terminal — Windows x64 installation

1. Download `UPR-Terminal-Windows-x64-setup.exe`. It installs for the current Windows x64 user. Terminal runs independently of Station.
2. If upgrading, open the data folder from the Terminal tray menu, quit Terminal from that menu and back up the folder.
3. The installer is unsigned. Open PowerShell in the download folder and run `Get-FileHash .\UPR-Terminal-Windows-x64-setup.exe -Algorithm SHA256`. Compare the result with [SHA256SUMS](https://github.com/SP5ME/Ultimate-Packet-Radio/releases/latest/download/SHA256SUMS). Stop if the hash differs.
4. Run the EXE, follow the wizard and launch **UPR Terminal** from Start. Install Microsoft Edge WebView2 Runtime if prompted.
5. In **Settings**, choose your language, enter your callsign and save. Check automatic transmissions before connecting a radio. Select TCP, Serial/USB or BLE in the TNC interface settings. For BLE, start scanning, select the radio and save.

<a id="station-linux-en"></a>

#### UPR Station on Linux — installation and updates

The same installer supports Debian, Ubuntu, Raspberry Pi OS (formerly Raspbian) and other systemd distributions, plus Alpine Linux with OpenRC. Packages are available for x86_64, ARM64 and 32-bit ARMv7 hard-float. Older ARMv6 devices are outside the supported range.

| System | Install prerequisites |
| --- | --- |
| Debian, Ubuntu, Raspberry Pi OS | `sudo apt update && sudo apt install curl jq ca-certificates` |
| Alpine Linux | Run `apk add curl jq ca-certificates` as root. |
| Other systemd distribution | Install `curl`, `jq` and CA certificates with your package manager. |

Run these commands on the station host with a `sudo` or `doas` account, or as root. On Alpine you can run the entire procedure as root.

**Fresh installation**

```sh
curl -fsSL https://raw.githubusercontent.com/SP5ME/Ultimate-Packet-Radio/main/packaging/station/get.sh -o get.sh &&
  sh get.sh --install
```

The installer selects the architecture, downloads the newest stable Station package, verifies its SHA-256 and starts the service with autostart enabled. Program files go in `/opt/upr-station`, and data and configuration go in `/var/lib/upr-station`.

**Updating an existing installation**

For an installation made with `get.sh`, back up `/var/lib/upr-station`, then download the current script and run it with `--update`. Updates retain your configuration, data and operator account.

```sh
curl -fsSL https://raw.githubusercontent.com/SP5ME/Ultimate-Packet-Radio/main/packaging/station/get.sh -o get.sh &&
  sh get.sh --update
```

After a successful update, restart the service using the command for your system.

| System | Command |
| --- | --- |
| systemd | `sudo systemctl restart upr-station` |
| Alpine with OpenRC | Run `rc-service upr-station restart` as root. |

To switch the default `127.0.0.1:8080` to `0.0.0.0:8080` during an update, run `sh get.sh --update-lan`. This backs up `web.conf`, restarts the service and retains the operator account.

For a manual installation or a previous-generation UPR Station, see the [package and migration instructions](packaging/station/README.md).

**Check the service and sign in**

Run `curl -fsS http://127.0.0.1:8080/healthz` on the station host. A running service replies with `ok`. After a fresh installation bound to `0.0.0.0:8080`, open `http://STATION_IP:8080` on your trusted LAN. After an update, the panel uses its existing address. If bound to `127.0.0.1`, use a local browser or an SSH tunnel with `ssh -N -L 8080:127.0.0.1:8080 user@station-host`.

The installer displays the first sign-in instructions. Releases with a default password use `admin` / `packet`. If the installer points to `operator.initial`, read the password on the host with `sudo cat /var/lib/upr-station/operator.initial` or run `cat` as root. After updating, sign in with your existing account. You can change the password in the panel.

Manual installation packages · [x86_64][x86_64] · [ARM64][aarch64] · [ARMv7 hard-float][armv7]. [Package verification, TNC permissions and removal](packaging/station/README.md#curl)

In settings, enter your callsign and configure a TNC interface. Both applications support KISS over TCP/IP, serial/USB and BLE, with multiple TNC interfaces and AX.25 sessions. English is the default language. Polish is available in settings.

Native BLE scanning lists nearby devices and recognizes known GATT profiles. The project owner verified a Windows connection to a Radtel radio running Ferrite and exchanged messages with a BBS in both directions. Other devices and full AX.25 conformance need separate validation.

### TNC Proxy

Enable **TNC Proxy · KISS TCP** on an individual interface to share its TNC with other applications. The proxy is off by default. When enabled, it listens on loopback, for example `127.0.0.1:8100`. Clients use KISS port 0. LAN access requires explicit opt-in and the computer's private IPv4 address. KISS clients are unauthenticated and can transmit. See the [manual tests](docs/MANUAL-TESTS.md#tnc-proxy) for details.

### Support

[Report a bug][issues] with the build, OS, TNC model and steps to reproduce. Remove passwords, tokens and private messages from logs and screenshots. [Manual tests](docs/MANUAL-TESTS.md) · [CI results][ci]

See the [desktop documentation](apps/desktop/README.md) and [licensing notes](docs/LICENSING.md). UPR-owned code in the new generation is licensed under [GPL-3.0-only](LICENSE).

[releases]: https://github.com/SP5ME/Ultimate-Packet-Radio/releases/latest
[issues]: https://github.com/SP5ME/Ultimate-Packet-Radio/issues/new/choose
[ci]: https://github.com/SP5ME/Ultimate-Packet-Radio/actions
[exe]: https://github.com/SP5ME/Ultimate-Packet-Radio/releases/latest/download/UPR-Terminal-Windows-x64-setup.exe
[deb]: https://github.com/SP5ME/Ultimate-Packet-Radio/releases/latest/download/upr-terminal-linux-amd64.deb
[dmg]: https://github.com/SP5ME/Ultimate-Packet-Radio/releases/latest/download/UPR-Terminal-macOS-arm64.dmg
[x86_64]: https://github.com/SP5ME/Ultimate-Packet-Radio/releases/latest/download/upr-station-x86_64.tar.gz
[aarch64]: https://github.com/SP5ME/Ultimate-Packet-Radio/releases/latest/download/upr-station-aarch64.tar.gz
[armv7]: https://github.com/SP5ME/Ultimate-Packet-Radio/releases/latest/download/upr-station-armv7.tar.gz
