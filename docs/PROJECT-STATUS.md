# Stan po etapie D — do przeglądu SP5ME

Gałąź docs/next-generation-foundations, baza G 25e24f1. Właściciel SP5ME zlecił wykonanie etapów A–D. Wyniki ograniczają się do [wskazanych wersji](REFERENCES.md). Nie powstała implementacja nowej generacji, żaden ADR nie otrzymał statusu przyjętego.

- A. Potwierdzono dostęp do S i T, wspólne pochodzenie oraz duplikację 16 modułów src. [Inwentaryzacja](LEGACY-AUDIT.md).
- B. [Próby](AX25-AUDIT.md) ujawniły m.in. naruszenie limitu N1 po przychodzącym XID i zamknięcie sesji przy odpowiadającym partnerze RNR. 231 wykonań testów Rust poprzedników przeszło. [Zakres i ograniczenia](TESTING.md).
- C. Zapisano wymagania, propozycje, rejestr i kolejność prac. [Raport](REPORT.md).
- D. Pozyskano V, J, R i K z repozytorium źródłowego GitHub Pages. [Analiza](STANDARDS.md), [profil](AX25-PROFILE.md), [próby na S i T](TEST-VECTORS.md) i [warianty](ENGINE-OPTIONS.md). Potwierdzono przenikanie N1 między interfejsami. Uzupełniono [lokalizację](LOCALIZATION.md) i [kryteria lekkiej architektury](RESOURCE-REQUIREMENTS.md).

Następna sesja powinna przeczytać [reguły](../AGENTS.md), [indeks](README.md), [rejestr](REGISTER.md) i [12 propozycji ADR](decisions/README.md). Najpierw przegląd SP5ME. Rozstrzygnąć VERIFY-001 i DEC-003, w tym moment XID oraz sygnalizację C6. Brak potwierdzenia aktualności errat, wyników sprzętowych i pełnej zgodności. Nie zakładać obecności katalogów tymczasowych ani lokalnego Rust. Wersje według REFERENCES. Nie wdrażać bez odrębnego zlecenia.

Nie zmieniono głównego README. Propozycja na przyszłość po akceptacji SP5ME obejmuje równoległy odnośnik w części polskiej i angielskiej do indeksu dokumentacji nowej generacji oraz wyraźne oznaczenie istniejących wydań jako poprzedniej generacji.
