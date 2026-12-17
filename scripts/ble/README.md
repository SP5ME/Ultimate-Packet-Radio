# KISS BLE — opcjonalny most GATT

Wymagany tylko dla BLE. Zainstaluj CPython 3.12 i Bleak w prywatnym środowisku użytkownika, poza katalogiem instalacji UPR. Linux wymaga działającego BlueZ, D-Bus i uprawnień użytkownika. Na macOS zezwól na Bluetooth dla procesu uruchamiającego program. Na Windows użyj interpretera ze zgodną architekturą WinRT. Nie uruchamiaj UPR z prawami administratora.

Linux i macOS, z poziomu powłoki uruchamiającej aplikację

```sh
python3 -m venv "$HOME/.upr-ble"
export UPR_BLE_PYTHON="$HOME/.upr-ble/bin/python"
"$UPR_BLE_PYTHON" -m pip install bleak==1.1.1
```

Windows PowerShell

```powershell
py -3.12 -m venv "$HOME\.upr-ble"
$env:UPR_BLE_PYTHON = "$HOME\.upr-ble\Scripts\python.exe"
& $env:UPR_BLE_PYTHON -m pip install bleak==1.1.1
```

Ustaw zmienną także w środowisku usługi. Domyślna nazwa polecenia to python3 (Windows python). Most jest wbudowany w binarium i uruchamiany przez interpreter w trybie izolowanym. Wskaż zaufany plik wykonywalny, bez argumentów. Zmiana interpretera umożliwia wykonanie kodu z prawami aplikacji.

## Profil

Skopiuj [example.json](example.json). Podaj ścieżkę pliku JSON jako profil BLE. Przykład wykorzystuje obserwacje BT513 z dokumentu docs/BLE.md. Przed TX sprawdź konfigurację konkretnego modemu. Nie wykryto automatycznie zgodności KISS.

- device to dokładny adres urządzenia, na macOS identyfikator CoreBluetooth. Identyfikatory można odczytać przez `python -m bleak` w środowisku z Bleak.
- service, rx, tx to UUID usługi, subskrybowanej charakterystyki (notify lub indicate) i charakterystyki zapisu. RX i TX mogą się pokrywać. Nie można wybierać spośród powtarzających się UUID.
- response wybiera zapis z odpowiedzią GATT. W przeciwnym razie wymagane jest write-without-response. pair prosi backend o parowanie. Na macOS żądanie może wystąpić przy dostępie do chronionej charakterystyki. Przy długim parowaniu wykonaj je wcześniej w systemie.
- chunk (1–512 B) ogranicza zapis dodatkowo do MTU ATT minus 3 oraz limitu zapisu bez odpowiedzi dla tego trybu. BlueZ może podawać tylko domyślne MTU 23. interval_ms (0–1000) określa przerwę między fragmentami. Dobierz tempo do bufora modemu.

Każde otwarcie tworzy odrębny proces, ponawia wykrywanie usług i subskrypcję. Limit rozpoczęcia wynosi 35 s. Błędy startu trafiają na stderr. Dwa wątki obsługują potoki. Kolejki Rust po 16 bloków do 1024 B na kierunek oraz kolejka 32 powiadomień do 512 B ograniczają buforowanie. Zapis oznacza przyjęcie przez transport. Przepełnienie kolejki powiadomień, utrata GATT lub błąd zapisu kończą most. Po zerwaniu należy odrzucić starą generację i ponownie otworzyć profil. Rozłączenie usuwa dane oczekujące. Kod nie opakowuje strumienia KISS dodatkowym protokołem radiowym.

## Pochodzenie, zależności i próby

Własny kod GPL-3.0-only opracowany od podstaw. Poprzednicy nie dostarczali wspólnego adaptera BLE. Profil nie zawiera kodu Ferrite ani APRSBox. [Bleak 1.1.1](https://pypi.org/project/bleak/1.1.1/) zapewnia API dla trzech systemów bez kolejnego runtime Rust. Ceną jest osobny proces Python na aktywne połączenie. Moduły instalowane osobno, bez redystrybucji w pakietach UPR. Sprawdzono LICENSE i METADATA dystrybucji PyPI dla Linux CPython 3.12. Bleak MIT © 2020 Henrik Blidh, dbus-fast 5.2.0 MIT © 2022 Bluetooth Devices Authors. MIT jest zgodna z GPLv3 przy zachowaniu wymaganych not. Przed ewentualnym dołączeniem składników do pakietu zweryfikować ponownie pełny graf dla platformy, w tym WinRT oraz PyObjC, i dołączyć oryginalne teksty licencji.

Testy offline z korzenia repozytorium — `python3 -B scripts/ble/test_bridge.py`. Sprawdzono import Bleak na Linux. Testy z atrapą API GATT obejmują limity fragmentów, wybór charakterystyk, utratę połączenia i przeciążenie odbioru. Brak sprzętowego potwierdzenia HW-001 i HW-002. Bez pomiarów sprzętowych tempa, RAM, niezawodności ani potwierdzenia parowania na poszczególnych systemach.

## Wykrywanie i GATT

Na komputerze z adapterem uruchom z katalogu źródeł poniższe polecenia w środowisku Bleak (na Windows użyj `& $env:UPR_BLE_PYTHON`).

```sh
"$UPR_BLE_PYTHON" -I scripts/ble/bridge.py --scan
"$UPR_BLE_PYTHON" -I scripts/ble/bridge.py --inspect "IDENTYFIKATOR"
```

Pierwsze polecenie skanuje przez 8 s, bez łączenia. W drugim podstaw wartość device wybranego urządzenia. Łączy się jednorazowo, odczytuje usługi oraz właściwości charakterystyk i rozłącza bez zapisu ani subskrypcji. Brak UUID w reklamie nie wyklucza usługi. Nie publikuj adresów innych urządzeń. Dla każdego TNC utwórz oddzielny profil i interfejs, np. `interface_VHF=ble:/etc/upr/vhf.json,0,0,true,Radio`. Profil musi być czytelny dla konta aplikacji. Błąd otwarcia lub rozłączenie powoduje ponowienie przez konektor.

[APRSBox Lite SQ9MDD](https://github.com/SQ9MDD/APRSBoxlite/blob/5face3f3f3bc686785fbd236fbb72300dd2ec587/src/bleTransport.ts#L5) jest aplikacją kliencką. Jej profil RT-950 Pro i zapis w porcjach po 20 B bez odpowiedzi odpowiadają example.json. Odczytano parametry z kodu MIT, bez kopiowania implementacji. Dla Radtel RT-950 Pro z Ferrite potwierdź tryb KISS w konkretnym firmware przed użyciem. Inne radia mogą mieć różne RX i TX. Zgodność radiowa oraz jednoczesna praca z wieloma rzeczywistymi TNC pozostają niezweryfikowane.

## Próba natywna

Na Linux x86_64 z Rust 1.88 skompilowano poza workspace próbę btleplug 0.13.6, Tokio i dbus 0.9.12 z funkcją vendored. Kompilator zaakceptował skan, otwarcie z timeoutem, odkrywanie usług, subskrypcję, odczyt MTU i zapis porcjami. Uruchomienie zatrzymał brak /run/dbus/system_bus_socket przed skanem. Brak dowodu działania z radiem. Backend Rust pozwoliłby pominąć instalację Pythona, ale wymaga integracji środowiska async, BlueZ na Linux i kontroli licencji oraz kosztu grafu zależności na wszystkich platformach. [btleplug](https://github.com/deviceplug/btleplug/blob/7bfb03d0cfb1c21282ddef55fd2cec6655164be9/LICENSE.md) udostępnia BSD-3-Clause, przy dystrybucji zachować noty. Nie dołączono tej zależności. DEC-005 pozostaje otwarta do prób parowania, MTU, reconnect i wielourządzeniowych na sprzęcie.
