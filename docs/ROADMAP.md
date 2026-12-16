# Kolejność rozwoju po akceptacji A–D

1. **Zakończono dokumentację A–D.** SP5ME zatwierdził [kierunki](REGISTER.md), w tym wariant B. Weryfikować prawa przed każdym importem i prowadzić VERIFY-001 równolegle z jednoznacznymi elementami protokołów.
2. **[Pierwsze zadanie programistyczne](FIRST-TASK.md).** W przeglądzie w PR #2. Workspace, GitHub Actions, kodeki, niezależne wektory i działający przykład wirtualnego łącza.
3. **Maszyny stanów.** Po osobnym zleceniu wdrażać [profil AX.25](AX25-PROFILE.md) z kontrolowanym czasem i testami wielosesyjnymi. Rozstrzygnąć kwestie sporne przed wdrożeniem danego mechanizmu.
4. **Transporty.** Wirtualne TNC, TCP i Serial/USB, odtwarzanie utraty i przepełnienia. Następnie porównanie bibliotek BLE, wybór DEC-005, testy profili i Ferrite. Sprawdzać współpracę z niezależnym stosem od pierwszej działającej sesji.
5. **Engine i usługi.** Integracja wielu interfejsów, polityki sesji, MailBox, MHeard, YAPP i automatyki zgodnie z zatwierdzonym zakresem. Powtórzyć COMP, sprawdzić dane i koszt na SBC.
6. **Station, następnie Terminal.** Potwierdzić bezpieczeństwo, konfigurację i retencję przed uruchomieniem usługi. Wybrać GUI po próbach. Każdy produkt budować niezależnie.
7. **Kwalifikacja wydań.** Macierze urządzeń, systemów i interoperacyjności, testy długotrwałe, instalacja oraz powrót do poprzedniej wersji. Pakowanie i publikacja dopiero po odrębnej zgodzie właściciela.
