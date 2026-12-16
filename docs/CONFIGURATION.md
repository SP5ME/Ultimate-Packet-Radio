# Konfiguracja — wymagania i migracja

S src/config.rs L88–151 ma znacznik konfiguracji początkowej, L182–237 migrację i parser. web_config.rs L61–211 oddziela ustawienia WWW. T zachowuje część dawnych kluczy ze względu na zgodność. Nie przyjmować zgodności formatów wyłącznie na podstawie wspólnej historii.

Propozycja DEC-007 wydziela znak i SSID, listę identyfikatorów TNC, port KISS, parametry transportu i politykę AX.25. Opcje produktu i odniesienia do sekretów należą do adaptera. Sprawdzić znak, unikalność interfejsów, port 0–15, osiągalne limity kolejek i kompletność konfiguracji. Nieznany profil BLE ani błędna konfiguracja nie mogą prowadzić do TX.

Migrator po zatwierdzeniu powinien rozpoznać wersję, pokazać pomijane klucze i konflikt, zabezpieczyć oryginał, zweryfikować nową konfigurację przed aktywacją i umożliwić powrót. Odróżnić brak wartości od jawnego wyłączenia. Nie zmieniać aktywnej drogi radiowej w połowie sesji bez decyzji operatora. Próby obejmują powtórzenie importu, błąd zapisu, starsze wl2k_* i nieobsługiwane opcje Station w Terminalu.
