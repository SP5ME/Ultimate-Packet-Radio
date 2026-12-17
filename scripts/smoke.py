# SPDX-License-Identifier: GPL-3.0-only
"""Run both local UPR products against a loopback KISS cable, without radio I/O.

Usage: python3 scripts/smoke.py target/debug
"""
import json
import os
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
            "Content-Type": "application/json",
        }

    def request(self, **command):
        # Direct loopback only. No proxy lookup, redirects or token logging.
        client = HTTPConnection(HOST, self.port, timeout=6)
        action = command.get("action", "state")
        try:
            if command:
                client.request("POST", "/api/command", json.dumps(command), self.headers)
            else:
                client.request("GET", "/api/state", headers=self.headers)
            response = client.getresponse()
            body = response.read()
            if not 200 <= response.status < 300:
                raise RuntimeError(f"{self.product} {action}: HTTP {response.status}")
            if not command:
                state = json.loads(body)
                if state["product"] != self.product:
                    raise RuntimeError("Unexpected product")
                return state
        finally:
            client.close()


@contextmanager
def launch(directory, product):
    exe = directory / ("upr-" + product + (".exe" if os.name == "nt" else ""))
    with TemporaryDirectory() as work, subprocess.Popen(
        [str(exe)], cwd=work, env=dict(os.environ, UPR_NO_OPEN="1"),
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
            match = re.fullmatch(product + r" http://127\.0\.0\.1:(\d+)/#token=([0-9a-f]{64})", line.strip())
            if not match:
                raise RuntimeError(f"Invalid {product} startup line")
            yield Console(product, int(match[1]), match[2])
        finally:
            if process.poll() is None:
                process.kill()
            process.wait(timeout=TIMEOUT)


def connected(state, remote):
    return any(s["remote"] == remote and s["state"] == "connected" for s in state["sessions"])


def received(state, remote, text):
    return any(e["remote"] == remote and e["kind"] == "message" and e["text"] == text
               for e in state["log"])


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
            app.request(action="configure", call=call, kind="tcp", port=0, baud=9600,
                        endpoint=f"{HOST}:{listener.getsockname()[1]}")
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

        until("online", lambda a, b: a["status"] == b["status"] == "online")
        station.request(action="connect", remote="REMOTE")
        until("connect", lambda a, b: connected(a, "REMOTE") and connected(b, "LOCAL"))
        station.request(action="send", remote="REMOTE", text="station to terminal")
        until("terminal receive", lambda a, b: received(b, "LOCAL", "station to terminal"))
        terminal.request(action="send", remote="LOCAL", text="terminal to station")
        until("station receive", lambda a, b: received(a, "REMOTE", "terminal to station"))
        terminal.request(action="disconnect", remote="LOCAL")
        until("disconnect", lambda a, b: not a["sessions"] and not b["sessions"])
    print("Station <-> Terminal: KISS TCP connect, two-way messages and disconnect passed")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    smoke(Path(sys.argv[1]).resolve())
