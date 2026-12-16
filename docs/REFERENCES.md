# Źródła i odtwarzalność

Stan odczytu 2026-12-16 UTC według zegara środowiska. Wskazania linii dotyczą wyłącznie poniższych rewizji. W adresach GitHub po SHA można dopisać ścieżkę pliku i kotwicę #Lnumer.

- G — [Ultimate Packet Radio](https://github.com/SP5ME/Ultimate-Packet-Radio/tree/25e24f1239a2c25e97c661767ade222359697fd3), main, jedyny plik README.md.
- S — [Station v0.1.3](https://github.com/SP5ME/UPR-Station/tree/99365aeca9a0a94be0e50dbadae3c7c69b7e7ae1), main, 17 commitów, 188 plików. Tagi dodatkowe v0.1.3-prealpha.1-20261020.1 i .2.
- T — [Terminal v0.1.4](https://github.com/SP5ME/UPR-Terminal/tree/9e517ee6426387f38eacc0b2008a9640076ab256), main, 27 commitów, 213 plików. Także v0.1.3 oraz v0.1.3-prealpha.1- z końcówkami 20261014.1, 20261015.1, 20261015.2 i 20261020.1.
- F — [FerriteFW/ferrite](https://github.com/FerriteFW/ferrite/tree/c7c0f7de1b9c0c5036e7ecf422fdc937f35d73d0), kod firmware i narzędzi, bez weryfikacji urządzenia.
- L — [SQ9MDD/APRSBoxlite](https://github.com/SQ9MDD/APRSBoxlite/tree/5face3f3f3bc686785fbd236fbb72300dd2ec587), publiczny klient.
- A — [kopia AX.25 v2.2 z zakładkami](https://github.com/etihwnad/pdftoc-TAPR-AX25/releases/download/2.2-toc1/AX25.2.2_toc.pdf), SHA-256 `59746541a7e0495ab25654f42531d590d6f29098a17036f0184c8ca3863ddde5`. Porównano tekst uzyskany przez pdftotext -layout. [Opis przetwarzania](https://github.com/etihwnad/pdftoc-TAPR-AX25). Nie potwierdzono identyczności treści z aktualnym serwerem TAPR.
- D — [Dire Wolf](https://github.com/wb2osz/direwolf/blob/eda1383f5fa9d8ba3cb27f99db1d2c79494404c9/src/ax25_link.c#L92), wskazówki bibliograficzne i obsługa TEST od L5292. Nie wykonano testu między programami.
- [Wymagania SP5ME](OWNER-BRIEF.md) oraz uzupełnienia w [wymaganiach](REQUIREMENTS.md) i [regułach](../AGENTS.md). Właściciel zlecił analizę i dokumentację, bez akceptacji poszczególnych ADR.

W obu klonach S/T jedyną widoczną gałęzią zdalną była main. Odczyt przez git clone, git branch -r, git tag, git rev-parse HEAD i git log. Tagi identyfikują źródła, nie dowodzą publikacji lub podpisania binariów. Przy powtórzeniu użyć osobnych kopii poza G, sprawdzić SHA i czystość przed oraz po testach.

## Uzupełnienie D

[Metryki czterech źródeł V, J, R i K](STANDARDS.md) zawierają adresy, identyfikator rewizji, pochodzenie, skróty SHA-256, metodę oraz granice weryfikacji. [Próby D](TEST-VECTORS.md) powtórzono na wskazanych powyżej SHA S i T.
