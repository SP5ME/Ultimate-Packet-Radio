# Etap D — podstawa normatywna

Stan z 16 grudnia 2026 według zegara środowiska. Oznaczenia V, J, R, K obowiązują w macierzy i wektorach. A w dokumentach A–C oznacza osobną kopię z zakładkami. Nie zastępować identyfikatora wersji samym numerem 2.2.

## Pochodzenie i granice dowodu

[OARC](https://wiki.oarc.uk/packet:packet_documents), [indeks TARPN](https://tarpn.net/t/faq/faq_technical_packet.html), [PDF TARPN](https://tarpn.net/t/faq/files/AX25.2.2-Sep%2017-1-10Sep17.pdf) oraz [KISS przez GitHub Pages](https://erikarn.github.io/ax25/CNC1987-KISS-TNC-K3MC-KA9Q.pdf) zwróciły odmowę 403 na etapie połączenia, także po ponowieniu. Wykorzystano [repozytorium tej samej strony GitHub Pages](https://github.com/erikarn/erikarn.github.io/tree/cab1886533b60e054c3b951da8c8131e6b57cc24/ax25). Dla każdego PDF porównano git hash-object z identyfikatorem obiektu z API dla tego commitu. Wszystkie cztery zgodne. Poniżej SHA-256 pobranych kopii.

| ID i plik | Weryfikacja treści | SHA-256 |
|---|---|---|
| V [AX25V20.pdf](https://github.com/erikarn/erikarn.github.io/blob/cab1886533b60e054c3b951da8c8131e6b57cc24/ax25/AX25V20.pdf) | Terry L. Fox WB4JFI, ARRL, Radio Amateur’s Library nr 56, Version 2.0 October 1984, 47 stron skanu. OCR Tesseract, szczególnie obrazy 18, 21, 24–25, 32, 35–38. | `91b11a0c3ef9412f4ed3db2069d11d8a67b8aaf60387b0863973b65616ef572b` |
| J [AX25.2.2-Jul 98-2.pdf](https://github.com/erikarn/erikarn.github.io/blob/cab1886533b60e054c3b951da8c8131e6b57cc24/ax25/AX25.2.2-Jul%2098-2.pdf) | Beech, Nielsen, Taylor, TAPR, części ARRL. Strona tytułowa July 1998, 135 stron. Inny skład niż [A](REFERENCES.md). Porównano istotne punkty, nie zakładać zgodności paginacji i numeracji bitów. | `5a4aac0bc10a69c5c983c35d5a84cc47ff204fa785a765fa1d2d6dd620131350` |
| R [AX25.2.2-Sep 17-1-10Sep17.pdf](https://github.com/erikarn/erikarn.github.io/blob/cab1886533b60e054c3b951da8c8131e6b57cc24/ax25/AX25.2.2-Sep%2017-1-10Sep17.pdf) | 125 stron, Version 2.2 Revision 10 September 2017. Ci sami autorzy, redakcja Beech, Langner i Wiseman. Przedmowa s. 3 opisuje poprawki tekstu i SDL po pracach implementacyjnych. | `bca38d73e0d3f81f9a35e19d025ba9097fc5c903072fe8ab19c7170b4868f10b` |
| K [CNC1987-KISS-TNC-K3MC-KA9Q.pdf](https://github.com/erikarn/erikarn.github.io/blob/cab1886533b60e054c3b951da8c8131e6b57cc24/ax25/CNC1987-KISS-TNC-K3MC-KA9Q.pdf) | Mike Chepponis K3MC i Phil Karn KA9Q, The KISS TNC: A simple Host-to-TNC communications protocol, skan publikacji konferencyjnej przypisanej do 1987, 6 stron. §7 datuje wstępną wersję na 6 sierpnia 1986. | `84853f71c90b94af6a6b82203d7a9f0baa3c967622d26d05f0f487a718e2047f` |

V i J są historycznymi punktami odniesienia. R to udokumentowana rewizja autorska v2.2, proponowana do porównań współczesnego profilu. Nie potwierdzono formalnego zastąpienia J przez TAPR/ARRL, identyczności z plikiem TARPN, najnowszego stanu errat ani podpisów wydawców. K to artykuł autorów, nie specyfikacja BLE. Nie importowano PDF do projektu. OCR może zniekształcać liczby. Treść J/R/K odczytano przez pdftotext -layout, wybrane diagramy R również wizualnie. Nie wykonano kompletnej weryfikacji każdej gałęzi SDL.

## Co się zmieniło

| Zagadnienie | V | J i A | R oraz konsekwencje |
|---|---|---|---|
| Adresowanie | Do 8 przekaźników, obraz 18 | §3.12 do 2 | §§3.12 i 3.12.5 ponownie do 8. Oddzielić tolerancję monitora od walidacji TX profilu. |
| Numeracja | SABM, modulo 8, k do 7, N1 do 256 oktetów (§2.4.7) | SABME dodaje modulo 128, k do 127, N1 negocjowane | §§6.7.2.1–3 utrzymują te granice, 256 to domyślne N1. Limit k partnera obowiązuje nawet przy mniejszej lokalnej kolejce. |
| Błędy | FRMR opisany w §2.3.4.3.3, m.in. zabronione info | Odbierać FRMR od starszego partnera, nie generować rutynowo w v2.2 | §4.3.3.9 opisuje reset zamiast generowania FRMR. Stosować przejście SDL właściwe dla błędu i stanu. |
| XID | Brak procedury v2.2 | §6.3.2 dopuszcza dowolny moment | §6.3.2 tylko przed połączeniem, C5.3 po UA. C5.1 s.105 obsługuje XID z P=1 w Ready, nie wybiera chwili wywołania przez inicjatora. Zachować obie próby. |
| PI=3 | Brak negocjacji | J §4.3.3.7 domyślnie SREJ/REJ i modulo 8, §6.3.2 rozróżnia wariant mieszany | R §§4.3.3.7 i 6.3.2 preferują SREJ i modulo 128 dla domyślnego v2.2. Brak PI na aktywnym łączu wymaga uwzględnienia bieżących parametrów. Nie przełączać formatu jednostronnie. |
| SREJ | REJ, bez założenia SREJ | J §4.3.2.4 opisuje komendę i odpowiedź, §6.4.4.3 tryb mieszany | R §4.3.2.4 wyłącznie odpowiedź, F=0 nie potwierdza poprzednich I, F=1 potwierdza do N(R)−1. §6.4.4.2 nadal nazywa bit P. Nie mylić wielu żądań z jednym wieloramkowym SREJ. |
| Powtórzenia i zajętość | §§2.4.4.7–9 odwołują się do T1 i poll | §6.4.9 przewiduje T3 po odpowiedzi RNR | R C4.5b s.95 potwierdza T3 i RC=0 po prawidłowym F i pełnym ACK. Nie uogólniać na niepotwierdzone I. |
| Segmentacja | Nie zakładać PID 08 jako usługi v2.0 | §6.6 i C6 definiują składanie | R rys. 4.5 dodaje bit 22 dla segmentera, lecz opis PI=3 nakazuje zero i podaje domyślnie brak segmentera. §6.3.2 wiąże możliwość z XID, §6.6 z wersją obu stacji. Wymaga jawnego uzgodnienia profilu. |

W J/R przedmowa nadaje pierwszeństwo SDL załącznika C przed tekstem. R C4.2 rozstrzyga wynik COMP-001. Nie rozstrzyga to automatycznie każdego konfliktu. R rys. 4.5 zaznacza gwiazdką opcje ISO 8885, w tym SREJ Multiframe, a opis bitu 22 nie jest spójny z tabelą. PI=10 w tekście nadal używa N1 przy liczbie prób, podczas gdy §6.7.2.2 definiuje N2. W dokumentacji UPR używać N1 dla długości i N2 dla prób. Sporne opcje objąć VERIFY-001.

## Oryginalny KISS

- K §§2–3. Obie granice FEND C0, także dla kolejnych ramek. FESC DB z DC oznacza C0, z DD oznacza DB. Błędna sekwencja nie powinna zatrzymać składania. Brak dodatkowego CRC host–TNC. Odpowiedzialność HDLC/FCS pozostaje po stronie TNC.
- §4. Port w starszym półbajcie, polecenie w młodszym. Obowiązkowe 0 dane, 1 TXDelay w jednostkach 10 ms, 2 Persistence, 3 SlotTime w jednostkach 10 ms i 5 FullDuplex. Opcjonalne 4 TXtail (przestarzałe), 6 SetHardware i pełny bajt FF Return. Do hosta przewidziano dane, bez ACK komend. Nieobsługiwane typy ignorować. Oddzielnie ocenić obowiązki hosta i TNC.
- §5. Brak własnej kontroli przepływu. Zalecane pakiety co najmniej 1024 B, kontrolowane odrzucanie przy braku miejsca. Nie przenosić tej liczby na AX.25 N1 ani ATT MTU. [Wektory i zakres prób](TEST-VECTORS.md).
