# Porównanie źródeł Rust

Stan według REFERENCES. Porównanie bajtowe, liczby oznaczają wiersze. Brak pliku oznaczono kreską.

Moduł | Station | Terminal | Wynik
---|---:|---:|---
desktop/src/autostart.rs | – | 151 | jeden produkt
desktop/src/main.rs | – | 513 | jeden produkt
desktop/src/settings.rs | – | 370 | jeden produkt
src/auth.rs | 170 | 170 | identyczne
src/automation.rs | 500 | 500 | identyczne
src/ax25.rs | 411 | 411 | identyczne
src/config.rs | 1044 | 1046 | różne
src/digipeat.rs | 76 | 76 | identyczne
src/history.rs | 132 | 132 | identyczne
src/http.rs | 592 | 541 | różne
src/i18n.rs | 195 | 195 | identyczne
src/json.rs | 30 | 30 | identyczne
src/kiss.rs | 88 | 88 | identyczne
src/lib.rs | 36 | 33 | różne
src/link.rs | 1317 | 1317 | identyczne
src/mailbox.rs | 789 | 789 | identyczne
src/main.rs | 20 | – | jeden produkt
src/mheard.rs | 376 | 376 | identyczne
src/mqtt.rs | 119 | – | jeden produkt
src/runtime.rs | 346 | 219 | różne
src/serial.rs | 67 | 67 | różne
src/station.rs | 2080 | 1750 | różne
src/station_events.rs | 341 | 351 | różne
src/statistics.rs | 294 | 294 | identyczne
src/storage.rs | 139 | 139 | identyczne
src/telegram.rs | 362 | – | jeden produkt
src/transfers.rs | 562 | 562 | identyczne
src/transport.rs | 439 | 439 | identyczne
src/update.rs | 228 | – | jeden produkt
src/web_config.rs | 323 | 323 | różne
src/yapp.rs | 224 | 224 | identyczne
tests/automation.rs | 310 | 310 | identyczne
tests/link.rs | 551 | 551 | identyczne
tests/runtime.rs | 195 | 140 | różne
