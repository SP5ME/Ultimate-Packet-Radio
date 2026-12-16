# Licencje i pochodzenie

G nie zawierał pliku LICENSE. Nie wybrano ani nie zmieniono licencji. Publiczny dostęp nie oznacza prawa do dowolnej redystrybucji.

- S i T deklarują Apache-2.0 w Cargo.toml, podobnie T desktop. Zachować informacje o autorstwie, oryginalne wymagane noty, licencję i oznaczenia zmian. TRADEMARKS.md L3–12 wskazuje odrębne prawa do nazw i oznaczeń. docs/THIRD-PARTY.md L22–27 wymaga potwierdzenia pochodzenia przez opiekuna.
- [Wykaz 532 kombinacji nazw, wersji i deklaracji](DEPENDENCIES.md) obejmuje 84 pakiety w grafie S, 13 w T, 502 w T desktop, z powtórzeniami pomiędzy grafami. Wszystkie miały pole license. To metadane z wersji zablokowanych, nie lista składników konkretnego binarium.
- Przeważają MIT i Apache-2.0. Sprawdzić noty ISC, BSD i Unicode-3.0, licencje alternatywne oraz zakres MPL-2.0 dla cssparser, selectors, option-ext i innych. Zaplanować dostęp do właściwych źródeł plików MPL, w tym modyfikacji. Nie sumować obowiązków wszystkich ramion OR automatycznie.
- Przed wydaniem zestawić graf dla docelowego systemu i funkcji z dołączonymi tekstami. Weryfikować braki zgłaszane przez scripts/desktop-licenses.py i licencje spoza Cargo, m.in. narzędzi, ikon, fontów i instalatorów. S/T docs/THIRD-PARTY.md L6–10 wskazuje Material Design Icons i pliki licenses/MDI-LICENSE.txt oraz Apache-2.0.txt.
- F Cargo.toml L8–10 deklaruje PolyForm-Noncommercial-1.0.0. Analizowano zachowanie i interfejs, bez przenoszenia kodu. L LICENSE deklaruje MIT. Ustalić prawa dla każdego materiału przed wykorzystaniem. Dokumentację techniczną cytować przez odniesienia i numery punktów.

LIC-001 pozostaje otwarte. Nie potwierdzono kompletu praw, tekstów licencji ani zgodności dystrybucyjnej dla wszystkich platform.
