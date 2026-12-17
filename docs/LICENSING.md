# Licencje i pochodzenie

## LIC-001 — zmiana zatwierdzona przez SP5ME 2026-12-16 w PR #2

Własny kod nowej generacji UPR w głównym repozytorium podlega [GNU General Public License, Version 3](../LICENSE), wyłącznie wersji 3 (SPDX `GPL-3.0-only`). Obejmuje to Engine, przyszłe Station i Terminal, kolejne komponenty, testy, przykłady i skrypty. Przykładowa formuła w dodatku do tekstu GPL nie rozszerza decyzji na późniejsze wersje.

Decyzja zastępuje wcześniejszy wybór Apache-2.0 dla nowych wersji. Nie cofa skutecznie udzielonych licencji Apache-2.0 na wcześniejszy kod, w tym z commitów fe8a42f i f29bfd0. Zachować historię i warunki otrzymanych kopii. Repozytoria poprzedniej generacji Station i Terminal pozostają bez zmian.

Zakres nie rozszerza się automatycznie na dokumentację, materiały normatywne, znaki towarowe, logotypy ani cudze materiały. Zachować ich oryginalne licencje, autorstwo, informacje o prawach, oznaczenia zmian i wymagane noty, w tym NOTICE tam, gdzie ma zastosowanie.

[Źródło GNU](https://www.gnu.org/licenses/gpl-3.0.html). W środowisku roboczym GNU zwróciło HTTP 403. Plik GPL-3 z /usr/share/common-licenses w Debianie i [COPYING z lustra GNU Coreutils](https://github.com/gnu-mirror-unofficial/coreutils/blob/master/COPYING) były identyczne (35 149 B, SHA-256 `3972dc9744f6499f0f9b2dbf76696f2ae7ad8af9b23dde66d6af86c9dfb36986`).

## Kontrola przed przyjęciem zależności

1. Ustalić źródło, wersję, autorów i uprawnienia. Sprawdzić graf bezpośredni i przechodni dla każdej platformy i funkcji, także biblioteki natywne i składniki instalatora.
2. Przeczytać teksty licencji i wyjątki. Dla OR zapisać wybrany wariant, dla AND spełnić wszystkie warunki. Ocenić sposób połączenia i dystrybucji oraz możliwość przekazania całości na GPL-3.0-only bez dodatkowych ograniczeń. Nie przyjmować składnika przy nierozstrzygniętej zgodności.
3. W rejestrze utrwalić wersję, dowód, decyzję, wymagane noty i sposób dostarczenia źródeł. Ponowić przy aktualizacji. Przed importem wydzielić cudze pliki z kontroli własnych nagłówków i zweryfikować je oddzielnie. [Plan wydania](BUILD-RELEASE.md) obowiązuje także instalatory.

Zadanie 1 wykonano samodzielnie według specyfikacji bez importu kodu i testów S/T oraz bez zależności Cargo. Otwarte pozostają prawa do ewentualnych przyszłych importów i kontrola dystrybucji.

## Stan historyczny przed zadaniem 1

G nie zawierał wtedy pliku LICENSE. Publiczny dostęp nie oznacza prawa do dowolnej redystrybucji.

- S i T deklarują Apache-2.0 w Cargo.toml, podobnie T desktop. Zachować informacje o autorstwie, oryginalne wymagane noty, licencję i oznaczenia zmian. TRADEMARKS.md L3–12 wskazuje odrębne prawa do nazw i oznaczeń. docs/THIRD-PARTY.md L22–27 wymaga potwierdzenia pochodzenia przez opiekuna.
- [Wykaz 532 kombinacji nazw, wersji i deklaracji](DEPENDENCIES.md) obejmuje 84 pakiety w grafie S, 13 w T, 502 w T desktop, z powtórzeniami pomiędzy grafami. Wszystkie miały pole license. To metadane z wersji zablokowanych, nie lista składników konkretnego binarium.
- Przeważają MIT i Apache-2.0. Sprawdzić noty ISC, BSD i Unicode-3.0, licencje alternatywne oraz zakres MPL-2.0 dla cssparser, selectors, option-ext i innych. Zaplanować dostęp do właściwych źródeł plików MPL, w tym modyfikacji. Nie sumować obowiązków wszystkich ramion OR automatycznie.
- Przed wydaniem zestawić graf dla docelowego systemu i funkcji z dołączonymi tekstami. Weryfikować braki zgłaszane przez scripts/desktop-licenses.py i licencje spoza Cargo, m.in. narzędzi, ikon, fontów i instalatorów. S/T docs/THIRD-PARTY.md L6–10 wskazuje Material Design Icons i pliki licenses/MDI-LICENSE.txt oraz Apache-2.0.txt.
- F Cargo.toml L8–10 deklaruje PolyForm-Noncommercial-1.0.0. Analizowano zachowanie i interfejs, bez przenoszenia kodu. L LICENSE deklaruje MIT. Ustalić prawa dla każdego materiału przed wykorzystaniem. Dokumentację techniczną cytować przez odniesienia i numery punktów.

LIC-001 pozostaje otwarte. Nie potwierdzono kompletu praw, tekstów licencji ani zgodności dystrybucyjnej dla wszystkich platform.

## Kontrola przed zadaniem 1 — 2026-12-16

W lokalnych kopiach [S i T](REFERENCES.md) sprawdzono HEAD, historię ścieżek, wpisy drzewa, manifesty, LICENSE, docs/THIRD-PARTY.md i nagłówki poniższych plików. W obu historiach jedyny commit dotykający tych ścieżek to wspólny [pierwszy commit e790c19](https://github.com/SP5ME/UPR-Station/commit/e790c19c5dd13b7011281ba47588587ddeb06d8c) opisany jako Prepare initial UPR Terminal source publication, autor w metadanych Git SP5ME. Obiekty w pierwszym commicie i badanych wersjach są identyczne.

| Ścieżka S/T | Identyfikator obiektu Git |
|---|---|
| src/ax25.rs | ad68d621295e3e0fbd47f3b588c02bb1750758ac |
| src/kiss.rs | a5fd5d6301413808765b0f7be48a082719d1dbeb |
| src/link.rs | fca179234315f30a0ed8d6e96182ed31c20776bc |
| tests/link.rs | d1f894c4ad8bf40b0c6bb9f0e2591bb978795afb |
| LICENSE | 3c208c77953d1c241e021d46801d5fca2cc824f5 |

Już pierwotny manifest deklaruje Apache-2.0. LICENSE kończy nota „Copyright 2026 UltimatePR Station contributors.” W badanych plikach Rust nie znaleziono odrębnych nagłówków SPDX ani copyright, w korzeniach brak NOTICE. Udostępniony kod objęty skutecznym nadaniem Apache-2.0 można kopiować i modyfikować na warunkach tej licencji. Wspólny import początkowy nie dokumentuje wcześniejszej historii ani praw do wszystkich możliwych zapożyczeń. Obie dokumentacje THIRD-PARTY wprost pozostawiają pochodzenie do potwierdzenia przez opiekuna.

**Status importu** — ustalono publiczne źródło i deklarację licencji. Nie potwierdzono pełnego łańcucha praw. W tej fazie niczego nie przeniesiono. Przed użyciem każdego fragmentu ustalić pierwotne źródło, autorów i uprawnienie do udzielenia licencji, pozyskać brakujące potwierdzenie SP5ME lub dowód źródłowy, zweryfikować zgodność warunków oraz zachować w rejestrze SHA, zakres, cel, wymagane noty i wynik. Sprawdzić ponownie przy zmianie wersji. Zasada dotyczy także testów. W razie braku dowodów zadanie 1 realizować samodzielnie ze specyfikacji.

## Potwierdzenie SP5ME — migracja Station i Terminala

Właściciel potwierdził prawa do adaptacji własnego kodu, testów, interfejsów, tłumaczeń i grafik obu projektów na GPL-3.0-only. Dla tych materiałów nie trzeba ponownie uzyskiwać potwierdzenia właściciela. Wcześniejsze zastrzeżenia dotyczące nieustalonego pochodzenia nadal obowiązują dla materiałów zewnętrznych. Zachować ich licencje, autorstwo i wymagane noty. Przy wątpliwościach zweryfikować dany komponent indywidualnie lub użyć sprawdzonego zamiennika.

Źródła adaptacji z repozytoriów SP5ME — Station 99365aeca9a0a94be0e50dbadae3c7c69b7e7ae1 i Terminal 9e517ee6426387f38eacc0b2008a9640076ab256. W obu sprawdzono manifesty Apache-2.0, LICENSE i THIRD-PARTY. Zachowano [notę poprzedników](../licenses/UPR-Legacy-Apache-2.0.txt). Wspólny transport adaptuje src/transport.rs (e790c19), w tym asynchroniczne otwieranie TCP, limit kolejki i częściowe zapisy. Wersja Serial bazuje na src/serial.rs i src/transport.rs Terminala z uwzględnieniem 4fe2845. Usługi pochodzą z modułów mheard, digipeat, automation, mailbox i yapp. Wspólny widok operatora adaptuje web obu produktów. Potwierdzenie nie przenosi praw do zewnętrznych znaków ani grafik.

## Nowa generacja

upr-engine pozostaje przy std. upr-tnc używa libc i windows-sys. Z obu wskazanych wyżej wersji SP5ME przeniesiono wspólne usługi, testy, UI, tłumaczenia, szablony i obsługę profili. Integrację desktopową i instalator adaptowano z Terminala, MQTT, Telegram i usługę Linux ze Station. Zastąpiono silnik, obsługę KISS, inicjalizację konta i pakowanie. Zachowano noty [MDI](../licenses/MDI-LICENSE.txt) i [Apache](../licenses/Apache-2.0.txt).

Argon2id chroni hasła, getrandom generuje sekrety, SHA-256 pozwala odczytać stare konta. Ureq i rumqttc z TLS służą wyłącznie integracjom Station. Osobny workspace Tauri oddziela zależności GUI. [Pakiety](BUILD-RELEASE.md) obejmują noty i źródła według plików Cargo.lock. Dla rumqttc 0.24.0 uzupełniamy pominięty w paczce tekst Apache-2.0 i autorstwo z metadanych. [Noty Terminala](../apps/desktop/notices.py) obejmują uzupełnienia z podanym pochodzeniem. Zachować te materiały przy dalszej dystrybucji.
