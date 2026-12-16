# Raport inicjalizacji UPR dla SP5ME

## A. Stan i inwentaryzacja

G na main 25e24f1 zawierał wyłącznie dwujęzyczny README. Na oddzielnej gałęzi dodano AGENTS.md i dokumenty wyszczególnione w [indeksie](README.md). Główny README i repozytoria źródłowe pozostały bez zmian. Nie dodano aplikacji, zależności ani workflow. Nie opublikowano wydania i nie scalono zmian.

Uzyskano dostęp do S v0.1.3 i T v0.1.4. [Wersje i historia](REFERENCES.md) oraz [inwentarz](SOURCE-MAP.md) pokazują 16 identycznych plików src, osiem różniących się odpowiedników oraz dwa identyczne pliki testów integracyjnych. Wspólna historia wyjaśnia pozostałości nazw Station w Terminalu. [Klasyfikacja](LEGACY-AUDIT.md) zaleca zachować doświadczenia z testów, katalogów językowych i ograniczonych buforów. Przeprojektowania wymagają stan łącza, granice pętli aplikacji, autoryzacja i migracja konfiguracji.

## B. Audyt i weryfikacja

Największe ryzyko protokołu to przekroczenie limitu odbiorcy po komendzie XID. Przy limicie 64 B zaobserwowano 128 B. Kolizja SABM i DISC dała UA zamiast DM. Po poprawnych odpowiedziach RNR utracono sesję. Silnik akceptuje dodatkową treść SABM/DISC, nie odpowiadał na TEST w badanej sesji i nie składał danych PID 08. Ograniczenia k=1 i natychmiastowe ACK same w sobie nie dowodzą niezgodności. [Dowody](AX25-AUDIT.md) i [macierz](PROTOCOL-COMPLIANCE.md) rozróżniają błędy, ograniczenia i niewykonane próby.

Przeszło 117 testów Rust S i 114 T, 10 skryptów JS, osiem kontroli pakowania na danych testowych, dwa przeglądy publikacji oraz lokalny e2e Station. [Wyniki](TESTING.md) nie obejmują GUI, walidacji gotowej paczki testera, instalacji, wykonania Actions ani interoperacyjności sprzętowej. Analizowano kopię TAPR z lipca 1998. Bez dostępu do serwerów źródłowych nie potwierdzono errat, pełnego v2.0 ani pierwotnego KISS. Brak podstaw do deklaracji pełnej zgodności.

Publiczne źródła Ferrite i APRSBox Lite uzasadniają eksperyment z profilem FFE0/FFE1. Nie udowodniono działania sesji połączeniowej przez RT-950 Pro. [BLE](BLE.md) porównuje dwie biblioteki i opisuje model wielu profili. [Platformy](PLATFORMS.md) i [SBC](RESOURCE-REQUIREMENTS.md) opisują próby potrzebne przed wyborem minimów. [Bezpieczeństwo](SECURITY.md) obejmuje dostęp, nieufne dane, aktualizacje i awarie. [Licencje](LICENSING.md) obejmują trzy grafy Cargo. Pochodzenie wszystkich zasobów i licencja G pozostają otwarte.

## C. Propozycja i przekazanie

[Monorepo](ARCHITECTURE.md) z jednym Engine Rust i niezależnymi aplikacjami ma ograniczyć powielanie kodu. [GitHub Actions](BUILD-RELEASE.md) powinny sprawdzać oba produkty po zmianie silnika, wydawać je oddzielnie i ograniczać zapis do zatwierdzonego zadania. Nie wybrano GUI, biblioteki BLE ani licencji.

Do zatwierdzenia przez właściciela pozostają [DEC-001–012 i LIC-001](REGISTER.md). Najpierw ustalić normatywny profil v1 i granice funkcji, później strukturę, koszty, integracje i wydania. [Kolejne zadanie](ROADMAP.md) obejmuje domknięcie źródeł i opis niezależnych wektorów regresyjnych przed implementacją.
