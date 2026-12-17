# UPR Terminal

Desktop test build. The native window embeds its own Rust engine and serves its UI on a random loopback port with a new per-launch secret. No external Station is required. Never share a profile between running programs. Back up profiles before testing. Use `--config /absolute/path/to/station.conf` in a dedicated directory to use an isolated profile. Otherwise the historical profile and autostart keys are retained. Windows imports missing data from the old LocalAppData profile once. Existing configuration is backed up when replaced. Only connect a transmitter after reviewing incoming calls, automatic replies, beacons and interface settings. Closing the window minimizes to the tray if available. Use Quit to stop the radio. Restart after changing language for the tray labels.

## Budowanie

W katalogu apps/desktop użyj Rust 1.88, Node.js i Pythona 3. Python zbiera noty na etapie budowy. Opcjonalny most BLE ma osobne wymagania. Wymagania systemowe pokazuje workflow desktop.yml.

```sh
cargo fetch --locked
python3 notices.py
npm exec --yes --package=@tauri-apps/cli@2.11.5 -- tauri icon app-icon.png --output icons
node test-bridge.cjs
cargo test --locked
npm exec --yes --package=@tauri-apps/cli@2.11.5 -- tauri build --bundles deb --no-sign -- --locked
```

Dla Windows wybierz nsis, dla macOS dmg. Artefakt terminal-source o tym samym SHA zawiera kod źródłowy wraz z zależnościami Rust, w tym MPL-2.0. Instalatory testowe są niepodpisane. Nie usuwaj not ani źródeł przy przekazywaniu. Wszystkie instalacje wymagają prób na docelowych systemach.

## Pochodzenie

SP5ME/UPR-Terminal 9e517ee6426387f38eacc0b2008a9640076ab256, desktop/, ultimatepr-station-icon.png, scripts/desktop-licenses.py, licenses/desktop i kroki pakowania release.yml. Copyright 2026 UltimatePR Station contributors. Na podstawie zgody SP5ME własny kod adaptowano na GPL-3.0-only. Zachowano oryginalną notę Apache w licenses/UPR-Legacy-Apache-2.0.txt oraz teksty licencji i odnośniki źródłowe dla zależności. Znak i materiały innych autorów zachowują własne warunki.

Osobny workspace izoluje Tauri, biblioteki systemowe i ich kompilację od Station. Używa upr-runtime bez funkcji station. Wspólne katalogi en/pl obejmują menu i dialogi. Utrzymano rejestrację autostartu, tray i powiadomienia z poprzednika. Dodano dźwięk macOS, kontrolę migracji i uwierzytelnienie każdego lokalnego żądania API. Instalatorów poprzedniej generacji nie uruchamiać jednocześnie z próbą nowej wersji.
