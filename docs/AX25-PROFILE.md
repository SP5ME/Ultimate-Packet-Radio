# Docelowy profil UPR Engine

Właściciel wymaga obsługi obu wersji i wszystkich niżej wymienionych mechanizmów w docelowym Engine. Obowiązek dostarczenia możliwości nie oznacza używania jej w każdej sesji. Zasady rozróżniają wymagania projektu od wymagań konkretnej wersji. [Podstawa](STANDARDS.md) · [Ocena poprzedników](PROTOCOL-COMPLIANCE.md).

| ID | Obowiązkowe dla UPR | Warunek aktywacji lub opcja |
|---|---|---|
| REQ-AX25-01 | AX.25 v2.0 i v2.2, adresy i ścieżki, C/R, H, EA, P/F, I/S/U, PID | Długość sterowania I/S według danego łącza. U zawsze z jednym oktetem sterowania. TX zgodny z limitem trasy wybranej rewizji, monitor oznacza odchylenia. |
| REQ-AX25-02 | UI bez połączenia i transmisja połączeniowa. SABM modulo 8, SABME modulo 128, UA, DM, DISC, reset, reakcje na błędy i TEST dla v2.2 | V używa SABM, bez jednostronnego SABME. Modulo 8 samo nie dowodzi v2.0. FRMR według wersji. UI bez okna I i retransmisji warstwy łącza. |
| REQ-AX25-03 | XID, obsługa parametrów, odmowy i braku odpowiedzi | V bez wymogu XID. Dla v2.2 ustalić kolejność w DEC-003. N1 i k to kierunkowe granice odbiorcy. T1 i liczba prób według większej uzgodnionej wartości. Nie stosować nowych limitów do innego łącza. |
| REQ-AX25-04 | V(S), V(A), V(R), walidacja N(R), RR, RNR, REJ i SREJ | REJ dla V. Selektywne powtórzenie przy wspólnej możliwości, bufor luk ograniczony k. Wariant wieloramkowy osobno do decyzji. Nie potwierdzać danych przez SREJ F=0. |
| REQ-AX25-05 | Rozdzielone logicznie stany C4, C5, C6. T1, T3, N2, TM201 dla negocjacji i TR210 dla składania | T2 opcjonalny. T1 dla oczekiwania na odpowiedź, T3 dla bezczynności. N2 jest limitem prób. Czasy dostępu do medium zweryfikować per TNC. |
| REQ-AX25-06 | Podział i składanie jednostek danych dla I oraz UI, licznik pozostałych segmentów i PID 08 | Wyłącznie dla zgodnych końców v2.2 i potwierdzonego profilu. Dla UI nie wnioskować o obsłudze z obcej sesji. Przy błędzie przerwać składanie, zwolnić pamięć i zgłosić błąd. |
| REQ-CORE-02 | Wiele sesji i interfejsów TNC, niezależne limity, stany, kolejki, zegary i uzgodnienia | Proponowany klucz obejmuje interfejs, port, lokalny i zdalny znak z SSID. Rozróżniać ponowne użycie slotu. Polityka dwóch sesji tej samej pary na różnych drogach do rozstrzygnięcia. |

Opcjonalne dla profilu UPR pozostają T2, rozszerzenia producenta i wybór aktywnego trybu dupleksu stosownie do wspólnych możliwości. SREJ, XID i segmentacja nie mogą zniknąć z zakresu docelowego przy etapowaniu. Nie reklamować funkcji przed jej przetestowaniem.

## Propozycja kolejności

1. Ustalić wektory i jawne reguły V/J/R, zależność długości sterowania od kontekstu, zegar oraz granice pamięci. Od początku używać modelu wielu portów, pełnego zakresu numeracji i odrębnych stanów odzyskiwania.
2. Zweryfikować format adresów, kodeki, UI, P/F, TEST i błędy U. Próby na wirtualnych interfejsach z rozcięciami KISS.
3. Uruchomić V i podstawowy tryb v2.2 modulo 8, następnie okno większe od 1, RR/RNR/REJ, timeout i reset. Wymagać COMP-001/003/004/005.
4. Dodać SABME i pełne zawijanie modulo 128. Oddzielnie przetestować negocjacje C5 obu stron, XID przed i po UA, odmowę, timeout oraz kolejkę przy zmniejszeniu N1. Nie ogłaszać obsługi rozszerzeń przed walidacją.
5. Uzupełnić SREJ, składanie C6, osobne limity pamięci i timeouty strumieni I/UI. Zamknąć COMP-002/006. W każdym kroku testować dwa interfejsy i niezależnego partnera.
6. Skontrolować interoperacyjność, obciążenie i sprzęt. Deklaracja zgodności wymaga macierzy wyników dla konkretnej rewizji i konfiguracji. Obecnie brak podstaw do pełnej deklaracji.
