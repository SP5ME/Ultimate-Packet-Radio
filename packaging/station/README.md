# UPR Station — Linux package

Select **Station Linux** in Actions, then choose x86_64, aarch64 (ARM64) or armv7 (32-bit hard-float including Raspberry Pi OS on ARMv7 or newer). ARMv6 is unsupported. Static musl binaries have no desktop requirement. No radio hardware has been certified.

1. Extract the Actions ZIP in a trusted, private directory. Verify the archive with `sha256sum -c *.tar.gz.sha256`, extract it with `tar -xzf upr-station-*.tar.gz` and enter the extracted directory. Checksums check integrity, not authorship. Only install reviewed builds.
2. For a foreground trial, as an unprivileged user run `./upr-station` in a fresh directory containing the binary. Open http://127.0.0.1:8080, log in with lowercase `admin` and `packet` and change the password. Stop with Ctrl+C. Keep radio hardware disconnected until you have reviewed the settings.
3. For a fresh service installation run `sudo sh install.sh` from the extracted directory. This installs the program under /opt/upr-station and creates a dedicated user with private state in /var/lib/upr-station. It leaves the service stopped and does not update existing installations. On systemd (e.g. Debian, Ubuntu, Raspberry Pi OS) run `sudo systemctl enable --now upr-station`. On Alpine OpenRC use `doas rc-update add upr-station default` and `doas rc-service upr-station start`, using doas instead of sudo for installation as needed. Check `curl -fsS http://127.0.0.1:8080/healthz` and use lowercase `admin` and `packet` at first login with the default panel address. Older releases store the initial password in `/var/lib/upr-station/operator.initial`. Only grant device group membership if required by the chosen TNC.
4. For remote administration leave the listener on loopback. Run `ssh -N -L 8080:127.0.0.1:8080 user@station-host` on your workstation and access http://127.0.0.1:8080. Do not expose plaintext HTTP on public networks. Stop via `sudo systemctl disable --now upr-station` or `doas rc-service upr-station stop` and `doas rc-update del upr-station default`.

For migration, stop both generations, preserve independent backups of the entire old data and configuration directories, including secrets, and test with copies under a separate unprivileged account first. Never point both generations at the same files or radios. Check file ownership, paths, port conflicts, account settings, automatic transmissions and radio permissions before switching. No automatic upgrade, account conversion guarantee or rollback is provided.

The archive contains corresponding sources in source/, license texts, notices, the Git SHA and rebuild command in BUILD.txt. Keep them together. Building requires the Rust toolchain from rust-toolchain.toml with the corresponding target plus the tools in packaging/station/build-tools.txt on Linux x86_64. Running the service does not require the build tools. Optional BLE may need additional software.

Adapted from SP5ME/UPR-Station 99365aeca9a0a94be0e50dbadae3c7c69b7e7ae1, deploy/server, deploy/alpine, scripts/package-server.py and .github/workflows/release.yml. The owner authorized GPL-3.0-only for UPR code. The original license notice is in licenses/UPR-Legacy-Apache-2.0.txt. The new installer uses separate paths and identities and omits the previous generation's download, update and publishing functions.

## curl

[Instalacja / Installation](../../README.md#station-linux) · Debian, Ubuntu, Raspberry Pi OS (systemd), Alpine (OpenRC, root or doas). ARMv6 is unsupported.

Aby sprawdzić skrypt przed uruchomieniem, pobierz go w prywatnym katalogu. / To inspect the script before running it, download it into a private directory.

```sh
curl -fsSL https://raw.githubusercontent.com/SP5ME/Ultimate-Packet-Radio/main/packaging/station/get.sh -o get.sh
less get.sh
sh get.sh --check
```

| Polecenie / Command | Działanie / Effect |
|---|---|
| `sh get.sh --check` | Pobiera i sprawdza pakiet bez instalacji. / Download and verify only. |
| `sh get.sh` | Nowa instalacja i autostart. / Fresh install and autostart. |
| `sh get.sh --update` | Pobiera najnowszy pakiet Station. / Fetch the newest Station package. |
| `sh get.sh --uninstall` | Zatrzymuje i usuwa usługę oraz katalog programu. / Stop and remove the service and program directory. |

**PL** Opcje zarządzania dotyczą instalacji przez ten skrypt. Wymagany jest `jq`. Przed aktualizacją zrób kopię danych. Skrypt wybiera według daty publikacji, pomija wydania testowe oraz wydania bez pakietu Station dla danego procesora. Błąd API lub brak prawidłowej sumy SHA-256 zatrzymuje instalację. Po zmianie binariów wykonaj `sudo systemctl restart upr-station` lub `doas rc-service upr-station restart`. Skrypt wypisze ścieżkę poprzednich binariów. Usunięcie zachowuje konto, dane w `/var/lib/upr-station` i wcześniejsze kopie. Zachowane konto i dane blokują ponowną świeżą instalację. Nie usuwaj ich bez kopii zapasowej.

**EN** Management options apply to installations made by this bootstrap. Requires `jq`. Back up data before updating. Selection uses publication date, skips previews and ignores releases without a matching Station package. API errors or a missing or invalid SHA-256 digest stop installation. Restart with `sudo systemctl restart upr-station` or `doas rc-service upr-station restart` after replacement. The script prints the previous binaries' path. Removal preserves the service account, data in `/var/lib/upr-station` and previous backups. Retained accounts and data prevent a fresh reinstall. Back them up before manual migration.

**Serial/USB, BLE** Na Debianie sprawdź grupę urządzenia przez `ls -l /dev/ttyUSB0`. Jeśli jest to `dialout`, można wykonać `sudo usermod -aG dialout upr-station` i zrestartować usługę. Daje to dostęp do wszystkich portów tej grupy. BLE wymaga działającego BlueZ i odpowiednich praw do D-Bus. Sprawdź `bluetoothctl list` oraz `sudo journalctl -u upr-station -n 50`. Instalator nie zmienia polityki dostępu.

On Debian inspect the actual device with `ls -l /dev/ttyUSB0`. If its group is `dialout`, optionally run `sudo usermod -aG dialout upr-station` and restart the service. This grants access to all ports in that group. BLE requires BlueZ and appropriate D-Bus permissions. Check `bluetoothctl list` and `sudo journalctl -u upr-station -n 50`. The installer leaves device policies unchanged.
