# Licencje i pochodzenie

G nie zawierał pliku LICENSE. Nie wybrano ani nie zmieniono licencji. Publiczny dostęp nie oznacza prawa do dowolnej redystrybucji.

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

## LIC-001 — propozycja do osobnego zatwierdzenia

**Proponowana uchwała SP5ME** — własny kod nowej generacji UPR w G udostępnić na Apache License, Version 2.0 (SPDX Apache-2.0). Zakres nie obejmuje automatycznie znaków, logotypów, materiałów normatywnych ani cudzych komponentów. Zasady dla dokumentacji i zasobów rozstrzygnąć jawnie. Akceptacja A–D oraz DEC-003 B nie obejmuje tej uchwały.

Za zachowaniem Apache-2.0 przemawia ciągłość z S/T, dopuszczenie modyfikacji i dystrybucji oraz wyraźne postanowienia patentowe z §3. Koszt to ewidencja not, zmian i warunków zależności. Alternatywa MIT jest krótsza, ale nie zawiera analogicznego wyraźnego nadania patentowego i nie usuwa obowiązków Apache dla przejętych części. Do decyzji pozostawić G bez nowej deklaracji licencji.

Dopiero po zatwierdzeniu dodać [tekst licencji](https://www.apache.org/licenses/LICENSE-2.0), ustawić SPDX w manifestach i sprawdzić pakiety. Zgodnie z §4 przekazywać kopię licencji, wyraźnie oznaczać zmienione pliki, zachować właściwe noty o prawach i autorstwie oraz uwzględnić odpowiednie informacje z NOTICE, jeśli występuje. §6 nie daje ogólnej licencji na znaki. Oddzielnie rozliczyć zależności i prawa do materiałów wejściowych.
