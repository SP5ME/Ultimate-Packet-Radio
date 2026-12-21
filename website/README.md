# Strona Ultimate Packet Radio

Statyczna strona Astro. Wersja polska działa pod `/`, angielska pod `/en/`. Strona nie potrzebuje procesu Node.js na Nginx.

## Budowanie

Wymagany jest Node.js 24 LTS z npm. Z katalogu `website/` uruchom:

```sh
./scripts/build.sh
ASTRO_TELEMETRY_DISABLED=1 npm run preview
```

Skrypt instaluje zależności zgodnie z `package-lock.json` i buduje katalog `dist/`. Do pracy nad treścią służy `ASTRO_TELEMETRY_DISABLED=1 npm run dev` po instalacji zależności.

## Treść i wydania

- `src/data/copy.ts` zawiera teksty PL i EN, instrukcje i opisy zrzutów.
- `src/data/releases.ts` zawiera wersje obu produktów, listy paczek, historię zmian i ustawienia pobierania. Wersje Terminala i Station aktualizuj niezależnie.
- Zrzuty w `public/screenshots/` pochodzą z rzeczywistych interfejsów UPR Terminal v0.1.7 (`af904a7`) i UPR Station v0.1.8 (`01710c2`) na Linuksie. Sesje zasilono symulowanym KISS TCP i danymi demonstracyjnymi, bez transmisji radiowej. Terminal uruchomiono w Chromium z hostem tego samego runtime’u co aplikacja desktopowa. Logo pochodzi z `crates/upr-runtime/web/ultimatepr-logo.png`.
- Katalog `website/` ma jedną bezpośrednią zależność. Astro udostępnia generator i serwer deweloperski na licencji MIT. Używamy generowania statycznego bez adaptera serwerowego.

Domyślny build ma wyłączone przyciski pobierania i pokazuje przykładowe adresy `https://downloads.upr.example`. Aby włączyć pobieranie z tego samego hosta co strona, najpierw umieść zweryfikowane paczki pod `/var/www/upr-site/downloads/`, wraz z sumami SHA-256 i odpowiadającymi źródłami zgodnie z [zasadami projektu](../docs/BUILD-RELEASE.md). Dla wydań Terminal v0.1.7 i Station v0.1.8 przygotowano [`deploy/fetch-downloads.sh`](deploy/fetch-downloads.sh), który pobiera pliki z opublikowanych wydań i sprawdza każdą sumę SHA-256 przed udostępnieniem katalogu. Skrypt nie nadpisuje istniejącego katalogu `downloads`. Przy kolejnych wydaniach zaktualizuj wersje, nazwy plików i sumy w skrypcie oraz `src/data/releases.ts`.

Po sprawdzeniu plików zbuduj wariant z aktywnymi przyciskami:

```sh
PUBLIC_UPR_DOWNLOADS_ENABLED=true ./scripts/build.sh
```

Wariant ten używa względnych adresów `/downloads/...`, więc działa na prywatnym adresie Alpine i później pod domeną HTTPS. Wgraj zawartość `dist/` bez usuwania katalogu `downloads` z serwera. Przetestuj każdą paczkę z innego komputera, zanim udostępnisz domenę publicznie.

## Ręczne wdrożenie na Nginx

1. Zbuduj stronę i prześlij **zawartość** `dist/` na serwer, np. do `/var/www/upr-site/`. W katalogu głównym muszą znaleźć się `index.html` i `en/index.html`.
2. W istniejącym bloku HTTPS swojej domeny zastosuj [`deploy/nginx-site.conf`](deploy/nginx-site.conf). Plik zawiera dyrektywy dla dedykowanego vhosta, bez certyfikatów i nazwy domeny. Ustaw `root` na katalog z zawartością `dist/`, a konto procesów Nginx pozostaw z prawem odczytu. Do katalogu publicznego przesyłaj tylko wynik budowania.
3. Jeżeli zmieniasz konfigurację Nginx, sprawdź ją przez `nginx -t`, a następnie przeładuj Nginx zgodnie z systemem gościa. Otwórz domenę w przeglądarce i sprawdź trasę angielską `/en/`.
4. Po podpięciu pobrań trzymaj instalatory i źródła poza katalogiem `dist/`, pod osobnym katalogiem lub vhostem pobrań. Dzięki temu kolejna publikacja strony nie nadpisze paczek.

Wdrożenie polega na ręcznym przesyłaniu plików. Ustawienia TLS, DNS i ścieżki dopasuj w istniejącej konfiguracji serwera.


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

Po zapisaniu otwórz `https://TWOJA_DOMENA/` i `/en/`. Poleceniem `curl -I https://TWOJA_DOMENA/` sprawdź, czy przez proxy przechodzą `Content-Security-Policy` i `X-Content-Type-Options`. Późniejsze aktualizacje strony polegają na wymianie zawartości katalogu serwowanego przez prywatny Nginx.

## Bezpieczeństwo publikacji

- Wzorcowy vhost zabrania uruchamiania skryptów i osadzania witryny w ramkach. Style i obrazy są pobierane z tej samej domeny. Publikowany HTML nie wczytuje zewnętrznych bibliotek ani zasobów.
- Przed przeładowaniem sprawdź, czy w docelowym vhoście nie ma reguł `proxy_pass`, interpreterów skryptów ani konfiguracji współdzielonej z panelem Proxmox lub UPR Station. Przy dodawaniu własnego `add_header` w sekcji `location` sprawdź, czy Nginx nadal zwraca nagłówki zabezpieczeń z poziomu serwera.
- Konfiguracja TLS należy do istniejącego vhosta. Jeśli używasz ścieżki ACME `/.well-known/acme-challenge/`, obsłuż ją w konfiguracji odnawiania certyfikatu poza tym fragmentem.
- Przed publicznym udostępnieniem pobrań skonfiguruj HTTPS w Proxy Managerze. Sprawdź pliki z zatwierdzonego wydania, porównaj SHA-256 z manifestem wydania i wgraj do katalogu pobrań tylko zweryfikowane artefakty. Zachowuj osobne, wersjonowane ścieżki dla Terminala i Station.
- Nginx serwuje wyłącznie statyczny wynik. Astro i jego zależności instaluj w środowisku budowania, z przypiętym lockfile. Uruchamiaj `npm audit` podczas aktualizacji zależności. Bieżące ostrzeżenia dotyczą narzędzi przetwarzania SVG w drzewie Astro. Witryna używa lokalnych obrazów PNG/WebP i nie przetwarza plików przesłanych przez odwiedzających.

## Zmiana widoczności repozytorium

Po zmianie repozytorium na prywatne Nginx nadal serwuje wdrożony HTML i paczki znajdujące się na własnej domenie. Przed zmianą przenieś lub zastąp publiczne odnośniki do dokumentacji, historii wydań, licencji i odpowiadających źródeł. Obecny instalator Station i sprawdzanie aktualizacji w aplikacji korzystają z GitHuba. Jeśli mają obsługiwać użytkowników bez dostępu do prywatnego repozytorium, przygotuj publiczne źródło metadanych i paczek na swojej domenie. Dane dostępu do prywatnego repozytorium mogą być używane w procesie budowania lub publikacji, poza plikami statycznymi.
