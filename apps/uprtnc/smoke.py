# SPDX-License-Identifier: GPL-3.0-only
"""Verify KISS-to-audio-to-KISS using only the Windows VB-CABLE virtual device."""
from contextlib import contextmanager
import ctypes
from pathlib import Path
import socket
import subprocess
import sys
import time


FRAME = bytes.fromhex("82 A0 A4 A6 40 40 60 9C 60 86 82 98 98 61 03 F0") + b">UPRtnc\xc0\xdb"


def device(capture):
    winmm = ctypes.windll.winmm
    caps = winmm.waveInGetDevCapsW if capture else winmm.waveOutGetDevCapsW
    count = winmm.waveInGetNumDevs() if capture else winmm.waveOutGetNumDevs()
    for index in range(count):
        raw = ctypes.create_string_buffer(84)
        if caps(index, raw, 80 if capture else 84) == 0:
            name = raw.raw[8:72].decode("utf-16-le").rstrip("\0")
            pattern = "CABLE Output (VB-Audio Virtual" if capture else "(VB-Audio Virtual Cabl"
            if pattern in name:
                return index
    raise RuntimeError("The standard VB-CABLE virtual device is required")


def kiss(channel):
    escaped = FRAME.replace(b"\xdb", b"\xdb\xdd").replace(b"\xc0", b"\xdb\xdc")
    return b"\xc0" + bytes([channel << 4]) + escaped + b"\xc0"


@contextmanager
def modem(executable, mode, channel, tx, capture, playback):
    with socket.socket() as reservation:
        reservation.bind(("127.0.0.1", 0))
        port = reservation.getsockname()[1]
    with subprocess.Popen(
        [str(executable), mode, str(capture), str(playback), str(port), str(channel), str(int(tx)), "-", ""],
        stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
    ) as process:
        try:
            for _ in range(40):
                if process.poll() is not None:
                    raise RuntimeError("Modem stopped during startup")
                try:
                    conn = socket.create_connection(("127.0.0.1", port), timeout=0.1)
                    break
                except OSError:
                    time.sleep(0.1)
            else:
                raise RuntimeError("KISS did not start")
            with conn:
                yield conn
        finally:
            try:
                output, _ = process.communicate(timeout=5)
            except subprocess.TimeoutExpired:
                process.kill()
                process.communicate()
                raise RuntimeError("Modem did not stop after EOF")
            if process.returncode:
                raise RuntimeError(output.decode("utf-8", errors="replace"))


def expect_silence(conn):
    conn.settimeout(0.4)
    try:
        if conn.recv(4096):
            raise AssertionError("Unexpected KISS data")
    except TimeoutError:
        return
    raise AssertionError("KISS disconnected")


def test(executable, send, receive, channel, capture, playback):
    with modem(executable, receive, channel, False, capture, playback) as rx:
        with modem(executable, send, 0, True, capture, playback) as tx:
            time.sleep(0.2)
            rx.sendall(kiss(channel))
            tx.sendall(kiss(1))
            expect_silence(rx)
            wire = kiss(0)
            tx.sendall(wire[:5])
            tx.sendall(wire[5:])
            rx.settimeout(5)
            actual = bytearray()
            while len(actual) < len(wire):
                chunk = rx.recv(4096)
                if not chunk:
                    break
                actual.extend(chunk)
            assert actual == kiss(channel), actual.hex(" ")
            expect_silence(rx)
    print(f"{send} -> {receive}, KISS port {channel}: exact frame and RX-only gate OK")


if __name__ == "__main__":
    backend = Path(sys.argv[1]).resolve(strict=True)
    capture = device(True)
    playback = device(False)
    for case in [("bell202", "bell202", 0), ("originate", "answer", 7), ("answer", "originate", 15)]:
        test(backend, *case, capture, playback)
