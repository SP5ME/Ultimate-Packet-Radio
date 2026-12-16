# Bezpieczeństwo i niezawodność

Analiza granic zaufania i wymagań obronnych. Nie stanowi audytu penetracyjnego ani certyfikacji.

| Granica | Ryzyko | Wymaganie i dowód docelowy |
|---|---|---|
| Radio, TNC, sieć | Złe długości, niepoprawne pola U, nadmiar danych | Walidacja przed zmianą stanu, ograniczenie pracy na cykl, test błędnych i niepełnych ramek, izolacja jednej drogi |
| Działania automatyczne | Transmisja z niepełną konfiguracją | Blokada TX także po błędzie migracji, brak powłoki w komendach radiowych, test zerowej liczby niedozwolonych operacji |
| YAPP, MailBox | Zapis poza katalogiem, utrata danych | Weryfikacja nazwy i celu, kontrola dowiązań i kwot, plik tymczasowy, brak publikacji niepełnego odbioru. S/T transfers.rs L57–80, E2E S potwierdza tylko wybrane przypadki |
| WWW Station | Operacja bez uprawnień, ujawnienie treści | Autoryzacja po stronie serwera, kontrola origin, sesji i zakresu operacji, bezpieczna inicjalizacja konta, ochrona kanału poza hostem. S tests/runtime.rs L49 i 139 |
| Terminal | Nieuprawniony lokalny klient | Preferować ograniczone IPC. Jeśli loopback, weryfikować nadawcę i dostęp per uruchomienie. Brak nasłuchu publicznego. Test obcego klienta |
| Sekrety i logi | Utrata poufności | Minimalne prawa do plików lub magazyn OS, rotacja, brak sekretów w Git, logach i migawkach. Oddzielić monitor operatora od logu technicznego |
| Aktualizacje | Podmiana lub zły produkt | Zweryfikować pochodzenie, sumę, architekturę, kompletność i możliwość cofnięcia. Sama suma z tego samego kanału nie poświadcza autora |
| Zamknięcie i awaria | Pozostawienie zasobów, ponowny TX | Zatrzymać przyjmowanie poleceń, zamknąć sesje w ograniczonym czasie, zapisać stan, zwolnić port. Nie odtwarzać niepotwierdzonych działań po restarcie |

S/T auth.rs L137–153 implementuje własną iterację SHA-256. Wymaga oceny migracji do utrzymywanej funkcji haszowania haseł, wraz z pomiarami SBC. S runtime.rs L45 opisuje początkowe dane logowania. Zamiast dziedziczenia wspólnego hasła zaprojektować indywidualne ustanowienie dostępu. S station.rs L887–900 zapisuje treść odbioru w monitorze. Uzgodnić retencję i ograniczenia eksportu. DEC-012 i RISK-003.
