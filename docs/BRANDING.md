# Tożsamość i języki

Zachować Ultimate Packet Radio, UPR, UPR Station i UPR Terminal. Obie kopie ultimatepr-logo.png mają SHA-256 8b7c5821b2c5b157d1e66940973853148a1f62d476a6a36a1aef51e6e08882b6. Inwentarz obejmuje też ultimatepr-station-icon.png i .ico, web/icons.svg oraz web/icons. W S web/app.css L1 stosuje tło #f4f5f1, tekst #202b26, zieleń #426a46 i akcent #d7edb4. Sprawdzić kontrast, skalowanie, rozróżnienie ikon produktów i prawa do dystrybucji.

Starsza nazwa ultimatepr-station pozostaje m.in. w manifeście T. T desktop/tauri.conf.json L3–5 łączy nazwę UPR Terminal z org.ultimatepr.station. Zmiana identyfikatora może utrudnić aktualizację i odnalezienie danych. DEC-011 wymaga próby migracyjnej.

S/T languages/en.lang i pl.lang oraz web/lang/en.json i pl.json tworzą dwa katalogi tłumaczeń. i18n.rs L162–195 testuje zastępowanie, fallback i zewnętrzny język. T desktop/src/main.rs L309–313 zawiera polskie etykiety menu. Uwzględnić też natywne menu i powiadomienia w testach lokalizacji.

Propozycja DEC-008 przewiduje wspólne słownictwo i zasoby po audycie licencji. Dodać katalog próbnego języka bez rekompilacji, sprawdzić brakujący klucz, symbole zastępcze, długi tekst i UTF-8. Osobno ocenić operatora przy monitorze Terminala i administratora w przeglądarce Station.

Obowiązuje [LOCALIZATION](LOCALIZATION.md). Wybór Tauri nie jest warunkiem wspólnych tłumaczeń. Angielski pełni rolę języka bazowego, domyślnego i zastępczego w każdym produkcie.
