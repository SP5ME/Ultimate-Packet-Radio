# Rozwój UPR i migracja aplikacji

**Stan migracji.** Kroki 1 i 2 mają działającą ścieżkę KISS TCP między dwoma procesami. Krok 3 obejmuje obecnie MHeard i beacon w panelu oraz część mechanizmów pozostałych usług w bibliotece. Do odbioru pozostają [braki funkcjonalne i sprzęt](MANUAL-TESTS.md). Pakiety Actions służą wyłącznie testom właściciela.

1. **Zakończono dokumentację A–D.** SP5ME zatwierdził [kierunki](REGISTER.md), w tym wariant B. Weryfikować prawa przed każdym importem i prowadzić VERIFY-001 równolegle z jednoznacznymi elementami protokołów.
2. **[Pierwsze zadanie programistyczne](FIRST-TASK.md).** Scalone w PR #2. Workspace, GitHub Actions, kodeki, niezależne wektory i działający przykład wirtualnego łącza.
3. **Maszyny stanów.** Etap 2 wdraża [profil AX.25](AX25-PROFILE.md) z kontrolowanym czasem. [Zakres prób](TESTING.md) ogranicza deklaracje zgodności.

## Priorytet SP5ME — działające Station i Terminal na wspólnym Engine

Właściciel potwierdził, że obie poprzednie aplikacje działały w praktyce i były na etapie końcowych poprawek. Ich funkcje i ergonomia są punktem odniesienia przy odbiorze migracji. Zachowujemy [podział funkcji produktów](PRODUCTS.md) i możliwość niezależnej budowy.

1. **Wspólna droga do pierwszej sesji.** Zgodnie z [audytem](LEGACY-AUDIT.md) zaadaptować transporty TCP i Serial/USB, rozdzielając operacje I/O od ponawiania połączeń. Podłączyć je do [API Engine](API.md) raz dla obu produktów. Sprawdzić utratę transportu, przepełnienie, ponowne połączenie i COMP-001–006.
2. **Wczesne uruchomienie obu aplikacji.** Po udostępnieniu pierwszego transportu równolegle podłączać panel WWW Station i lokalny interfejs Terminala. W obu sprawdzić konfigurację TNC, nawiązanie sesji, dwukierunkową wymianę danych i rozłączenie. Porównać przebieg pracy operatora z poprzednikami. Zachować wymagania bezpieczeństwa Station i lokalny charakter Terminala.
3. **Przywracanie pełnego zakresu.** Adaptować wspólne usługi radiowe, w tym MHeard, MailBox, YAPP, digipeater i podstawową automatykę. MQTT, Telegram i zaawansowaną automatykę pozostawić w Station. Wykorzystać sprawdzone elementy interfejsów, grafiki, tłumaczenia i instalatory. Równolegle kontynuować obowiązkowe BLE, DEC-005, testy profili i Ferrite. Wybór GUI pozostaje w DEC-008.
4. **Odbiór migracji.** Dla każdego komponentu sprawdzić poprawność, pochodzenie i [zgodność licencyjną](LICENSING.md). Wykorzystać zweryfikowane testy poprzedników. Zapisywać faktycznie przeniesione funkcje, wyniki, różnice i uzasadnienie ewentualnego zastąpienia kodu. Sprawdzić instalację, aktualizację, retencję danych, stabilność i zasoby Station na SBC.
5. **Kwalifikacja wydań.** Macierze urządzeń, systemów i interoperacyjności, testy długotrwałe, instalacja oraz powrót do poprzedniej wersji. Pakowanie i publikacja dopiero po odrębnej zgodzie właściciela.
