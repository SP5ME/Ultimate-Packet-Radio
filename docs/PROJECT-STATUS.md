# Fundamenty A–D zaakceptowane przez SP5ME

**Faza dokumentacyjna zakończona.** Następne odrębne zlecenie ma prowadzić bezpośrednio do [pierwszego działającego kodu](FIRST-TASK.md). PR #1 pozostaje otwarty. Zakres zmian ograniczono do dokumentacji. Baza G 25e24f1, gałąź docs/next-generation-foundations.

Po raporcie D SP5ME zatwierdził kierunki DEC-001, 002, 003 (B), 004, 006, 009, 010, 011 i 012. DEC-005, 007 i 008 odroczono. Szczegóły i dowody pozostają otwarte według [rejestru](REGISTER.md). [Apache-2.0](LICENSING.md) wymaga osobnego zatwierdzenia. Nie przejmować fragmentów o niepotwierdzonym pochodzeniu.

- A. Potwierdzono dostęp do S i T, wspólne pochodzenie oraz duplikację 16 modułów src. [Inwentaryzacja](LEGACY-AUDIT.md).
- B. [Próby](AX25-AUDIT.md) ujawniły m.in. naruszenie limitu N1 po przychodzącym XID i zamknięcie sesji przy odpowiadającym partnerze RNR. 231 wykonań testów Rust poprzedników przeszło. [Zakres i ograniczenia](TESTING.md).
- C. Zapisano wymagania, propozycje, rejestr i kolejność prac. [Raport](REPORT.md).
- D. Pozyskano V, J, R i K z repozytorium źródłowego GitHub Pages. [Analiza](STANDARDS.md), [profil](AX25-PROFILE.md), [próby na S i T](TEST-VECTORS.md) i [warianty](ENGINE-OPTIONS.md). Potwierdzono przenikanie N1 między interfejsami. Uzupełniono [lokalizację](LOCALIZATION.md) i [kryteria lekkiej architektury](RESOURCE-REQUIREMENTS.md).

Następna sesja powinna przeczytać [reguły](../AGENTS.md), [decyzje](decisions/README.md) i [zadanie 1](FIRST-TASK.md). VERIFY-001 ogranicza deklaracje zgodności. Nie blokuje samodzielnej pracy nad jednoznacznymi wektorami kodeków. Nie zakładać obecności sprzętu ani katalogów tymczasowych. [Wersje i źródła](REFERENCES.md).

Nie zmieniono głównego README. Propozycja na przyszłość po akceptacji SP5ME obejmuje równoległy odnośnik w części polskiej i angielskiej do indeksu dokumentacji nowej generacji oraz wyraźne oznaczenie istniejących wydań jako poprzedniej generacji.
