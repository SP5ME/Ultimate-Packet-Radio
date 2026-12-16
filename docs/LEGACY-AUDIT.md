# Inwentaryzacja i decyzje o ponownym użyciu

[Źródła](REFERENCES.md) · [porównanie modułów](SOURCE-MAP.md) · [silnik](AX25-AUDIT.md) · [testy](TESTING.md)

Oba projekty zawierają commit eb42f2e z usunięciem demo i bootstrapem Linux. W S 430e5d9 wydziela serwer, d833430 zmienia aktualizacje, 99365ae wymagania instalatora. W T po v0.1.3 zmiany dotyczą m.in. ioctl na macOS (4fe2845), tray (fb0dbcf), autostartu (5ba6dd9), ścieżki instalatora Windows (5c98e66) i pakowania (837d45a, 9e517ee). To źródła scenariuszy regresji. Nie potwierdzono stanu zgłoszeń GitHub Issues.

W src jest 16 identycznych plików Rust i 8 różnych o tych samych nazwach. Dodatkowo S ma main, update, mqtt i telegram. T ma host desktop. Oba główne manifesty nadal nazywają pakiet ultimatepr-station. T wyłącza autobins i buduje osobny pakiet desktop. Bez zmiany nazw nie przenosić ich wprost do workspace.

## Oceny proponowane

Ścieżki względem src, rozszerzenie .rs. S/T oznaczają zgodny zakres obu kopii. Klasyfikacja dotyczy koncepcji lub artefaktu wskazanego w wierszu, bez zgody na kopiowanie.

| Komponent i dowód | Kategoria | Uzasadnienie i warunek |
|---|---|---|
| S/T ax25 93–192, 260–410 | Refaktoryzować | Zachować wektory, oddzielić parsowanie od semantyki U i wersji. |
| S/T link 188–245, 525–1147 | Przeprojektować | COMP-001–006, niejawny stan odzyskiwania i kolizje kluczy sesji. Zachować możliwość podawania czasu. |
| S/T kiss 1–88 | Zachować po audycie | Strumieniowy kodek z limitem. Potrzebne oryginalne wymagania i wektory poleceń. |
| S/T transport 14–214, serial 10–67 | Refaktoryzować | TCP i Serial mają wspólną kolejkę. Oddzielić I/O i logikę ponawiania. Zweryfikować różnice macOS. |
| S station 794–988, 1010–1825 i 1835–1957 | Przeprojektować | Pętla obsługuje TNC, statystyki, logi, skrzynkę i powiadomienia. Dyspozytor poleceń i MQTT utrudniają test bez usług. |
| S/T digipeat 6–76, mheard 67–116 i 183–218 | Zachować po audycie | Testy H i ścieżek, identyfikacja interfejsu. Sprawdzić starzenie i powtórzenia. |
| S/T automation 219–361 i 391–500 | Refaktoryzować | Oddzielić odpowiedzi, wzorce wiadomości i beacon od zaawansowanego harmonogramu Station. |
| S/T mailbox 69–129, S station 925–935 | Refaktoryzować | Osobny znak i silnik skrzynki. Zachować separację stanów w jednym modelu sesji. |
| S/T yapp 26–170, transfers 57–153 | Zachować po audycie | Strumień i ochrona nazw mają test e2e S. Sprawdzić przerwania, kwoty i zgodność YAPP. |
| S/T history 14–121, storage 9–90 | Zachować po audycie | UTF-8 na granicach ramek, kopie i zapis atomowy. Sprawdzić brak miejsca oraz restart. |
| S/T statistics 40–214 | Refaktoryzować | Rozdzielić bieżące liczniki i opcjonalną historię serwera. Sama obecność pliku w T nie dowodzi aktywacji funkcji. |
| S config 88–237, web_config 61–211 i T odpowiedniki | Przeprojektować | Wspólne ustawienia radio, oddzielne opcje produktu i migrator. |
| S/T auth 21–118, 137–153 | Zastąpić | W S zastąpić własne haszowanie standardowym mechanizmem po ocenie kosztu na SBC. W T usunąć potrzebę serwerowych kont w projekcie. |
| S http 42–78, 424–517, json 1–30 | Przeprojektować | Własny parser i serializacja wymagają kontroli limitów i typów wejściowych. |
| S mqtt 27–86, telegram 55–215, station_events 6–77 | Refaktoryzować | Izolować dostawy komunikatów i tajne dane od zegara sesji. |
| T desktop/src/main.rs 286–313, T runtime 85 | Wymaga dalszej decyzji | Tauri uruchamia lokalny HTTP na porcie dynamicznym. Porównać IPC, dostępność oraz pakowanie. |
| S update 14–78, deploy, T desktop/installer-hooks.nsh | Zachować po audycie | Testy migracji i pakietów warte zachowania. Potrzebne potwierdzenie autentyczności artefaktów. |
| S/T i18n 8–74, 162–195, languages, web/lang | Zachować | Katalogi PL/EN i testy podstawiania. Sprawdzić kompletność kluczy obu warstw. |
| S/T web, logo, ikony | Zachować po audycie | Tożsamość i słownictwo zachować, prawa i dostępność zweryfikować przed użyciem. |
| S/T tests/link.rs i tests/automation.rs | Zachować po audycie | Identyczne pliki. Porównać oczekiwania z A przed deduplikacją. |
| S/T .github/workflows | Refaktoryzować | Zachować testy granic produktu i rozdzielenie uprawnień, zmienić macierz oraz przypięcie narzędzi. |
| S config 481–483, 892–900 | Pozostawić poza zakresem | Historyczne klucze WL2K są ignorowane. Ich obecność nie stanowi wymagania implementacji Winlink. |

Dodatkowe funkcje do rozstrzygnięcia w DEC-011 obejmują autostart, tray, dźwięki zdarzeń, aktualizacje z panelu i import starszych kluczy. Decyzje o zachowaniu funkcji należą do SP5ME.
