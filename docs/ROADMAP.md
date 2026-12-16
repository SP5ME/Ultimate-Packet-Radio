# Kolejność rozwoju do zatwierdzenia

1. **Fundamenty A–D.** Zachować wersje, porównanie źródeł, wyniki i ograniczenia. Zamknąć braki normatywne VERIFY-001. Uzgodnić interpretacje DEC-003 i zakres produktów DEC-011, potwierdzić licencje przed importem.
2. **Przegląd architektury.** Właściciel rozstrzyga najpierw DEC-001, 002, 004 i 006. Rozdzielić decyzje możliwe na podstawie analizy od tych, które wymagają późniejszych pomiarów.
3. **Po odrębnym zleceniu implementacji.** Przygotować minimalny workspace i kontrole PR. Zbudować wektory zgodności i model czasu, następnie kodeki i jawne przejścia AX.25. Każda migracja wymaga dowodu z audytu i testu pochodzenia.
4. **Transporty.** Wirtualne TNC, TCP i Serial/USB, odtwarzanie utraty i przepełnienia. Następnie porównanie bibliotek BLE, wybór DEC-005, testy profili i Ferrite. Sprawdzać współpracę z niezależnym stosem od pierwszej działającej sesji.
5. **Engine i usługi.** Integracja wielu interfejsów, polityki sesji, MailBox, MHeard, YAPP i automatyki zgodnie z zatwierdzonym zakresem. Powtórzyć COMP, sprawdzić dane i koszt na SBC.
6. **Station, następnie Terminal.** Potwierdzić bezpieczeństwo, konfigurację i retencję przed uruchomieniem usługi. Wybrać GUI po próbach. Każdy produkt budować niezależnie.
7. **Kwalifikacja wydań.** Macierze urządzeń, systemów i interoperacyjności, testy długotrwałe, instalacja oraz powrót do poprzedniej wersji. Pakowanie i publikacja dopiero po odrębnej zgodzie właściciela.

Etap D dostarczył [porównanie rewizji](STANDARDS.md), [wektory](TEST-VECTORS.md) i [kolejność wdrażania](AX25-PROFILE.md). Następny krok to przegląd przez SP5ME, zwłaszcza sposobu pogodzenia XID przed połączeniem i po UA, sygnalizacji segmentacji, polityki wielu dróg oraz wyboru [wariantu silnika](ENGINE-OPTIONS.md). Weryfikacja formalnego statusu R i pozostałych errat pozostaje otwarta. Bez automatycznego rozpoczęcia implementacji.
