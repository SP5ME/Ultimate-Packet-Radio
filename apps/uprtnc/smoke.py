# SPDX-License-Identifier: GPL-3.0-only
"""Verify PCM RX to KISS without transmitting or using the microphone."""
import array
import math
import os
from pathlib import Path
import random
import socket
import subprocess
import sys
import tempfile
import time
import wave


RATE = 48000
FRAME = bytes.fromhex("82 A0 A4 A6 40 40 60 9C 60 86 82 98 98 61 03 F0") + b">UPRtnc\xc0\xdb"
FLAG = [0, 1, 1, 1, 1, 1, 1, 0]


def samples(payload, baud, mark, space, bad_fcs=False):
    crc = 0xFFFF
    for octet in payload:
        crc ^= octet
        for _ in range(8):
            crc = (crc >> 1) ^ (0x8408 if crc & 1 else 0)
    crc ^= 0xFFFF ^ int(bad_fcs)
    data = []
    ones = 0
    for octet in payload + crc.to_bytes(2, "little"):
        for shift in range(8):
            bit = (octet >> shift) & 1
            data.append(bit)
            ones = ones + 1 if bit else 0
            if ones == 5:
                data.append(0)
                ones = 0
    pcm = array.array("h")
    tone = 1
    phase = 0.0
    for bit in FLAG * 48 + data + FLAG * 12:
        if bit == 0:
            tone ^= 1
        delta = math.tau * (mark if tone else space) / RATE
        for _ in range(RATE // baud):
            pcm.append(int(12500 * math.sin(phase)))
            phase = (phase + delta) % math.tau
    return pcm.tobytes() + bytes(RATE // 2)


def connect(port, process):
    until = time.monotonic() + 8
    while time.monotonic() < until and process.poll() is None:
        try:
            return socket.create_connection(("127.0.0.1", port), timeout=0.25)
        except OSError:
            time.sleep(0.1)
    raise RuntimeError("KISS TCP did not start")


def generated_pcm(generator, work, baud, mark, space):
    message = Path(work) / "message.txt"
    message.write_bytes(b"N0CALL>APRS:>UPRtnc TX test")
    wav = Path(work) / "tx.wav"
    env = dict(os.environ)
    if baud == 300:
        env["UPRTNC_BELL103"] = "originate" if mark == 1270 else "answer"
        mark, space = (2225, 2025) if mark == 1270 else (1270, 1070)
    subprocess.run(
        [str(generator), "-B", str(baud), "-m", str(mark), "-s", str(space), "-r", str(RATE),
         "-o", str(wav), str(message)],
        check=True, stdout=subprocess.DEVNULL, env=env, timeout=5,
    )
    with wave.open(str(wav), "rb") as audio:
        assert (audio.getframerate(), audio.getnchannels(), audio.getsampwidth()) == (RATE, 1, 2)
        return audio.readframes(audio.getnframes()) + bytes(RATE // 2)


def read_frame(client, suffix):
    received = bytearray()
    while len(received) < 2048:
        chunk = client.recv(4096)
        if not chunk:
            break
        received.extend(chunk)
        completed = received.split(b"\xc0")[1:-1]
        if any(frame.endswith(suffix) for frame in completed):
            return completed
    raise AssertionError(f"Expected KISS data, received {received.hex(' ')}")


def test(executable, generator, baud, mark, space, channel):
    with tempfile.TemporaryDirectory() as work:
        config = Path(work) / "direwolf.conf"
        for port in random.sample(range(20000, 49152), 30):
            with socket.socket() as reservation:
                try:
                    reservation.bind(("127.0.0.1", port))
                    break
                except OSError:
                    continue
        else:
            raise RuntimeError("No free TCP port for the test")
        config.write_text(
            f"ADEVICE stdin default\nARATE {RATE}\nACHANNELS 1\n"
            f"MODEM {baud} {mark}:{space}\nFIX_BITS 0\nAGWPORT 0\nDNSSD 0\nKISSPORT 0\nKISSPORT {port}\n",
            encoding="ascii",
        )
        env = dict(os.environ, UPRTNC_ENABLE_TX="0", UPRTNC_KISS_CHANNEL=str(channel))
        env.pop("UPRTNC_MANAGED", None)
        with subprocess.Popen(
            [str(executable), "-t", "0", "-c", config.name], cwd=work,
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env=env,
        ) as process:
            try:
                with connect(port, process) as client:
                    client.settimeout(4)
                    process.stdin.write(samples(FRAME, baud, mark, space, bad_fcs=True))
                    process.stdin.write(samples(FRAME, baud, mark, space))
                    process.stdin.flush()
                    expected = bytes([channel << 4]) + FRAME.replace(b"\xdb", b"\xdb\xdd").replace(b"\xc0", b"\xdb\xdc")
                    assert [frame for frame in read_frame(client, expected) if frame] == [expected]
                    client.settimeout(0.3)
                    try:
                        assert not client.recv(4096), "unexpected extra frame"
                    except TimeoutError:
                        pass
                    if generator is not None:
                        client.settimeout(4)
                        process.stdin.write(generated_pcm(generator, work, baud, mark, space))
                        process.stdin.flush()
                        frames = [frame for frame in read_frame(client, b">UPRtnc TX test") if frame]
                        assert len(frames) == 1 and frames[0][0] == channel << 4
            finally:
                try:
                    output, _ = process.communicate(timeout=5)
                except subprocess.TimeoutExpired:
                    process.kill()
                    output, _ = process.communicate()
                if sys.exc_info()[0] is not None:
                    sys.stdout.buffer.write(output[-5000:])
    tx = ", generated TX PCM OK" if generator is not None else ""
    print(f"{baud} Bd, {mark}/{space} Hz, KISS {channel}: payload and FCS OK{tx}")


if __name__ == "__main__":
    backend = Path(sys.argv[1]).resolve(strict=True)
    generator = Path(sys.argv[2]).resolve(strict=True) if len(sys.argv) > 2 else None
    for case in [(1200, 1200, 2200, 0), (300, 2225, 2025, 7), (300, 1270, 1070, 15)]:
        test(backend, generator, *case)
