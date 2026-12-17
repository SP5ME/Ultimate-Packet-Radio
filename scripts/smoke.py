# SPDX-License-Identifier: GPL-3.0-only
"""Run both local UPR products against a loopback KISS cable, without radio I/O.

Usage: python3 scripts/smoke.py target/debug
"""
import json
import os
import secrets
from urllib.parse import urlencode
import re
import select
import socket
import subprocess
import sys
import time
from contextlib import ExitStack, contextmanager
from http.client import HTTPConnection
from pathlib import Path
from queue import Empty, Queue
from tempfile import TemporaryDirectory
from threading import Thread

HOST = "127.0.0.1"
TIMEOUT = 15


class Console:
    def __init__(self, product, port, token):
        self.product = product
        self.port = port
        self.headers = {
            "Authorization": "Bearer " + token,
            "Origin": f"http://{HOST}:{port}",
            "Content-Type": "application/x-www-form-urlencoded",
            "X-Station-Request": "1",
        }

    def request(self, **command):
        # Direct loopback only. No proxy lookup, redirects or token logging.
        client = HTTPConnection(HOST, self.port, timeout=6)
        action = command.get("action", "state")
        try:
            if command:
                client.request("POST", "/api/" + command.pop("action"), urlencode(command), self.headers)
            else:
                client.request("GET", "/api/state", headers=self.headers)
            response = client.getresponse()
            body = response.read()
            if not 200 <= response.status < 300:
                raise RuntimeError(f"{self.product} {action}: HTTP {response.status}")
            if not command:
                return json.loads(body)
        finally:
            client.close()


@contextmanager
def launch(directory, product):
    token = secrets.token_hex(32)
    exe = "upr-station" if product == "station" else "examples/radio_host"
    args = [str(directory / (exe + (".exe" if os.name == "nt" else "")))]
    if product == "station":
        args += ["--bind", HOST + ":0"]
    with TemporaryDirectory() as work, subprocess.Popen(
        args, cwd=work, env=dict(os.environ, STATION_TOKEN=token),
        stdout=subprocess.PIPE, text=True, encoding="utf-8"
    ) as process:
        try:
            # Pipes are not selectable on Windows. Bound startup even if no URL appears.
            lines = Queue()
            Thread(target=lambda: lines.put(process.stdout.readline(256)), daemon=True).start()
            try:
                line = lines.get(timeout=TIMEOUT)
            except Empty:
                raise TimeoutError(f"{product} startup") from None
            match = re.fullmatch(r"UPR (?:Station|radio): http://127\.0\.0\.1:(\d+)", line.strip())
            if not match:
                raise RuntimeError(f"Invalid {product} startup line")
            yield Console(product, int(match[1]), token)
        finally:
            if process.poll() is None:
                process.kill()
            process.wait(timeout=TIMEOUT)


def connected(state, remote):
    return any(s["call"] == remote and s["state"] == "Connected" for s in state["sessions"])


def received(state, remote, text):
    return any(s["call"] == remote and e["kind"] == "rx" and e["text"] == text
               for s in state["sessions"] for e in s["history"])


def smoke(directory):
    with ExitStack() as stack:
        listener = stack.enter_context(socket.socket())
        listener.bind((HOST, 0))
        listener.listen(2)
        listener.settimeout(TIMEOUT)
        station = stack.enter_context(launch(directory, "station"))
        terminal = stack.enter_context(launch(directory, "terminal"))
        peers = []
        for app, call in [(station, "LOCAL"), (terminal, "REMOTE")]:
            config = (f"callsign={call}\ninterface_VHF={HOST}:{listener.getsockname()[1]},0,0,true,Radio\n"
                      "welcome_enabled=false\ngoodbye_enabled=false\n")
            app.request(action="config/save", text=config)
            peer = stack.enter_context(listener.accept()[0])
            peer.settimeout(TIMEOUT)
            peers.append(peer)

        def until(stage, ready):
            # Forward raw socket chunks only. Never synthesize AX.25 responses.
            deadline = time.monotonic() + TIMEOUT
            while time.monotonic() < deadline:
                readable, _, _ = select.select(peers, [], [], 0.025)
                for source in readable:
                    data = source.recv(8192)
                    if not data:
                        raise ConnectionError(f"KISS socket closed during {stage}")
                    peers[1 - peers.index(source)].sendall(data)
                if ready(station.request(), terminal.request()):
                    return
            raise TimeoutError(stage)

        until("online", lambda a, b: all(s["interfaces"] and s["interfaces"][0]["online"] for s in (a,b)))
        station.request(action="connect", call="REMOTE", interface=0, session=0)
        until("connect", lambda a, b: connected(a, "REMOTE") and connected(b, "LOCAL"))
        station.request(action="send", session=0, text="station to terminal")
        until("terminal receive", lambda a, b: received(b, "LOCAL", "station to terminal"))
        terminal.request(action="send", session=0, text="terminal to station")
        until("station receive", lambda a, b: received(a, "REMOTE", "terminal to station"))
        terminal.request(action="disconnect", session=0)
        until("disconnect", lambda a, b: all(s["state"] == "Idle" for s in a["sessions"] + b["sessions"]))
    print("Station <-> Terminal: KISS TCP connect, two-way messages and disconnect passed")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    smoke(Path(sys.argv[1]).resolve())
