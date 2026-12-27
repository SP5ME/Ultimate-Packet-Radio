# UPRtnc · własny modem na Windows x64

Uruchom `target/uprtnc-native-windows/UPRtnc.exe` z zainstalowanym .NET 8 Desktop Runtime x64. Wybierz audio i profil. Klient KISS łączy się domyślnie z `127.0.0.1:8001`. Jeden tor półdupleksowy obsługuje jednego klienta i jeden konfigurowalny port logiczny 0–15. Przy sesji pracuje tylko wejście audio, dopóki operator nie włączy TX przy uruchomieniu modemu.

Backend Rust `uprtnc-modem.exe` przetwarza audio WinMM 48 kHz mono. DSP wykorzystuje korelację dwóch tonów i odzysk zegara ze zmian symbolu. HDLC obsługuje NRZI, flagi, bit stuffing i FCS. Wspólny kodek Engine obsługuje KISS. Dane ramki przechodzą bez zmiany bajtów. Limit prototypu to 15–512 oktetów bez FCS. KISS obsługuje ramki danych i TXDELAY. Pozostałe polecenia sterujące i p-persistence czekają na implementację. TX stosuje stałe oczekiwanie na wolny kanał.

| Profil | TX mark/space | RX mark/space |
|---|---:|---:|
| Bell 202, 1200 Bd | 1200/2200 Hz | 1200/2200 Hz |
| Bell 103 Originate, 300 Bd | 1270/1070 Hz | 2225/2025 Hz |
| Bell 103 Answer, 300 Bd | 2225/2025 Hz | 1270/1070 Hz |

PTT oferuje RTS i DTR. Pierwsze próby TX wykonuj na wirtualnym kablu audio lub na fizycznym kablu audio przy odłączonym radiu. Prototyp nie ma CAT. Tolerancja zakłóceń oraz PTT na fizycznym sprzęcie wymagają niezależnych prób.

## Budowa i próby

Wymagane są Rust z celem Windows MSVC x64, narzędzia Visual Studio C++ oraz SDK .NET 8. Skrypt buduje offline z lokalnej pamięci Cargo. Można wskazać zainstalowany toolchain przez `-RustToolchain stable`.

```powershell
& .\apps\uprtnc\build-windows.ps1 -RustToolchain stable
cargo +stable test --offline --locked --manifest-path apps/uprtnc/tnc/Cargo.toml
python apps/uprtnc/smoke.py target/uprtnc-native-windows/uprtnc-modem.exe
```

Test WinMM wymaga standardowego VB-CABLE. Skrypt wybiera wyłącznie urządzenia wirtualnego kabla, uruchamia dwa modemy z wyłączonym PTT i porównuje ramki KISS dla trzech kombinacji profili.

## Pochodzenie

Panel i silnik są kodem UPR na GPL-3.0-only. Własne DSP i HDLC są napisane dla UPR. KISS używa istniejącego kodu projektu. Wersja z Dire Wolf pozostaje w historii w commicie `f89f8b9` jako osobny prototyp referencyjny. Nowa paczka nie zawiera kodu, patcha ani binariów Dire Wolf.

Podstawy ramkowania opisano w [źródłach AX.25 i KISS](../../docs/STANDARDS.md). Dla AX.25 v2.2 pozostaje udokumentowana różnica statusu publikacji z lipca 1998 i Revision 10 z września 2017. Ocena dotyczy toru ramki. [Profil UPR](../../docs/AX25-PROFILE.md) · [Wektory projektu](../../docs/TEST-VECTORS.md)
