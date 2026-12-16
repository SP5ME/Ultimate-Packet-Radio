# Macierz zgodności poprzedniej generacji

Punkty dotyczą [A](REFERENCES.md). W obu produktach identyczne pliki w src, o ile nie podano inaczej. Wynik dotyczy jedynie wskazanego przypadku. [Próby COMP](AX25-AUDIT.md) mają pierwszeństwo przed ogólną oceną testów. Zakres wydania pozostaje otwarty.

| Wymaganie i źródło | Dowód | Wynik i brakujący test |
|---|---|---|
| REQ-AX25-01 adresy, SSID, EA, H, C/R, §3.12 | ax25.rs 9–32, 100–153, 260–283, digipeat.rs 6–25, tests/link.rs 157–176 | Częściowy. Przesunięcie znaków, maska SSID, granica 10 adresów i odwrócenie trasy. Zweryfikować padding, bity zarezerwowane i długość trasy dla wersji. |
| REQ-AX25-01 I/S/U, PID, P/F §§3–4 | ax25.rs 93–99, 154–192, 301–410 | Przeszły round-trip i błędna długość extended. Wymagać niezależnych wektorów, nie tylko własnego kodera. Sprawdzić PID rozszerzony i granicę 256 B. |
| REQ-AX25-02 SABM/E, UA, DM, DISC §§4.3.3, 6.3 | link.rs 714–928, tests/link.rs 227–282, 471–489 | Częściowy. COMP-001 niezgodny, COMP-004 brak walidacji. Sprawdzić wszystkie kolizje i odpowiedzi F. |
| REQ-AX25-02 TEST i UI §§4.3.3.6, 4.3.3.8 | COMP-005, automation.rs 391–443, S station.rs 875–935 | TEST bez echa także po powtórzeniu z poprawnym SABM. UI beacon działa w e2e. Sprawdzić UI z P w różnych stanach. |
| REQ-AX25-02 FRMR, reset §§6.3.2, 6.5 | link.rs 812–866, 1041–1056, 1248–1271 | Obsługa odbioru i fallback częściowe. Nie ustalono zgodności wszystkich przypadków v2.0. |
| REQ-AX25-03 XID §§4.3.3.7, 6.3.2 | link.rs 34–186, 621–713, tests/link.rs 283–470 | COMP-002 niezgodny. Testować brakujące i powtórzone PI, jednostki bit/oktet, k, N1, T1, N2, tryb, REJ i dupleks. |
| REQ-AX25-04 I, NR, NS, RR, REJ §§6.4.1–8 | link.rs 525–581, 929–995, tests/link.rs 47–105, 144–226 | Działa badany profil k=1. Brak wielu niepotwierdzonych I. Sprawdzić pełne zawinięcia w obu trybach z utratą ACK. |
| REQ-AX25-04 SREJ §4.3.2.4 | link.rs 564–568, 935–936, 1025–1036 | Selektywne powtórzenie przy k=1 przetestowane. Nie potwierdzono generowania SREJ ani buforowania luk. Decyzja o profilu. |
| REQ-AX25-04 RNR §§6.4.9–10 | COMP-003 | Rozbieżność timera przy odpowiedzi busy. Sprawdzić lokalne przeciążenie i odblokowanie bez utraty danych. |
| REQ-AX25-05 timery §§6.4.11, 6.7 | link.rs 1063–1118, tests/link.rs 70–96, 133–156 | Uproszczone. Potwierdzono ponowienia i limit w wybranych przypadkach. T2 zalecany. Testy T1/T3 przy opóźnieniu, N2=granica. |
| REQ-AX25-06 segmentacja §§6.6, 6.7.1.13, C6 | COMP-006 | Brak składania 08 w badanym torze. Sprawdzić dwa równoległe strumienie po XID oraz TR210. |
| REQ-CORE-02 wiele łączy §§2.4–2.6, C3/C4 | tests/link.rs 106–132, COMP-006 | Osiem wejść i odmowa dziewiątego przetestowane. Druga droga do tego samego partnera ograniczona. |
| REQ-KISS-01 obramowanie i port | kiss.rs 1–88, transport.rs 158–214 | Testy escape i przepełnienia przeszły. Normatywnie niezweryfikowane. Dodać port 12, wszystkie granice i nieznane polecenia. |

Kryterium dla nowego silnika obejmuje ślad wejść, wyjść i zmian stanów zgodny ze zweryfikowaną rewizją oraz niezależną próbę interoperacyjności. Dziedziczenie wyniku z S/T jest niedopuszczalne.
