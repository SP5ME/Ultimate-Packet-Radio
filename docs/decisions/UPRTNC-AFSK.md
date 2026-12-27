# ADR UPRtnc — modem AFSK i granice toru ramek

**Status** — propozycja do decyzji SP5ME. Numer DEC po wpisaniu do rejestru.

Na potrzeby [lokalnego prototypu Windows](../../apps/uprtnc/README.md) SP5ME wybrał własny silnik bez importu kodu Dire Wolf, zgodnie z wariantem C. Poniżej pozostaje pierwotna ocena wariantów. Zakres odbioru docelowego produktu jest otwarty.

## Kontekst i wymagania

UPRtnc ma łączyć lokalne wejście i wyjście audio z KISS TCP. Obsługuje profile Bell 103 300 Bd i Bell 202 1200 Bd, PTT przez RTS/DTR lub CAT oraz porty logiczne KISS 0–15. Konfiguracja jawnie mapuje port logiczny na tor fizyczny. Terminal i Station zachowują własne instancje Engine. UPRtnc przekazuje odebrane oktety AX.25, w tym adresy i treść APRS, bez przepisywania.

Punkty odniesienia dla ramkowania to AX.25 v2.2 z lipca 1998 i v2.2 Revision 10 z września 2017 oraz publikacja KISS z 1987. Dla v2.2 w razie konfliktu pierwszeństwo ma SDL. Status formalny rewizji i errat pozostaje otwarty. [Źródła](../STANDARDS.md) · [Profil](../AX25-PROFILE.md) · [Wektory](../TEST-VECTORS.md)

## Warianty i rekomendacja

| Wariant | Koszt wdrożenia i utrzymania |
|---|---|
| A. Selektywna adaptacja DSP Dire Wolf | Średni koszt wydzielenia, audytu i prób. Mały zakres importu ułatwia utrzymanie przez jednego opiekuna. Po wydzieleniu trzeba samodzielnie przenosić istotne poprawki upstream. |
| B. Osobny proces Dire Wolf | Niski koszt pierwszej próby Bell 202. Dodatkowy proces, konfiguracja, pakowanie i aktualizacje na każdej platformie. Koszt Bell 103 z osobnymi parami TX/RX pozostaje. Dobry niezależny partner testowy po zweryfikowaniu wersji. |
| C. DSP od podstaw | Pełna kontrola kodu i zależności. Największy koszt uzyskania porównywalnego dekodowania przy szumie, odchyłce zegara i obciążeniu SBC. Wariant rezerwowy przy nierozstrzygniętym pochodzeniu kodu lub niespełnieniu kryteriów odbioru. |

Rekomendowany wariant A. MicroKISStnc v1.0.0 (`9b1324d`) pozostaje odniesieniem dla ergonomii audio i PTT. Jego tag zawiera bytecode bez źródeł głównych modułów DSP i serwera KISS.

## Zakres adaptacji i kontrakty

| Warstwa | Kontrakt i powód wydzielenia |
|---|---|
| DSP | RX przyjmuje bloki PCM i oddaje symbole mark/space z odzyskanym zegarem oraz stan DCD. TX przetwarza symbole na PCM z ciągłą fazą. Stan przypada na instancję toru. Umożliwia próbę z plikiem WAV i wymianę backendu audio. |
| HDLC | TX dodaje FCS, flagi, bit stuffing i kodowanie NRZI. RX odwraca te operacje, odrzuca złą FCS i zwraca oryginalne oktety bez FCS. Warstwa pracuje na symbolach i bajtach, więc reguły ramkowania można sprawdzić niezależnie od audio. |
| KISS TCP | Wspólny kodek UPR na strumień klienta obsługuje delimitery, escaping i pole portu. Adapter serwera rozdziela dane i komendy oraz przekazuje port i oktety bez FCS. Jawne mapowanie i ograniczone kolejki izolują klientów od stanu modemu. [Kodek UPR](../../crates/upr-engine/src/kiss.rs) |

Z Dire Wolf 1.8.1 (`a231971a652bfb574a4bae9a5d875fbce53d2267`) wydzielić profil A z `demod_afsk.c` wraz z oscylatorami, AGC, PLL i odpowiednimi polami stanu/DCD z `fsk_demod_state.h`. Z `dsp.c` wykorzystać okno, filtr pasmowy i RRC. Z `gen_tone.c` wykorzystać gałąź AFSK, akumulator fazy i ułamkowe taktowanie symbolu. Zastąpić powiązania z `audio_put`, `hdlc_rec_bit` i `dcd_change` podanymi kontraktami. HDLC oprzeć na specyfikacji i niezależnych wektorach. `hdlc_send.c`, `hdlc_rec.c` i `fcs_calc.c` służą do porównania zachowania. Zakres importu obejmuje wyłącznie DSP. [Źródła Dire Wolf](https://github.com/wb2osz/direwolf/tree/a231971a652bfb574a4bae9a5d875fbce53d2267/src)

Sprawdzone pliki C mają noty Johna Langnera i warunki GPL-2.0-or-later. Przed importem udokumentować autorstwo i pochodzenie każdego fragmentu oraz nagłówków bez osobnej noty. Wybrać GPLv3 dla adaptacji, zachować noty, SHA, zakresy i opis modyfikacji. Wybór backendu audio i jego licencja wymagają odrębnej weryfikacji. [Zasady licencyjne](../LICENSING.md)

Audio i PTT należą do adapterów sprzętowych. Nadzór nad TX obejmuje DCD, kolejkę, włączenie PTT przed próbkami i wyłączenie po zakończeniu odtwarzania lub błędzie. Nasłuch KISS domyślnie na loopback, LAN po jawnym włączeniu. Ograniczyć rozmiary ramek i kolejki dla każdego klienta. Rozłączenie i błąd audio nie mogą przenosić niepełnej ramki do nowego strumienia ani pozostawiać aktywnego PTT.

## Profile modemów i test rozstrzygający

| Profil | TX mark/space [Hz] | RX mark/space [Hz] |
|---|---:|---:|
| Bell 103, originate, 300 Bd | 1270 / 1070 | 2225 / 2025 |
| Bell 103, answer, 300 Bd | 2225 / 2025 | 1270 / 1070 |
| Bell 202, 1200 Bd | 1200 / 2200 | 1200 / 2200 |

Bell 103 wymaga osobnych par TX/RX. Domyślne HF 300 Bd Dire Wolf używa 1600/1800 Hz. Potwierdzenie obejmuje modulację i demodulację AX.25 na wskazanych parach. Zachowanie przy jednoczesnym TX/RX zależy od izolacji adaptera audio i jest osobną próbą. [Pary Bell 103](https://www.atarimania.com/documents/Atari_XM301_Modem_Owner_s_Manual.pdf#page=44)

1. **Wektory cyfrowe.** Zweryfikować niezależnie znane oktety, FCS, flagi, stuffing i NRZI w obu kierunkach. Uszkodzona lub ucięta ramka nie daje wyjścia KISS. Sprawdzić odzyskanie synchronizacji na kolejnej poprawnej ramce.
2. **Próbki PCM bez urządzenia.** Dla każdej pozycji tabeli zdekodować próbki RX wygenerowane niezależnie i zweryfikować wyjście TX niezależnym dekoderem. Dla Bell 103 skrzyżować role. Dla Bell 202 porównać w obu kierunkach z Dire Wolf offline. Czyste wektory mają dać komplet identycznych ramek, bez dodatkowych ramek. Zmierzyć tony i czas symbolu. Sweep poziomu, szumu, odstrojenia i zegara określa zakres działania. Warunki i progi porównawcze zapisać przed pomiarem. Zweryfikować przynajmniej 44,1 i 48 kHz, filtrację przy ewentualnej decymacji i ciągłość między blokami PCM.
3. **KISS ↔ audio bez RF.** Na loopback TCP użyć wszystkich wartości portu 0–15 i znanego mapowania, w tym portu nieprzypisanego. Porównać pełne ramki APRS w obu kierunkach, łącznie z adresami i wartościami `C0`/`DB`. Sprawdzić podział strumienia TCP, ponowne połączenie, pełną kolejkę i odrzucenie danych z błędną FCS. PTT zastąpić rejestratorem zdarzeń i sprawdzić kolejność oraz zwolnienie po wymuszonym błędzie.
4. **Rzeczywiste audio bez RF.** Połączyć wyjście i wejście kart przewodem audio o dobranym poziomie, z radiem odłączonym. Potwierdzić odbiór i nadawanie na Windows i Linux oraz na wybranym SBC. RTS/DTR zweryfikować adapterem szeregowym z miernikiem lub analizatorem logicznym, CAT przez symulator odpowiedzi. Brak sprzętu odnotować jako otwartą próbę, a nie zaliczenie.

Na SBC zmierzyć CPU, szczyt RSS, rozmiar binarium, zimny start, bezczynność z aktywnym RX oraz opóźnienie i utratę bloków PCM pod obciążeniem. Porównać jeden demodulator z wieloma torami oraz koszt po ich wyłączeniu. Wyłączony tor zwalnia urządzenie i bufory. Każda próba zapisuje wersje, SHA, konfigurację, pochodzenie i sumy wektorów oraz surowe wyniki. [Procedura zasobowa](../RESOURCE-REQUIREMENTS.md)

## Decyzja SP5ME

Oczekuje na zatwierdzenie wariantu i zakresu importu. Pomiary, dobór bibliotek i potwierdzenie kompatybilności pozostają otwarte. Ten ADR nie rejestruje wykonanych prób.
