# Modernizacja Station i Terminala

[PR #5](https://github.com/SP5ME/Ultimate-Packet-Radio/pull/5) zawiera prace #3 i #4 wraz z 01d3213. Obie aplikacje korzystają z upr-runtime, upr-engine i upr-tnc. Station włącza usługi sieciowe, Terminal buduje własny runtime bez funkcji station. Wróciły panele poprzedników, historia sesji w pamięci, MHeard, YAPP, MailBox, digipeater, trasy, beacon, automatyka, statystyki i konfiguracja. Instalatory i usługi opisano w [instrukcji](MANUAL-TESTS.md).

W porównaniu z poprzednikami pominięto aktualizator skierowany do starych wydań. Brakuje odbioru pełnej lokalizacji, parytetu funkcji i wyglądu, testów sprzętowych, integracji z rzeczywistym brokerem i botem, podpisów instalatorów i kwalifikacji długotrwałej na SBC. Testy nie certyfikują zgodności TAPR.

[Uruchamianie i zakres migracji](MANUAL-TESTS.md) · [Pakiety Actions](BUILD-RELEASE.md) · [Weryfikacja](TESTING.md). Pełna zgodność protokołów i równoważność produktów pozostają niepotwierdzone.

## Etap 2 — silnik AX.25

PR #2 scalony w bd7417f. Na gałęzi feature/ax25-link-engine powstały sesje C4, XID C5 i segmentacja C6. Uruchom `cargo run --locked -p upr-engine --example virtual_session` w korzeniu repozytorium. [API i ograniczenia](API.md), [wyniki](TESTING.md), [COMP](PROTOCOL-COMPLIANCE.md), [pomiary](RESOURCE-REQUIREMENTS.md). GPL-3.0-only, bez nowych zależności.

Następny krok po przeglądzie — rozszerzyć próby interoperacyjności o XID, SREJ i C6 z niezależnym partnerem. Transporty fizyczne i aplikacje pozostają poza tym etapem. VERIFY-001 pozostaje otwarte.

## Fundamenty A–D

Po raporcie D SP5ME zatwierdził kierunki DEC-001, 002, 003 (B), 004, 006, 009, 010, 011 i 012. DEC-005, 007 i 008 odroczono. Szczegóły i dowody pozostają otwarte według [rejestru](REGISTER.md). Nie przejmować fragmentów o niepotwierdzonym pochodzeniu.

- A. Potwierdzono dostęp do S i T, wspólne pochodzenie oraz duplikację 16 modułów src. [Inwentaryzacja](LEGACY-AUDIT.md).
- B. [Próby](AX25-AUDIT.md) ujawniły m.in. naruszenie limitu N1 po przychodzącym XID i zamknięcie sesji przy odpowiadającym partnerze RNR. 231 wykonań testów Rust poprzedników przeszło. [Zakres i ograniczenia](TESTING.md).
- C. Zapisano wymagania, propozycje, rejestr i kolejność prac. [Raport](REPORT.md).
- D. Pozyskano V, J, R i K z repozytorium źródłowego GitHub Pages. [Analiza](STANDARDS.md), [profil](AX25-PROFILE.md), [próby na S i T](TEST-VECTORS.md) i [warianty](ENGINE-OPTIONS.md). Potwierdzono przenikanie N1 między interfejsami. Uzupełniono [lokalizację](LOCALIZATION.md) i [kryteria lekkiej architektury](RESOURCE-REQUIREMENTS.md).

Nie zmieniono głównego README. Propozycja na przyszłość po akceptacji SP5ME obejmuje równoległy odnośnik w części polskiej i angielskiej do indeksu dokumentacji nowej generacji oraz wyraźne oznaczenie istniejących wydań jako poprzedniej generacji.
