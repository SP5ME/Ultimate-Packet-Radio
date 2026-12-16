# KISS przez BLE

## Dowody

- [F i L](REFERENCES.md). Ferrite README L34 deklaruje KISS na Bluetooth i kablu. crates/ferrite-app/src/ports.rs L14–18 i 200–205 przekierowuje Port::Bt do To::Kiss. tests/ports.rs L195–206 rozróżnia port 0 i obcy port 1. digimodes/uaprs/src/kiss.rs L9–75 opisuje transport bez FCS. Nie wykonano testów firmware.
- F tools/ferrite_link.py L39–48, 207–242 opisuje BT513, usługę FFE0, FFE1 z notify i write without response, porcje 20 B oraz tempo dla UART 9600. To narzędzie używa też własnego protokołu Link z COBS. Nie przenosić jego opakowania ani poleceń sterujących do KISS.
- L src/bleTransport.ts L5, 49–100, 108–128 wiąże rt-950-pro z usługą 0000ffe0-0000-1000-8000-00805f9b34fb i charakterystyką 0000ffe1-0000-1000-8000-00805f9b34fb. Obserwacja zerwania GATT, ponowienie, subskrypcja i szeregowanie zapisów po 20 B bez odpowiedzi. Jest to dowód zachowania klienta, nie potwierdzenie firmware badanego egzemplarza.

## Propozycja DEC-004 i DEC-005

Wykryć urządzenie, uzyskać zgodę systemową, połączyć i odczytać usługi. Profil określa usługę, niezależne RX i TX (mogą wskazywać tę samą charakterystykę), notify lub indicate, zapis z potwierdzeniem lub bez, wymagania parowania, limit i tempo. Dopasować właściwości, nie samą nazwę. Przy niejednoznaczności operator wybiera profil. Brak zgodności blokuje TX.

Ustalić limit zapisu udostępniony przez API i profil. Uwzględnić narzut ATT dla danego rodzaju zapisu. 20 B jest obserwacją jednego klienta. Pojedynczy konsument ograniczonej kolejki wysyła porcje bez przeplotu. RX przekazuje każde powiadomienie do jednego dekodera KISS, także gdy rozcina FESC lub zawiera kilka ramek. Zerwanie unieważnia subskrypcje, fragmenty i oczekujące zapisy. Po ponownym połączeniu ponowić discovery oraz subskrypcję. Rozróżniać odmowę uprawnień od utraty zasięgu.

| Kandydat | Dane ze źródła | Koszt i niepewność |
|---|---|---|
| [btleplug](https://github.com/deviceplug/btleplug/tree/7bfb03d0cfb1c21282ddef55fd2cec6655164be9) 0.13.6 | Cargo.toml L6–8, 41–87, README L43–86. Tokio, bluez-async, CoreBluetooth, Windows GATT. Deklaracja MIT/Apache-2.0/BSD-3-Clause. Commit 2026-12-13. | Udokumentowana macierz funkcji. Linux wymaga dodatkowego filtrowania, macOS nie udostępnia MAC. Zweryfikować wybór adaptera i limity zapisu. |
| [Bluest](https://github.com/alexmoon/bluest/tree/0207a64535ad6fa65164ad89244f4377a8956357) 0.7.0 | Cargo.toml L1–12, README L73–100. Rust 1.88, BSD-2-Clause OR Apache-2.0. Tokio i bluer na Linux, inne runtime poza Linux. Commit 2026-12-01. | API parowania, ale różnice macOS i zachowanie wywołań synchronicznych na Linux wymagają prób. |

Daty commitów potwierdzają niedawną aktywność. Nie zmierzono stabilności, pamięci, MTU ani niezawodności rozłączania. Żadnej biblioteki nie dodano. Dla obu porównać ten sam zapis ruchu, liczbę błędów, RSS i czas powrotu po utracie adaptera.

HW-001 wymaga zapisania modelu, wersji Ferrite, systemu, adaptera, właściwości GATT i legalnych warunków próby. Oddzielnie porównać bajty KISS w obu kierunkach, UI oraz zestawienie, transfer I/RR i DISC/UA z niezależnym partnerem. Odbiór APRS nie zamyka tej próby. HW-002 obejmuje inny profil i systemy docelowe.

W zbadanych wersjach btleplug src/api/mod.rs L336–337 udostępnia mtu(), a Bluest src/characteristic.rs L66–73 max_write_len i wariant asynchroniczny. Są to różne wielkości. Test graniczny powinien sprawdzić maksymalny zapis przy obu trybach potwierdzenia na każdym backendzie.
