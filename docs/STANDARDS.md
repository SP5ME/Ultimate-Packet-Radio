# Podstawa oceny

Pierwszeństwo ma specyfikacja właściwa dla wersji i warstwy. Korekty wymagają udokumentowanego pochodzenia. Praktyka urządzeń może uzasadniać jawny profil zgodności. Nie zmienia treści normy.

| Materiał | Status i zastosowanie |
|---|---|
| TAPR, AX.25 Link Access Protocol for Amateur Packet Radio, v2.2, lipiec 1998 | Odczytano [A](REFERENCES.md). Rozdziały 3–4 definiują format i ramki, 6 procedury, C4/C5/C6 maszyny łącza, zarządzania i segmentacji. Oceny ograniczone do tej rewizji. |
| [TAPR](https://tapr.org/), [archiwum](https://web.tapr.org/tech_docs/), [PDF](https://files.tapr.org/tech_docs/AX25/AX25.2.2.pdf), [AX25.net](https://www.ax25.net/) | HTTP 403 również po ponowieniu. Aktualność, errata i różnice poprawionej wersji niezweryfikowane. |
| AX.25 v2.0 | Nie pozyskano niezależnego oryginału. Według A §6.3.2 starszy partner może odpowiedzieć FRMR na XID. Profil zgodności obejmuje SABM, modulo 8, REJ i brak założenia segmentacji. SABME wybiera modulo 128. Nie przypisywać wszystkich zachowań starszych TNC v2.0. |
| Chepponis i Karn, The KISS TNC, 1987 | [Kopia do sprawdzenia](https://www.ax25.net/kiss.aspx) zwróciła 403. Porównano S/T z F, digimodes/uaprs/src/kiss.rs L1–75. Nie jest to weryfikacja normatywna. |
| YAPP, profile GATT, rozszerzenia producentów | Brak zweryfikowanej normy YAPP i uniwersalnego profilu BLE w zbadanym materiale. Ograniczyć wnioski do kodu i prób. |

W A §6.3.2 opis PI=10 nazywa liczbę prób N1, podczas gdy §6.7.2 przypisuje N1 długości i N2 ponowieniom. Stosować oznaczenia §6.7.2 w analizie, zarejestrować rozbieżność do sprawdzenia w erratach. T2 jest zalecany, wybór k=1 dopuszczalny w granicach limitu odbiorcy. FCS i czasy dostępu do medium wymagają ustalenia odpowiedzialności TNC. Brak tych funkcji w kodeku hosta nie dowodzi błędu.

Przed deklaracją zgodności zamknąć VERIFY-001, porównać tekst, diagramy SDL i erraty punkt po punkcie, zachować rewizje, daty i sumy. W razie konfliktu udokumentować obie interpretacje, wektory różnicowe i decyzję właściciela.
