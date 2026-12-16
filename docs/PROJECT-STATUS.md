# Zadanie 1 — przegląd implementacji

PR #1 scalony. Na bazie main d011980 powstała gałąź feature/engine-foundation i [PR #2](https://github.com/SP5ME/Ultimate-Packet-Radio/pull/2). SP5ME zatwierdził implementację zadania 1 i [GPL-3.0-only dla własnego kodu](LICENSING.md). Kod i testy napisano od podstaw.

Uruchom z korzenia repozytorium `cargo run --locked -p upr-engine --example virtual_link`. Przykład sprawdza oba kierunki łącza w pamięci. [Testy](TESTING.md) obejmują nowy synchroniczny odbiór KISS. Przed sesjami uwzględnić [kontekst błędów i limity AX.25](API.md). [Pomiary](RESOURCE-REQUIREMENTS.md) dotyczą tylko hosta Linux. [Granice obsługi](PROTOCOL-COMPLIANCE.md) pozostają istotne przy ocenie zgodności.

## Fundamenty A–D

Po raporcie D SP5ME zatwierdził kierunki DEC-001, 002, 003 (B), 004, 006, 009, 010, 011 i 012. DEC-005, 007 i 008 odroczono. Szczegóły i dowody pozostają otwarte według [rejestru](REGISTER.md). Nie przejmować fragmentów o niepotwierdzonym pochodzeniu.

- A. Potwierdzono dostęp do S i T, wspólne pochodzenie oraz duplikację 16 modułów src. [Inwentaryzacja](LEGACY-AUDIT.md).
- B. [Próby](AX25-AUDIT.md) ujawniły m.in. naruszenie limitu N1 po przychodzącym XID i zamknięcie sesji przy odpowiadającym partnerze RNR. 231 wykonań testów Rust poprzedników przeszło. [Zakres i ograniczenia](TESTING.md).
- C. Zapisano wymagania, propozycje, rejestr i kolejność prac. [Raport](REPORT.md).
- D. Pozyskano V, J, R i K z repozytorium źródłowego GitHub Pages. [Analiza](STANDARDS.md), [profil](AX25-PROFILE.md), [próby na S i T](TEST-VECTORS.md) i [warianty](ENGINE-OPTIONS.md). Potwierdzono przenikanie N1 między interfejsami. Uzupełniono [lokalizację](LOCALIZATION.md) i [kryteria lekkiej architektury](RESOURCE-REQUIREMENTS.md).

Następna sesja powinna przeczytać [reguły](../AGENTS.md), [decyzje](decisions/README.md) i [wyniki zadania 1](TESTING.md). Po przeglądzie i osobnym zleceniu kolejny krok to maszyny stanów z kontrolowanym czasem według [mapy rozwoju](ROADMAP.md). VERIFY-001 ogranicza deklaracje zgodności. Nie blokuje samodzielnej pracy nad jednoznacznymi wektorami kodeków. Nie zakładać obecności sprzętu ani katalogów tymczasowych. [Wersje i źródła](REFERENCES.md).

Nie zmieniono głównego README. Propozycja na przyszłość po akceptacji SP5ME obejmuje równoległy odnośnik w części polskiej i angielskiej do indeksu dokumentacji nowej generacji oraz wyraźne oznaczenie istniejących wydań jako poprzedniej generacji.
