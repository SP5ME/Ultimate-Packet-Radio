# UPR Pocket

UPR Pocket alpha06 supports simultaneous outgoing direct AX.25 modulo-8 sessions over one KISS TCP socket. This experimental Kotlin implementation uses one outstanding I frame per peer. It does not yet support incoming calls, digipeater paths, BLE or reliable background operation.

1. In Ustawienia enter your unique callsign and SSID (omit -0), the TNC host, TCP port and KISS channel. Use a trusted network. Tap Połącz TNC. These settings are saved on connection attempt.
2. Check Monitor and MHeard for traffic. In Rozmowy enter a destination and tap Połącz AX.25. Wait for UA before sending a command such as MH 1 on a compatible node. Only transmit where authorized.
3. Use ☰ Sesje → Nowa sesja to call another station. Switch between stations using the drawer. Zakończ sesję closes the selected session. Odłącz TNC drops all sessions.
4. One check means a TCP write completed. Two indicate AX.25 acknowledgement by the peer. Neither verifies that a person read the message. Text is UTF-8 with a trailing CR, limited to 255 bytes before CR. Chat history is held in memory.

The APK is built by `.github/workflows/pocket.yml`. No Android Studio is required locally. The first workflow artifact is a debug APK for test phones.
