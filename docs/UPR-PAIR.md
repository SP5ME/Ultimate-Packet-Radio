# Dwa terminale UPR przez jeden przekaźnik

Wydanie v0.1.6 wstrzymane. Badany kod 4a0cb20, porównanie z 0680b39 (wersja robocza 0.1.5). Dokładne commity z obu stanowisk operatorów są nieznane.

## Rozdzielenie obserwacji

- W logu SQ9MDD przez SR5DDD pierwsze I z 18:00:14 nie uzyskało ACK. Po skrzyżowaniu RR o 18:00:35–38 odbiorca zgłosił N(R)=0. Ponowienie I o 18:00:38 uzyskało N(R)=1 o 18:00:42. To poprawne odzyskanie. O 18:00:52 i 18:01:01 zarejestrowano EOF. Po zamknięciu lokalnej sesji odpowiedź DM na RR o 18:01:15 jest oczekiwana. Nie ma tu dowodu na pętlę UA.
- Zrzut z 18:28 dotyczy połączenia **do** SR5DDD. Dwa SABM, pierwsze UA po około 9 s, potem następne UA oraz SABM. To inna trasa niż SQ9MDD **przez** SR5DDD. Automatyczny mnożnik za digi nie działa przy pustej ścieżce.
- Wymiana Ferrite na SoundModem bez ustąpienia objawów oraz brak obserwacji problemu po zmianie terminala u kolegi uzasadniają kontrolę UPR. Bez zapisu obu stron, ustawień drugiego programu i śladu TCP nie da się ustalić, co spowodowało zamknięcie strumienia.

## Odtworzenie

Dwa procesy runtime Terminala, ich API HTTP oraz dwa niezależne gniazda TCP KISS na localhost. Przekaźnik testowy zmienia wyłącznie bit H, opóźnia i selektywnie gubi ramki. Modulo 8, bez XID, powitania i beaconów. Nie emuluje firmware LinBPQ, współdzielonego kanału RF, PTT, błędów FCS ani sterowników modemu.

```sh
cargo build --locked -p upr-runtime --no-default-features --example radio_host
python3 scripts/test-upr-pair.py
python3 scripts/test-upr-pair.py --setup 4.5 5000 27
```

Dla 0680b39 zbuduj host w osobnym katalogu docelowym i ustaw UPR_HOST na jego ścieżkę bezwzględną oraz UPR_LEGACY=1 (brak opcji check_updates). Czasy są rzeczywiste. Kolumny śladu pokazują sekundy, nadawcę i pierwszy oktet sterujący w momencie odczytu z KISS. 63 = SABM, 115 = UA.

| Warunki | Obserwacja |
|---|---|
| 9 s RTT, bazowy T1 5 s, 27 s próby | 0680b39 wysłał SABM po 0,01 / 5,02 / 14,06 / 19,07 s. 4a0cb20 z T1 10 s wysłał tylko jeden. |
| 4a0cb20, RTT 2,6 s, efektywny T1 2 s | Kolejne cykle SABM/UA przy działającym TCP. Odbiorca może dostać I, a nadawca po resecie pokazuje zero potwierdzeń. |
| Ten sam test, usunięcie tylko drugiej UA w przekaźniku | Dwa SABM, brak dalszych resetów i potwierdzona wiadomość. Zabieg diagnostyczny, nie propozycja filtrowania UA. |
| Ten sam RTT, efektywny T1 4 s | Jeden SABM, jedna UA, jedno I i jedno RR. |
| Utrata pierwszego I podczas resetu | W historii nadawcy pozostał tekst TX. Brak wiadomości u odbiorcy, po resecie zero oczekujących i zero potwierdzeń. |
| Krótki RTT, utrata obu pierwszych I, następnie osobno utrata RR | Skrzyżowane zapytania RR i retransmisje zakończone poprawnie, bez duplikatów tekstu. |
| Zamknięcie kierunku zapisu przez testowy serwer TCP | Strona z EOF przeszła do Idle, druga nadal Connected przed kolejną wymianą. Samo opóźnienie nie wywołało EOF. |

## Mechanizm i zalecenia

W [C4](../crates/upr-engine/src/link/c4.rs) tick powtarza SABM po T1. Odbiorca odpowiada UA również na powtórzenie. Pierwsze UA kończy oczekiwanie. Drugie UA trafia do stanu Connected i zgodnie z §6.5 uruchamia establish. clear_link zeruje licznik prób, numerację, dane oczekujące i niepotwierdzone. N2 ogranicza próby w jednej procedurze, nie ogranicza liczby takich cykli. Sam napis Connected nie potwierdza stabilności sesji.

W [rewizji R](STANDARDS.md) należy porównać rysunki C4.2, C4.4 i C4.7b (Select T1 Value). Obecny mnożnik liczby odcinków nie uwzględnia historii opóźnień i ponowień. Priorytety przed wydaniem:

1. Uwzględnić estymację czasu i wydłużanie T1 po ponowieniach zgodnie z SDL. Sprawdzić również bezpośrednią trasę oraz XID/SABME. Nie ignorować wszystkich nieoczekiwanych UA.
2. Przy resecie pokazać operatorowi liczbę niepotwierdzonych danych przed wyczyszczeniem stanu. Nie powtarzać automatycznie komend, które mogły już dotrzeć.
3. Dla EOF zestawić równoczesne logi obu UPR, konsolę Dire Wolf i lokalny ślad TCP z kierunkiem FIN/RST. Porównać UPR i drugi terminal na identycznych ustawieniach T1, N2, ścieżki, XID i obciążenia. Oddzielić wynik próby bezpośredniej od trasy przez digi.

## Poprawka T1

Dla profilu R silnik mierzy RTT po UA uzyskanym bez retransmisji SABM(E). Używa wygładzania C4.7b i stosuje bazowy T1 trasy jako dolną granicę. Po wygaśnięciu T1 wybiera 2 × SRT + 250 ms × licznik ponowień. Zachowuje wynik w tej samej sesji po resecie. C5 i pomiar RTT dla ramek I pozostają poza zakresem tej poprawki.

Test `python3 scripts/test-upr-pair.py --adaptive` sprawdza odzyskanie stabilnego połączenia i potwierdzoną wiadomość przy RTT 1,6 s bezpośrednio oraz 2,6 s przez digi. Tabela powyżej opisuje wcześniejszy kod. Pierwotne scenariusze diagnostyczne są w skrypcie z commitu 191eaa0.
