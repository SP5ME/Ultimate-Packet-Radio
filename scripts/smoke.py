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
        listeners = []
        for _ in range(2):
            listener = stack.enter_context(socket.socket())
            listener.bind((HOST, 0))
            listener.listen(2)
            listener.settimeout(TIMEOUT)
            listeners.append(listener)
        station = stack.enter_context(launch(directory, "station"))
        terminal = stack.enter_context(launch(directory, "terminal"))
        peers = {}
        for app, call in [(station, "LOCAL"), (terminal, "REMOTE")]:
            config = (f"callsign={call}\n"
                      f"interface_VHF={HOST}:{listeners[0].getsockname()[1]},0,0,true,Radio\n"
                      f"interface_UHF={HOST}:{listeners[1].getsockname()[1]},12,1,true,Radio2\n"
                      "welcome_enabled=false\ngoodbye_enabled=false\n")
            app.request(action="config/save", text=config)
            for listener in listeners:
                peer = stack.enter_context(listener.accept()[0])
                peer.settimeout(TIMEOUT)
                if app is station:
                    peers[listener] = peer
                else:
                    other = peers.pop(listener)
                    peers[peer] = other
                    peers[other] = peer

        def until(stage, ready):
            # Forward raw socket chunks only. Never synthesize AX.25 responses.
            deadline = time.monotonic() + TIMEOUT
            while time.monotonic() < deadline:
                readable, _, _ = select.select(list(peers), [], [], 0.025)
                for source in readable:
                    data = source.recv(8192)
                    if not data:
                        raise ConnectionError(f"KISS socket closed during {stage}")
                    peers[source].sendall(data)
                if ready(station.request(), terminal.request()):
                    return
            raise TimeoutError(stage)

        until("online", lambda a, b: all(len(s["interfaces"]) == 2 and all(i["online"] for i in s["interfaces"]) for s in (a,b)))
        station.request(action="connect", call="REMOTE", interface=0, session=0)
        until("connect", lambda a, b: connected(a, "REMOTE") and connected(b, "LOCAL"))
        station.request(action="send", session=0, text="station to terminal")
        until("terminal receive", lambda a, b: received(b, "LOCAL", "station to terminal"))
        terminal.request(action="send", session=0, text="terminal to station")
        until("station receive", lambda a, b: received(a, "REMOTE", "terminal to station"))
        until("AX.25 acknowledgment", lambda a, b: all(
            s["sessions"][0]["txAcked"] >= 1 and s["interfaces"][0]["writtenFrames"] > 0
            for s in (a, b)))
        station.request(action="connect", call="REMOTE", interface=1, session=1)
        until("second TNC", lambda a, b: all(
            s["sessions"][1]["state"] == "Connected" and s["sessions"][1]["interface"] == 1
            for s in (a, b)))
        terminal.request(action="disconnect", session=0)
        until("isolated disconnect", lambda a, b: all(
            s["sessions"][0]["state"] == "Idle" and s["sessions"][1]["state"] == "Connected"
            for s in (a, b)))
        station.request(action="send", session=1, text="second channel")
        until("isolated data", lambda a, b: received(b, "LOCAL", "second channel")
              and a["sessions"][1]["txAcked"] >= 1)
        terminal.request(action="disconnect", session=1)
        until("disconnect", lambda a, b: all(s["state"] == "Idle" for s in a["sessions"] + b["sessions"]))
    print("Station <-> Terminal: two TNCs, parallel sessions, bidirectional data, ACK and disconnect passed")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    smoke(Path(sys.argv[1]).resolve())
