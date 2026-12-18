# Lokalizacja wszystkich produktów UPR

REQ-UI-01 obowiązuje w interfejsie WWW, pulpicie, menu natywnych, powiadomieniach i komunikatach dla operatora. Kontrola A–C wykazała istniejące PL/EN i testy fallback w S/T i18n.rs, lecz źródłowy tekst angielski pełni rolę klucza. T desktop/src/main.rs L309–313 zawiera polskie literały. To luki względem obecnego wymagania. Wymagania niżej są docelowe. Panel próbny współdzieli crates/upr-runtime/web/lang/{en,pl}.json oraz languages/{en,pl}.lang, domyślnie EN. scripts/check-locales.py w CI kontroluje klucze i parametry. Przy losowym porcie preferencja języka w localStorage może nie przetrwać restartu. Katalogi są osadzone w aplikacjach. Dodanie języka wymaga również rejestracji w panelu i serwerze.

ID | Reguła | Kryterium odbioru
---|---|---
LOC-01 | Domyślny angielski | Świeży profil na polskim systemie bez wyboru pokazuje EN
LOC-02 | Zastępczy angielski | Brak języka lub wpisu PL daje odpowiedni wpis EN. Brak bazowego EN jest błędem CI
LOC-03 | EN i PL od początku | Obie aplikacje i powierzchnie systemowe przechodzą scenariusz w obu językach
LOC-04 | Łatwe dodawanie języków | Dołączenie próbnego katalogu umożliwia wybór bez zmian logiki protokołu
LOC-05 | Oddzielne pliki tłumaczeń | Teksty każdego języka znajdują się w osobnych zasobach, niezależnie od źródeł programu
LOC-06 | Stabilne klucze anglojęzyczne | Przykład session.connected. Korekta angielskiego zdania nie zmienia klucza ani polskiego tłumaczenia
LOC-07 | Brak tekstów UI w logice | Zdarzenie zawiera typ i argumenty. Renderer dobiera wpis. Uwzględnić menu, błędy i powiadomienia
LOC-08 | Współdzielenie tłumaczeń | Jedno źródło komunikatów wspólnych dla obu produktów, osobne klucze specyficzne. Wykryć kolizje
LOC-09 | Wybór ręczny | Operator wybiera PL lub EN, wybór zachowany dla danego profilu po restarcie i niezależny od drugiego klienta
LOC-10 | Automatyczna kompletność w GitHub Actions | Zmiana PR z brakującym lub powtórzonym kluczem, błędnym formatem albo zmienną ma zostać odrzucona
LOC-11 | Niezależność od kodowania radia | Ta sama odebrana i nadawana sekwencja oktetów pozostaje identyczna po zmianie języka, także dla YAPP i danych spoza UTF-8
LOC-12 | Preferowana aktualizacja zasobów bez kompilacji silnika | Podmiana katalogu i ponowne otwarcie UI zmienia tekst przy tej samej sumie binarium Engine

LOC-01–11 są obowiązkowe. LOC-12 jest preferencją. Propozycja DEC-008 obejmuje wspólny katalog oraz dodatki Station i Terminal per język. Dla danego produktu zestaw EN tworzy kontrakt kluczy i nazw argumentów. W CI sprawdzić składnię, duplikaty przed scaleniem, puste wpisy, pokrycie kluczy używanych w UI i zgodność parametrów z EN. Sprawdzić wymagane formy liczby mnogiej właściwe dla języka. Zgłaszać produkt, język i klucz. Fallback w czasie pracy nie usprawiedliwia braków w wydawanych tłumaczeniach.

Przykład testu separacji obejmuje dane 00 C0 DB FF i wiadomość operatora z polskimi znakami kodowaną według osobnego ustawienia radiowego. Zmiana języka widoku nie tłumaczy znaków wywoławczych, treści odebranej, tekstów beacona ani wiadomości MailBox. Nie interpretować plików tłumaczeń jako kodu.
