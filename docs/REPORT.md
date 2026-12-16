# Raport inicjalizacji UPR dla SP5ME

> **Po raporcie D SP5ME zaakceptował fundamenty.** Historyczne rekomendacje poniżej uzupełniają [decyzje właściciela](REGISTER.md). Faza dokumentacyjna zamknięta. Następne jest [zadanie 1](FIRST-TASK.md).

> Wyniki A–C są historyczne. [Etap D](STANDARDS.md) uzupełnia źródła, a powtórzone [wektory](TEST-VECTORS.md) korygują ocenę kolizji. Aktualne wnioski poniżej w sekcji D.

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

## D. Rewizje, wymagania i powtórzenie prób

Z archiwum źródłowego erikarn.github.io odczytano skan ARRL v2.0, dwa wydania v2.2 i artykuł autorów KISS. [Metryki i zmiany](STANDARDS.md) obejmują wersje, identyfikatory źródeł, korekty SDL, adresowanie, negocjację, SREJ i segmentację. Bezpośrednie adresy OARC, TARPN i Pages zwracały 403. Nie potwierdzono formalnego statusu rewizji 2017 względem TAPR, najnowszych errat ani zgodności bajtowej z TARPN.

[Próby COMP](TEST-VECTORS.md) dały identyczne ślady na S i T. Dla R C4.2 po DISC w Awaiting Connection należy odpowiedzieć DM i pozostać w stanie 1. Stary silnik wysłał UA i zwolnił slot. W XID limit 64 B działa przed SABM, także błędnie na innym interfejsie. Po UA silnik odpowiedział na XID, lecz nadal wysłał 128 B. R §6.3.2 i C5.3 rozchodzą się co do momentu negocjacji. Odtworzono utratę sesji mimo RNR, przyjęcie nielegalnej treści U i brak echa TEST. Dwa segmenty I w modulo 128 nie dotarły do odbiorcy jako jednostka. Brak potwierdzenia aktywacji segmentacji przez obu partnerów. Wektor KISS z portem 12 przeszedł.

[Profil](AX25-PROFILE.md) utrzymuje pełny cel projektu przy etapowym wdrażaniu. [Porównanie](ENGINE-OPTIONS.md) wskazuje B jako kandydata do oceny, bez ostatecznego wyboru. Uzupełniono [lokalizację](LOCALIZATION.md), wymagania lekkości i acyklicznych modułów oraz [zestawienie 12 decyzji](decisions/README.md). Kontrola wymagań znajduje się w [REQUIREMENTS](REQUIREMENTS.md).

Otwarte pozostają interpretacje VERIFY-001, kwalifikacja sprzętowa, interoperacyjność, licencje oraz budżety zasobów. Brak testów nowych produktów i kontroli tłumaczeń uruchomionej w Actions. Etap D nie wdraża silnika ani workflow. SP5ME otrzymuje materiał do przeglądu bez zatwierdzenia ADR i bez scalenia.
