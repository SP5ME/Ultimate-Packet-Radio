# SPDX-License-Identifier: GPL-3.0-only
"""Run with Playwright and Chromium after building the Terminal radio_host example."""
import socket
import json
import os
from pathlib import Path
import secrets
import shutil
import subprocess
import tempfile

from playwright.sync_api import expect, sync_playwright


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
        f"callsign=TEST-1\ninterface_A=127.0.0.1:{port},0,0,true,Test\n"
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
        peer.close()
        assert not errors, errors
    finally:
        listener.close()
        proc.terminate()
        proc.wait(timeout=10)
        browser.close()
