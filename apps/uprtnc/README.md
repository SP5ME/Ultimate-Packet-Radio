# UPRtnc · prototyp Windows x64

Uruchom `target/uprtnc-windows/UPRtnc.exe`. Wymagany .NET 8 Desktop Runtime x64. Wybierz wejście i wyjście audio, profil modemu i port logiczny, a następnie uruchom modem. Klient KISS łączy się z `127.0.0.1:8001` lub z portem TCP wybranym w panelu. Można mapować jeden tor audio na dowolny pojedynczy port logiczny 0–15.

Uruchomienie domyślnie zezwala tylko na odbiór. Do próby TX bez RF odłącz radio i połącz urządzenia audio przewodem z dopasowanym poziomem. Zaznaczenie nadawania pozwala klientowi KISS wysyłać ramki. PTT może przełączać RTS albo DTR na wskazanym porcie COM. Prototyp nie ma CAT ani równoległych torów. Status Bell 103 dotyczy rozdzielnych tonów TX/RX i ramkowania AX.25. Praca z jednoczesnym TX/RX i poprawność PTT na rzeczywistym sprzęcie wymagają oddzielnych prób.

## Budowa lokalna

Wymagane są Git, .NET 8 SDK, CMake, Ninja i LLVM-MinGW x64 UCRT. Skrypt korzysta z lokalnej kopii źródeł w `target/uprtnc-build/direwolf`. Przy pierwszej budowie pobiera tag 1.8.1 i sprawdza jego SHA.

```powershell
& .\apps\uprtnc\build-windows.ps1 -MingwBin 'C:\tools\llvm-mingw\bin'
```

Jeżeli CMake lub Ninja nie są w PATH, podaj ich ścieżki przez `-CMake` i `-Ninja`. Budowano z LLVM-MinGW 20261215, Clang 23.1.8 i Visual Studio CMake 3.31.6. Próba syntetyczna wymaga również Pythona i dostępnego urządzenia wyjściowego WinMM. Test blokuje TX i podaje PCM przez stdin.

```powershell
python apps/uprtnc/smoke.py target/uprtnc-build/mingw/src/direwolf.exe target/uprtnc-build/mingw/src/gen_packets.exe
```

W lokalnej próbie Windows x64 panel uruchomił się i zamknął z kodem 0. Test PCM 48 kHz zaliczył Bell 202 oraz obie pary Bell 103 na portach KISS 0, 7 i 15. Sprawdził identyczne bajty z `C0` i `DB`, odrzucenie złego FCS oraz dekodowanie WAV z tego samego generatora TX, który kompiluje backend. Osobna próba na wirtualnym kablu WinMM potwierdziła połączenie KISS w trybie RX i poprawne zamknięcie backendu przez potok. Testy wykonano bez radia i bez emisji RF.

## Źródła i licencje

Panel UPRtnc jest kodem SP5ME na GPL-3.0-only. Działa jako osobny proces obok Dire Wolf Johna Langnera WB2OSZ. Tymczasowo wykorzystuje cały wykonywalny backend w wariancie B z [propozycji ADR](../../docs/decisions/UPRTNC-AFSK.md). Konfiguracja uruchamia single-channel TNC z KISS na loopback i wyłączonym AGW oraz DNS-SD. IGate, digipeater i beacony nie są konfigurowane. Decyzja o docelowym wydzieleniu DSP pozostaje otwarta.

Źródło backendu to Dire Wolf 1.8.1 (`a231971a652bfb574a4bae9a5d875fbce53d2267`). `direwolf.patch` przenosi poprawkę parsera KISS z `694c95485b21c1c22bc4682703771dec4d7a374b` oraz dodaje nasłuch lokalny, mapowanie portu, blokadę TX, pary TX Bell 103 i zamykanie procesu po zamknięciu potoku sterującego. Budowa dołącza oryginalne źródła, patch, GPL upstream i noty zależności w podkatalogu `direwolf`. Zachowano noty autorów i warunki każdego z komponentów. [Dire Wolf 1.8.1](https://github.com/wb2osz/direwolf/releases/tag/1.8.1) · [Poprawka upstream](https://github.com/wb2osz/direwolf/commit/694c95485b21c1c22bc4682703771dec4d7a374b)
