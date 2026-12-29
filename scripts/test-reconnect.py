# SPDX-License-Identifier: GPL-3.0-only
"""Run with Playwright and Chromium after building the Terminal radio_host example."""
import select
import socket
import json
import os
from pathlib import Path
import secrets
import shutil
import subprocess
import tempfile

from playwright.sync_api import Error as PlaywrightError, expect, sync_playwright


root = Path(__file__).resolve().parents[1]
host = root / "target/debug/examples/radio_host"
token = secrets.token_hex(32)
bridge = (root / "apps/desktop/src/bridge.js").read_text(encoding="utf-8")
with tempfile.TemporaryDirectory() as work, sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("google-chrome") or shutil.which("chromium"))
    page = browser.new_page()
    errors = []
    page.on("pageerror", lambda error: errors.append(error))
    listener = socket.create_server(("127.0.0.1", 0))
    listener.settimeout(5)
    port = listener.getsockname()[1]
    data = Path(work) / "data"
    data.mkdir()
    (data / "station.conf").write_text(
        f"check_updates=false\ncallsign=TEST-1\ninterface_A=127.0.0.1:{port},0,0,true,Test\n"
        f"interface_B=127.0.0.1:{port},0,0,false,Disabled\n"
    )
    proc = subprocess.Popen(
        [str(host)], cwd=work, stdout=subprocess.PIPE, text=True,
        env={**os.environ, "STATION_TOKEN": token},
    )
    try:
        url = proc.stdout.readline().strip().split()[-1]
        page.add_init_script(script=bridge.replace(
            "__UPR_ORIGIN__", json.dumps(url)
        ).replace("__UPR_BEARER__", json.dumps(token)))
        page.goto(url)
        page.wait_for_selector("#server-light.online")
        page.evaluate("showView('settings')")
        expect(page.locator("#settings-updates")).not_to_be_checked()
        assert "check_updates=false" in page.evaluate("settingsConfigText()")
        # Simulate the asynchronous release result while settings are open.
        def newer_release(route):
            response = route.fetch()
            snapshot = response.json()
            assert snapshot["update"] is None
            snapshot["update"] = dict(id="fixture", current="0.1.5", latest="0.1.6",
                                      file="UPR-Terminal-Windows-x64-setup.exe")
            try:
                # Long-polling can leave an in-flight state request behind while
                # the page changes view. Playwright may then report that another
                # handler already completed this route during page teardown.
                route.fulfill(response=response, json=snapshot)
            except PlaywrightError as error:
                if "already handled" not in str(error):
                    raise

        page.route("**/api/state", newer_release)
        page.evaluate("loadLanguage('pl')")
        notice = page.locator("#update-notice")
        expect(notice).to_contain_text("Dostępna aktualizacja")
        asset = ("https://github.com/SP5ME/Ultimate-Packet-Radio/releases/download/"
                 "v0.1.6/UPR-Terminal-Windows-x64-setup.exe")
        # Intercept the download before it leaves the test browser.
        page.context.route(asset, lambda route: route.fulfill(status=204))
        with page.context.expect_event("request", predicate=lambda r: r.url == asset, timeout=4000):
            notice.get_by_text("Pobierz", exact=True).click()
        page.evaluate("loadLanguage('en')")
        expect(notice).to_contain_text("Update available")
        notice.get_by_text("Close", exact=True).click()
        with page.expect_response("**/api/state"):
            page.evaluate("showView('terminal')")
        expect(notice).to_have_count(0)
        page.unroute("**/api/state", newer_release)
        page.evaluate("showView('interfaces')")
        peer, _ = listener.accept()
        peer.settimeout(5)
        for lang, label in [("pl", "Połącz ponownie"), ("en", "Reconnect")]:
            page.evaluate("lang=>loadLanguage(lang)", lang)
            message = page.evaluate("""interfaceErrorText('BLE startup: Error: "GATT discovery: device not found"')""")
            assert message == ("Uruchamianie BLE: Wykrywanie usług GATT: Nie znaleziono urządzenia"
                               if lang == "pl" else "BLE startup: GATT discovery: device not found")
            button = page.get_by_role("button", name=label + " · A")
            expect(button).to_be_visible()
            expect(page.get_by_role("button", name=label + " · B")).to_be_disabled()
            button.click(timeout=5000)
            assert peer.recv(1) == b""
            peer.close()
            peer, _ = listener.accept()
            peer.settimeout(5)
        # Real web client and KISS stream. Emulate the addressed station
        # independently of the Rust encoder (AX.25 v2.2 §4.3.3.8).
        page.evaluate("showView('terminal')")
        expect(page.locator("#interfaces .online")).to_have_count(1)
        expect(page.locator("#connect-open + #ping-open + #beacon")).to_be_visible()
        def address(call, flags):
            return bytes(ord(c) << 1 for c in call.ljust(6)) + bytes([flags])

        # Independent UI vector heard on a station with local MailBox disabled.
        beacon = (address("MAIL", 0xe0) + address("BBS", 0x70)
                  + address("DIGI", 0xe3) + b"\x03\xf0Poczta dla: TEST")
        for _ in range(2):
            peer.sendall(b"\xc0\x00" + beacon + b"\xc0")
        announcement = page.locator("#mail-announcements")
        expect(announcement).to_contain_text("BBS-8")
        page.wait_for_function("""() => state.snapshot.notifications.filter(
            n=>n.kind==='mailbox' && n.body==='BBS-8').length===1""")
        announcement.get_by_role("button", name="Connect to BBS").click()
        expect(page.locator("#connect-call")).to_have_value("BBS-8")
        expect(page.locator("#connect-via")).to_have_value("DIGI-1")
        page.locator("#connect-dialog [data-close]").first.click()
        page.locator("#ping-open").click(timeout=3000)
        for field in ("ping-call", "ping-via", "connect-call", "connect-via", "settings-callsign"):
            inputs = page.locator(f"#{field}").all()
            assert inputs and all(not item.get_attribute("placeholder") for item in inputs), field
        page.locator("#ping-call").fill("PEER-2")
        page.locator("#ping-via").fill("DIGI-1")
        page.locator("#ping-start").click()
        def read_probe():
            wire = bytearray()
            while len(wire) < 3 or wire[-1] != 192:
                chunk = peer.recv(256)
                assert chunk
                wire.extend(chunk)
            assert wire[:2] == b"\xc0\x00"
            return wire[2:-1].replace(b"\xdb\xdc", b"\xc0").replace(b"\xdb\xdd", b"\xdb")

        data = read_probe()
        assert data[:22] == (address("PEER", 0xe4) + address("TEST", 0x62)
                             + address("DIGI", 0x63) + b"\xf3")
        assert len(data) == 30
        reply = (address("TEST", 0x62) + address("PEER", 0xe4)
                 + address("DIGI", 0xe3) + b"\xf3" + data[22:])
        peer.sendall(b"\xc0\x00" + reply.replace(b"\xdb", b"\xdb\xdd").replace(b"\xc0", b"\xdb\xdc") + b"\xc0")
        expect(page.locator("#ping-output")).to_contain_text("Verified echoes 1/1")
        page.locator("#ping-call").fill("TEST-1")
        page.locator("#ping-via").fill("")
        page.locator("#ping-start").click()
        expect(page.locator("#ping-output")).to_contain_text("Enter a digi path")
        page.locator("#ping-via").fill("DIGI-1 DIGI-2")
        page.locator("#ping-start").click()
        probe = read_probe()
        assert probe[:29] == (address("TEST", 0xe2) + address("TEST", 0x62)
                              + address("DIGI", 0x62) + address("DIGI", 0x65) + b"\xf3")
        def inject(frame):
            peer.sendall(b"\xc0\x00" + frame.replace(b"\xdb", b"\xdb\xdd").replace(b"\xc0", b"\xdb\xdc") + b"\xc0")

        inject(probe)
        probe[20] |= 128
        inject(probe)
        probe[27] |= 128
        stale = probe.copy()
        stale[-1] ^= 1
        inject(stale)
        page.wait_for_timeout(900)
        expect(page.locator("#ping-start")).to_be_disabled()
        inject(probe)
        expect(page.locator("#ping-output")).to_contain_text("Verified returns 1/1")
        assert not select.select([peer], [], [], 0.3)[0]
        assert page.evaluate("state.snapshot.sessions.every(s=>s.state==='Idle')")
        page.locator("#ping-dialog [data-close]").click()
        peer.close()
        assert not errors, errors
    finally:
        listener.close()
        proc.terminate()
        proc.wait(timeout=10)
        browser.close()
