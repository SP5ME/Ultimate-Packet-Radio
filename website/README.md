# Strona Ultimate Packet Radio

Statyczna strona Astro. Angielska wersja działa pod `/` i `/en/`, polska pod `/pl/`. Na stronie wejściowej `/` Nginx kieruje przeglądarki z polskim językiem głównym do `/pl/`; pozostałym pokazuje angielski. Ręczny wybór `/en/` lub `/pl/` nie jest przekierowywany. Strona nie używa ciasteczek ani JavaScriptu do wyboru języka i nie potrzebuje procesu Node.js na Nginx.

## Budowanie

Wymagany jest Node.js 24 LTS z npm. Z katalogu `website/` uruchom:

```sh
./scripts/build.sh
ASTRO_TELEMETRY_DISABLED=1 npm run preview
```

Skrypt instaluje zależności zgodnie z `package-lock.json` i buduje katalog `dist/`. Do pracy nad treścią służy `ASTRO_TELEMETRY_DISABLED=1 npm run dev` po instalacji zależności.

## Treść i wydania

- `src/data/copy.ts` zawiera teksty PL i EN, instrukcje i opisy zrzutów.
- `src/data/releases.ts` zawiera listy paczek, opisy wcześniejszych wydań i ustawienia pobierania. `scripts/refresh-release-feed.mjs` generuje `src/data/release-feed.json` i manifest na podstawie opublikowanych wydań; wersje Terminala i Station wybiera niezależnie.
- Zrzuty w `public/screenshots/` pochodzą z rzeczywistych interfejsów UPR Terminal v0.1.7 (`af904a7`) i UPR Station v0.1.8 (`01710c2`) na Linuksie. Sesje zasilono symulowanym KISS TCP i danymi demonstracyjnymi, bez transmisji radiowej. Terminal uruchomiono w Chromium z hostem tego samego runtime’u co aplikacja desktopowa. Logo pochodzi z `crates/upr-runtime/web/ultimatepr-logo.png`.
- Katalog `website/` ma jedną bezpośrednią zależność. Astro udostępnia generator i serwer deweloperski na licencji MIT. Używamy generowania statycznego bez adaptera serwerowego.

Domyślny build ma wyłączone przyciski pobierania i pokazuje przykładowe adresy `https://downloads.upr.example`. Ręczne włączenie pobrań wymaga zweryfikowanych paczek pod `/var/www/upr-site/downloads/`, sum SHA-256 i źródeł zgodnych z [zasadami projektu](../docs/BUILD-RELEASE.md). Dla wydań Terminal v0.1.7 i Station v0.1.8 pozostaje skrypt ręczny [`deploy/fetch-downloads.sh`](deploy/fetch-downloads.sh). Nowe wydania obsługuje automatyzacja poniżej.

Po sprawdzeniu plików zbuduj wariant z aktywnymi przyciskami:

```sh
PUBLIC_UPR_DOWNLOADS_ENABLED=true ./scripts/build.sh
```

Wariant ten używa względnych adresów `/downloads/...`, więc działa na prywatnym adresie Alpine i później pod domeną HTTPS. Wgraj zawartość `dist/` bez usuwania katalogu `downloads` z serwera. Przetestuj każdą paczkę z innego komputera, zanim udostępnisz domenę publicznie.

## Automatyczne aktualizacje

Workflow [`.github/workflows/website.yml`](../.github/workflows/website.yml) uruchamia się po publikacji wydania, po zmianach `website/` na `main`, na żądanie oraz co sześć godzin jako kontrola zapasowa. Odczytuje opublikowane stabilne wydania i wybiera najnowszy kompletny zestaw osobno dla Terminala i Station. Wymaga SHA-256 w metadanych każdej paczki. Aktualizuje numery wersji i historię, buduje statyczny HTML, a następnie publikuje paczkę na gałęzi `website-deploy`. Nie publikuje kodu z PR. Znane opisy zmian PL/EN są zachowane; dla nowego wydania bez opisu strona pokazuje zwięzły tekst i odsyła do informacji o wydaniu. Opcjonalne linie `Website-PL:` i `Website-EN:` w opisie wydania podają dwujęzyczny skrót bez zmiany kodu strony.

Na Alpine [`deploy/update-alpine.sh`](deploy/update-alpine.sh) pobiera wyłącznie statyczną paczkę i manifest z publicznej gałęzi, sprawdza sumę paczki, pobiera nowe instalatory oraz źródła z wydań i porównuje SHA-256 każdego pliku. Pomija paczki już obecne z prawidłową sumą. Dopiero po weryfikacji udostępnia pliki i podmienia HTML. Nie uruchamia kodu z pobranej paczki. [`deploy/upr-website.cron`](deploy/upr-website.cron) uruchamia ten skrypt co 15 minut. Typowa aktualizacja pojawia się po publikacji wydania w ciągu 15 minut od ukończenia workflow; kontrola zapasowa GitHub Actions działa co sześć godzin. Gdy weryfikacja lub pobieranie się nie uda, aktualna strona pozostaje dostępna, a cron ponowi próbę.

Na istniejącym Alpine z działającą stroną w `/var/www/upr-site/` wykonaj jednorazowo jako root:

```sh
apk add curl coreutils
cd /root
curl -q --proto '=https' --proto-redir '=https' -fsSLo site-bundle.sha256 https://raw.githubusercontent.com/SP5ME/Ultimate-Packet-Radio/website-deploy/site-bundle.sha256
curl -q --proto '=https' --proto-redir '=https' -fsSLo site-bundle.tar.gz https://raw.githubusercontent.com/SP5ME/Ultimate-Packet-Radio/website-deploy/site-bundle.tar.gz
sha256sum -c site-bundle.sha256
tar -xzf site-bundle.tar.gz update-alpine.sh upr-website.cron nginx-alpine.conf
install -m 755 update-alpine.sh /usr/local/sbin/upr-website-update
install -m 755 upr-website.cron /etc/periodic/15min/upr-website
/usr/local/sbin/upr-website-update
install -m 644 nginx-alpine.conf /etc/nginx/http.d/upr-site.conf
nginx -t && rc-service nginx reload
rc-update add crond default
rc-service crond start
```

Log zadania jest w `/var/log/upr-website-update.log`. Paczka jest pobierana z publicznej gałęzi projektu. Skrypt zakłada publiczny dostęp do gałęzi i plików wydania. Po zmianie repozytorium na prywatne trzeba przygotować osobne konto z tokenem tylko do odczytu albo publiczny kanał paczek na własnej domenie.

## Ręczne wdrożenie na Nginx

1. Zbuduj stronę i prześlij **zawartość** `dist/` na serwer, np. do `/var/www/upr-site/`. W katalogu głównym muszą znaleźć się `index.html` i `en/index.html`.
2. W istniejącym bloku HTTPS swojej domeny zastosuj [`deploy/nginx-site.conf`](deploy/nginx-site.conf). Plik zawiera dyrektywy dla dedykowanego vhosta, bez certyfikatów i nazwy domeny. Ustaw `root` na katalog z zawartością `dist/`, a konto procesów Nginx pozostaw z prawem odczytu. Do katalogu publicznego przesyłaj tylko wynik budowania.
3. Jeżeli zmieniasz konfigurację Nginx, sprawdź ją przez `nginx -t`, a następnie przeładuj Nginx zgodnie z systemem gościa. Otwórz domenę w przeglądarce i sprawdź trasy `/en/` i `/pl/`.
4. Po podpięciu pobrań trzymaj instalatory i źródła poza katalogiem `dist/`, pod osobnym katalogiem lub vhostem pobrań. Dzięki temu kolejna publikacja strony nie nadpisze paczek.

Ta procedura służy do pierwszego wdrożenia lub awaryjnej aktualizacji ręcznej. Późniejsze publikacje obsługuje automatyzacja opisana wyżej. Ustawienia TLS, DNS i ścieżki dopasuj w istniejącej konfiguracji serwera.


## Wariant z Nginx Proxy Managerem

### Alpine na tej samej maszynie co UPR Station

UPR Station używa portu `8080`. Stronę statyczną możesz serwować z tej samej maszyny przez Nginx na osobnym porcie `8088`. Nginx Proxy Manager kieruje domenę strony do prywatnego adresu tej maszyny i portu `8088`. Nie kieruj domeny strony do portu `8080`, ponieważ tam działa panel Station.

Na Alpine zainstaluj Nginx, wgraj **zawartość** `website/dist/` do `/var/www/upr-site/` oraz plik [`deploy/nginx-alpine.conf`](deploy/nginx-alpine.conf) do `/etc/nginx/http.d/upr-site.conf`. Ustaw katalogi strony jako czytelne i dostępne dla procesu Nginx (np. `755`), a pliki jako czytelne (np. `644`). Plik konfiguracyjny używa osobnego portu, więc nie zastępuje istniejącej konfiguracji Nginx. Potem sprawdź konfigurację i uruchom usługę:

```sh
apk add nginx
nginx -t
rc-update add nginx default
rc-service nginx start
curl -fsS http://127.0.0.1:8088/ >/dev/null
curl -fsS http://127.0.0.1:8088/en/ >/dev/null
curl -fsS http://127.0.0.1:8088/pl/ >/dev/null
curl -fsSI -H 'Accept-Language: pl-PL,pl;q=0.9,en;q=0.8' http://127.0.0.1:8088/ | grep -i 'Location: /pl/'
```

W Proxy Managerze ustaw **Scheme** `http`, **Forward Hostname / IP** na prywatny adres Alpine i **Forward Port** na `8088`. Certyfikat i przekierowanie HTTPS skonfiguruj w Proxy Managerze. Port `8088` udostępnij w sieci tylko Proxy Managerowi; nie przekierowuj go z routera na Internet. Przyciski pobierania włączaj dopiero po wgraniu zweryfikowanych paczek.

Nginx Proxy Manager obsługuje domenę i certyfikat, a mały prywatny serwer HTTP podaje zawartość `dist/`. Możesz uruchomić zwykły Nginx w istniejącym LXC albo w osobnym kontenerze na tej samej prywatnej sieci Docker co Proxy Manager. Katalog strony zamontuj z prawem odczytu. Do konfiguracji serwera plików użyj [`deploy/nginx-site.conf`](deploy/nginx-site.conf), pomijając linię `Strict-Transport-Security`, jeśli HSTS ustawia Proxy Manager.

W **Hosts → Proxy Hosts → Add Proxy Host** ustaw:

| Pole | Wartość |
| --- | --- |
| Domain Names | Twoja domena strony UPR |
| Scheme | `http` |
| Forward Hostname / IP | Prywatny adres serwera plików albo nazwa kontenera osiągalna z Proxy Managera |
| Forward Port | Port serwera plików, np. `80` |
| SSL | Wybierz lub utwórz certyfikat dla domeny i włącz **Force SSL**. Po sprawdzeniu HTTPS możesz włączyć HSTS w Proxy Managerze. |

Kieruj publiczny DNS do Proxy Managera. Port serwera plików powinien być dostępny dla Proxy Managera w prywatnej sieci. Panel administracyjny Proxy Managera i panel UPR Station pozostają osobnymi usługami.

Po zapisaniu otwórz `https://TWOJA_DOMENA/`, `/en/` i `/pl/`. Poleceniem `curl -I https://TWOJA_DOMENA/` sprawdź, czy przez proxy przechodzą `Content-Security-Policy`, `X-Content-Type-Options` i `Vary: Accept-Language`. Późniejsze aktualizacje treści strony polegają na wymianie zawartości katalogu serwowanego przez prywatny Nginx. Zmiany konfiguracji Nginx wymagają osobnego przeładowania usługi.

## Bezpieczeństwo publikacji

- Wzorcowy vhost zabrania uruchamiania skryptów i osadzania witryny w ramkach. Style i obrazy są pobierane z tej samej domeny. Publikowany HTML nie wczytuje zewnętrznych bibliotek ani zasobów.
- Przed przeładowaniem sprawdź, czy w docelowym vhoście nie ma reguł `proxy_pass`, interpreterów skryptów ani konfiguracji współdzielonej z panelem Proxmox lub UPR Station. Przy dodawaniu własnego `add_header` w sekcji `location` sprawdź, czy Nginx nadal zwraca nagłówki zabezpieczeń z poziomu serwera.
- Konfiguracja TLS należy do istniejącego vhosta. Jeśli używasz ścieżki ACME `/.well-known/acme-challenge/`, obsłuż ją w konfiguracji odnawiania certyfikatu poza tym fragmentem.
- Przed publicznym udostępnieniem pobrań skonfiguruj HTTPS w Proxy Managerze. Sprawdź pliki z zatwierdzonego wydania, porównaj SHA-256 z manifestem wydania i wgraj do katalogu pobrań tylko zweryfikowane artefakty. Zachowuj osobne, wersjonowane ścieżki dla Terminala i Station.
- Nginx serwuje wyłącznie statyczny wynik. Astro i jego zależności instaluj w środowisku budowania, z przypiętym lockfile. Uruchamiaj `npm audit` podczas aktualizacji zależności. Bieżące ostrzeżenia dotyczą narzędzi przetwarzania SVG w drzewie Astro. Witryna używa lokalnych obrazów PNG/WebP i nie przetwarza plików przesłanych przez odwiedzających.

## Zmiana widoczności repozytorium

Po zmianie repozytorium na prywatne Nginx nadal serwuje wdrożony HTML i paczki znajdujące się na własnej domenie. Przed zmianą przenieś lub zastąp publiczne odnośniki do dokumentacji, historii wydań, licencji i odpowiadających źródeł. Obecny instalator Station i sprawdzanie aktualizacji w aplikacji korzystają z GitHuba. Jeśli mają obsługiwać użytkowników bez dostępu do prywatnego repozytorium, przygotuj publiczne źródło metadanych i paczek na swojej domenie. Dane dostępu do prywatnego repozytorium mogą być używane w procesie budowania lub publikacji, poza plikami statycznymi.
