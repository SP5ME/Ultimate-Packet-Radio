# Macierz wykonalności

Dowód działania w tej sesji dotyczy Debian 13 x86-64, hosta Station i testów bibliotek, bez GUI. Target w workflow oznacza skonfigurowaną próbę budowy. Nie potwierdza instalacji, obsługi urządzeń ani minimalnej wersji systemu.

| Station | Podejście do weryfikacji | Ryzyko |
|---|---|---|
| Debian, Ubuntu, Mint | Linux glibc, x86-64 i dostępne ARM64, usługa systemd oraz start ręczny | Różne reguły urządzeń, grupy użytkownika i wersje BlueZ |
| Raspberry Pi OS | ARM64 oraz osobno ARMv7 hard-float, start bez pulpitu | Pamięć, trwałość karty, współdzielone radio Bluetooth, ABI systemu 32-bit |
| Fedora, openSUSE | Instalacja usługi i katalogów danych, D-Bus | Polityki SELinux/AppArmor, ścieżki i uprawnienia pakietów |
| Arch Linux | Próbna aktualizacja zależności i restart systemd | Zmienne wersje bibliotek i narzędzi |
| Alpine | musl, OpenRC, S deploy/alpine/ultimatepr-station.initd | Statyczna binarka nie zapewnia usług D-Bus, certyfikatów ani narzędzi aktualizacji |
| Kontenery OCI/Docker | Osobny trwały wolumen, użytkownik bez roota, wybrany port szeregowy | BlueZ hosta, uprawnienia magistrali, niedostępność adaptera. Unikać trybu uprzywilejowanego |

Dla każdej instalacji sprawdzić dostęp konkretnego użytkownika usługi do urządzenia po ponownym podłączeniu, zatrzymanie i restart, osobno brak Bluetooth. Inne Linux i architektury dodawać po ustaleniu toolchainu i właściciela testu. ARMv7 nie potwierdza ARMv6.

| Terminal | Dowód poprzedniej generacji | Do sprawdzenia |
|---|---|---|
| Windows x64, x86 | T release.yml L55–60, MSVC, NSIS | WebView2, aktualizacja, powiadomienia i pamięć procesu x86 |
| Windows ARM64 | Brak celu w badanej macierzy | Natywny host, toolchain, zależności i instalator |
| Linux x64 | T release.yml L61–63 GNU | WebKitGTK, zasobnik, powiadomienia w różnych środowiskach, DEB i AppImage |
| Linux ARM64 | Brak celu w badanej macierzy | Dostępność bibliotek GUI i test na pulpicie ARM |
| macOS Intel i Apple Silicon | T release.yml L64–66 universal | Sprawdzić obie części binarium na maszynach, CoreBluetooth, autostart, podpis i dystrybucję |

Kandydat Tauri 2.11.6 wykorzystuje obecne kompetencje webowe i wtyczki. Trzeba zmierzyć start, RSS, obciążenie przy szybkim monitorze i zachowanie offline. Sprawdzić na klawiaturze, czytniku ekranu, przy powiększeniu i zmianie języka. Minimalne wersje z historycznego README nie ustanawiają zobowiązania nowej generacji. DEC-008 i DEC-009.
