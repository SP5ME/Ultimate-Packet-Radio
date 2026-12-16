# Stan na koniec inicjalizacji

Gałąź docs/next-generation-foundations, baza G 25e24f1. Właściciel SP5ME zlecił wykonanie etapów A–C. Wyniki ograniczają się do [wskazanych wersji](REFERENCES.md). Nie powstała implementacja nowej generacji, żaden ADR nie otrzymał statusu przyjętego.

- A. Potwierdzono dostęp do S i T, wspólne pochodzenie oraz duplikację 16 modułów src. [Inwentaryzacja](LEGACY-AUDIT.md).
- B. [Próby](AX25-AUDIT.md) ujawniły m.in. naruszenie limitu N1 po przychodzącym XID i zamknięcie sesji przy odpowiadającym partnerze RNR. 231 wykonań testów Rust poprzedników przeszło. [Zakres i ograniczenia](TESTING.md).
- C. Zapisano wymagania, propozycje, rejestr i kolejność prac. [Raport](REPORT.md).

Następna sesja powinna przeczytać [reguły](../AGENTS.md), [indeks](README.md), [rejestr](REGISTER.md) i [ADR](decisions/README.md). Rozpocząć od VERIFY-001 i DEC-003. Nie zakładać obecności katalogów tymczasowych, lokalnego Rust ani sprzętu. Odtworzenie źródeł według REFERENCES. Do zamknięcia weryfikacji potrzebne są oryginalne materiały lub dostęp do serwerów TAPR i AX25.net. W bieżącej sesji serwery zwracały 403.

Nie zmieniono głównego README. Propozycja na przyszłość po akceptacji SP5ME obejmuje równoległy odnośnik w części polskiej i angielskiej do indeksu dokumentacji nowej generacji oraz wyraźne oznaczenie istniejących wydań jako poprzedniej generacji.
