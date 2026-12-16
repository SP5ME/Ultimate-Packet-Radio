# Architektura proponowana

Wymagany jeden Engine Rust. Proponowane granice logiczne poniżej nie oznaczają osobnych bibliotek. [Decyzje](decisions/README.md) pozostają otwarte.

```text
Station (WWW, konta, reguły, MQTT, Telegram)    Terminal (lokalne IPC, pulpit)
                  |                                      |
           instancja Engine                       instancja Engine
                  |                                      |
         ten sam kod poleceń, zdarzeń i stanu w obu produktach
                  |
         usługi radiowe i sesje AX.25
                  |
         kodek KISS na strumień
                  |
         TCP | Serial/USB | BLE | wirtualny TNC
```

## Własność danych i kierunek zależności

Adapter produktu autoryzuje polecenie i przekazuje je do silnika. Engine wybiera sesję i czas, AX.25 zwraca skutki przejścia, KISS koduje bajty, transport zgłasza postęp lub utratę. W przeciwnym kierunku rozdzielić ramki według interfejsu i portu przed ustaleniem trybu sesji. Niezależny monitor nie może opóźniać potwierdzeń. Przepełnienie sygnalizować jawnie. Awaria zewnętrznej integracji nie zatrzymuje czasu protokołu.

- AX.25 odpowiada za ramki, sekwencje i przejścia. Nie zna adapterów systemowych, plików ani UI.
- KISS odpowiada za ramkowanie, typ i port. Transport odpowiada za cykl życia strumienia i limity zapisu.
- Engine wiąże interfejsy, sesje, zegary, usługi i zdarzenia. MailBox z innym znakiem ma odrębny kontekst logiczny.
- Aplikacje posiadają konfigurację, trwałość i integracje systemowe. Station nie zależy od hosta pulpitu. Terminal nie buduje serwerowych kont, MQTT, Telegram ani zdalnego panelu.

## Monorepo po zatwierdzeniu

Cargo Workspace z crates/upr-engine i apps/upr-station oraz apps/upr-terminal. Początkowo ax25, kiss i transport jako moduły. Osobne upr-ax25, upr-kiss lub upr-transport uzasadnia niezależny konsument, odmienna macierz zależności albo testowanie bez reszty silnika. Funkcje Cargo tylko dla niezależnych możliwości, bez polegania na ukrywaniu UI. Porównać grafy osobnych kompilacji i łącznej budowy workspace.

Katalogi ui/shared, ui/station, ui/terminal, assets, tests, deploy, scripts i .github/workflows dodawać wraz z pierwszym rzeczywistym zastosowaniem. Wspólne mogą być symbole, lokalizacja i modele widoków. Nie ustanawia się publicznego ABI ani frameworka wtyczek. Budowa i aktualizacja jednej aplikacji nie wymaga instalacji drugiej.
