# Granica TNC

Wymagane równorzędne TCP, Serial/USB i BLE. Propozycja DEC-004 zakłada strumień bajtów dla każdego aktywnego interfejsu. Jeden dekoder KISS na strumień, następnie rozdział po porcie i rodzaju polecenia. Port KISS nie identyfikuje fizycznego adaptera.

W S/T src/kiss.rs L11–50 FEND rozpoczyna i zamyka, FESC DC/DD odtwarza C0/DB. Błędne escape pomija bajt, niedokończone przed FEND odrzuca ramkę. Po 4096 zdekodowanych bajtach łącznie z typem kolejne dane powodują odrzucenie aż do FEND. L52–64 koduje także bajt portu, ważne dla portu 12. W S station.rs L855–874 filtruje polecenie danych i skonfigurowany port. Brak dowodu obsługi ustawiania wszystkich parametrów KISS. FCS przypisano TNC.

S/T transport.rs L14–72, 87–147 łączy TCP lub port szeregowy. L158–214 ogranicza TX do 64 KiB, wznawia częściowy zapis, rozróżnia EOF TCP i brak bajtów Serial. Cztery odczyty po 4096 ograniczają pracę RX. Kopiowanie pozostałej części bufora przy zapisie wymaga pomiaru na SBC.

Proponowany cykl obejmuje stan wyłączony, otwieranie, gotowość, utratę i ponowienie z ograniczonym odstępem. Utrata zamyka dotknięte sesje z wynikiem dla operatora, zeruje dekoder i unieważnia stare dane TX. Nie odtwarzać automatycznie niepewnej transmisji. Oddzielić diagnostykę przyczyny, wieku kolejki, przepełnień i liczby reconnect od treści wiadomości.

Parametry portu, szybkość, profile BLE i dostępność komend konfiguracyjnych sprawdzać per urządzenie. Test wirtualny ma dzielić strumień na dowolnych granicach, opóźniać, powielać i gubić dane oraz odłączać pojedynczy interfejs.

Etap D potwierdził tabelę poleceń [K §4](STANDARDS.md) i [próbę K1](TEST-VECTORS.md). Oddzielić brak emisji parametrów konfiguracyjnych w badanym kodeku od filtrowania ramek przychodzących do hosta. Nie potwierdzono pełnej zgodności urządzeń.
