# UPR Pocket

UPR Pocket alpha07 supports simultaneous direct AX.25 modulo-8 sessions over one KISS TCP or BLE connection, including accepting incoming SABM calls. This experimental Kotlin implementation uses one outstanding I frame per peer. It does not yet support digipeater paths or reliable background operation.

For RT-950 Pro with Ferrite, enable KISS BLE and disconnect other BLE clients. Enter your call and KISS channel, choose BLE Ferrite, tap Szukaj Ferrite BLE and select your device. Check Monitor before transmitting. The experimental FFE0/FFE1 adapter sends 20-byte chunks with 25 ms spacing. Hardware verification is pending.

1. For TCP, in Ustawienia enter your unique callsign and SSID (omit -0), the TNC host, TCP port and KISS channel. Use a trusted network. Tap Połącz TNC. These settings are saved on connection attempt.
2. Check Monitor and MHeard for traffic. In Rozmowy enter a destination and tap Połącz AX.25. Wait for UA before sending a command such as MH 1 on a compatible node. Only transmit where authorized.
3. Use ☰ Sesje → Nowa sesja to call another station. Switch between stations using the drawer. Zakończ sesję closes the selected session. Odłącz TNC drops all sessions.
4. One check means a transport write completed. Two indicate AX.25 acknowledgement by the peer. Neither verifies that a person read the message. Text is UTF-8 with a trailing CR, limited to 255 bytes before CR. Chat history is held in memory.

The APK is built by `.github/workflows/pocket.yml`. No Android Studio is required locally. The first workflow artifact is a debug APK for test phones.
