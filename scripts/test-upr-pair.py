# SPDX-License-Identifier: GPL-3.0-only
"""Two isolated radio_host processes over local TCP KISS, one virtual AX.25 hop."""
import argparse
import heapq
import json
import os
from pathlib import Path
import secrets
import select
import socket
import subprocess
import tempfile
import time
from contextlib import ExitStack
from urllib.parse import urlencode
from urllib.request import Request, build_opener, ProxyHandler

HOST = Path(os.environ.get("UPR_HOST", Path(__file__).resolve().parents[1] /
                           "target/debug/examples/radio_host")).resolve()
http = build_opener(ProxyHandler({}))


class Terminal:
    def __init__(self, stack, call, t1):
        work = Path(stack.enter_context(tempfile.TemporaryDirectory()))
        listener = stack.enter_context(socket.create_server(("127.0.0.1", 0)))
        listener.settimeout(5)
        (work / "data").mkdir()
        (work / "data/station.conf").write_text(
            f"callsign={call}\ninterface_A=127.0.0.1:{listener.getsockname()[1]},0,0,true,Test\n"
            f"t1_ms={t1}\nt3_ms=60000\nwelcome_enabled=false\nbeacon_enabled=false\n"
            "ax25_autonegotiation=false\nax25_modulo_128=false\n"
            + ("" if os.getenv("UPR_LEGACY") else "check_updates=false\n"))
        (work / "data/web.conf").write_text("presence_mode=always\n")
        self.token = secrets.token_hex(32)
        proc = stack.enter_context(subprocess.Popen(
            [str(HOST)], cwd=work, stdout=subprocess.PIPE, text=True,
            env={**os.environ, "STATION_TOKEN": self.token}))
        stack.callback(proc.terminate)
        self.url = proc.stdout.readline().strip().split()[-1]
        assert self.url.startswith("http://127.0.0.1:")
        self.sock = stack.enter_context(listener.accept()[0])
        self.buf = b""
        self.call = call

    def api(self, action="state", **fields):
        req = Request(self.url + "/api/" + action,
                      data=urlencode(fields).encode() if fields else None,
                      headers={"Authorization": "Bearer " + self.token, "X-Station-Request": "1"})
        with http.open(req, timeout=3) as response:
            return json.load(response)

    def session(self):
        return self.api()["sessions"][0]


class Link:
    def __init__(self, stack, t1=1000):
        self.a = Terminal(stack, "ALPHA-1", t1)
        self.b = Terminal(stack, "BRAVO", t1)
        self.peers = {self.a.sock: self.a, self.b.sock: self.b}
        self.queue = []
        self.events = []
        self.start = time.monotonic()
        self.a.api("connect", session=0, interface=0, call=self.b.call, via="DIGI")

    def pump(self, seconds, delay=0.05, drop=None):
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            while self.queue and self.queue[0][0] <= time.monotonic():
                _, _, dest, wire = heapq.heappop(self.queue)
                dest.sock.sendall(wire)
            until = min(end, self.queue[0][0]) if self.queue else end
            for sock in select.select(self.peers, [], [], max(0, until-time.monotonic()))[0]:
                src = self.peers[sock]
                dst = self.b if src is self.a else self.a
                part = sock.recv(4096)
                assert part, "unexpected TCP EOF"
                pieces = (src.buf + part).split(b"\xc0")
                src.buf = pieces.pop()
                for packet in filter(None, pieces):
                    raw = bytearray(packet.replace(b"\xdb\xdc", b"\xc0").replace(b"\xdb\xdd", b"\xdb"))
                    assert raw[0] == 0 and raw[15:21] == bytes(c << 1 for c in b"DIGI  ")
                    assert raw[21] == 0x61
                    now = time.monotonic()
                    ctrl = raw[22]
                    self.events.append((round(now-self.start, 2), src.call, ctrl))
                    if drop and drop(src, ctrl):
                        continue
                    raw[21] |= 128
                    wire = b"\xc0" + raw.replace(b"\xdb", b"\xdb\xdd").replace(b"\xc0", b"\xdb\xdc") + b"\xc0"
                    heapq.heappush(self.queue, (now+delay, len(self.events), dst, wire))


def received(peer):
    return [row["text"] for row in peer.session()["history"] if row["kind"] == "rx"]


def losses():
    with ExitStack() as stack:
        link = Link(stack)
        a, b = link.a, link.b
        link.pump(.6)
        assert [c for _, _, c in link.events] == [63, 115]
        for peer, msg in [(a, "left"), (b, "right")]:
            peer.api("send", session=0, text=msg)
        link.pump(.6, drop=lambda src, c: c & 1 == 0)
        assert not received(a) and not received(b)
        link.pump(2.4)
        assert received(a) == ["right"] and received(b) == ["left"]
        assert a.session()["txAcked"] == b.session()["txAcked"] == 1
        a.api("send", session=0, text="once")
        link.pump(.6, drop=lambda src, c: src is b and c & 15 == 1)
        link.pump(2.4)
        assert received(b) == ["left", "once"]
        assert a.session()["txAcked"] == 2
        print("losses", link.events, flush=True)
        a.sock.shutdown(socket.SHUT_WR)
        time.sleep(.4)
        assert a.session()["state"] == "Idle" and b.session()["state"] == "Connected"
        print("TCP FIN: Idle / Connected", flush=True)


def latency(delay, t1, drop_second_ua=False, drop_first_i=False):
    with ExitStack() as stack:
        link = Link(stack, t1)

        def suppress(src, ctrl):
            if drop_first_i and ctrl & 1 == 0:
                return sum(c & 1 == 0 for _, _, c in link.events) == 1
            return drop_second_ua and ctrl == 115 and sum(
                c == 115 for _, _, c in link.events) == 2
        link.pump(2*delay+.65, delay, suppress)
        a, b = link.a, link.b
        assert a.session()["state"] == "Connected", (link.events, a.session())
        a.api("send", session=0, text="during")
        link.pump(9, delay, suppress)
        print("delay", delay, "base T1", t1, "suppress second UA", drop_second_ua,
              "drop first I", drop_first_i, "frames", [(t, hex(c)) for t, _, c in link.events],
              "received", received(b), "acked", a.session()["txAcked"],
              "queued", a.session()["queued"], flush=True)


def setup_trace(delay, t1, duration):
    with ExitStack() as stack:
        link = Link(stack, t1)
        link.pump(duration, delay)
        print("setup", delay, t1, link.events, link.a.session(), link.b.session())


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--setup", nargs=3, metavar=("ONE_WAY_SECONDS", "T1_MS", "SECONDS"))
    options = parser.parse_args()
    if options.setup:
        delay, t1, duration = options.setup
        setup_trace(float(delay), int(t1), float(duration))
    else:
        losses()
        # Diagnostic experiments, not assertions that resets must persist.
        latency(1.3, 1000)
        latency(1.3, 1000, True)
        latency(1.3, 2000)
        latency(1.3, 1000, drop_first_i=True)
