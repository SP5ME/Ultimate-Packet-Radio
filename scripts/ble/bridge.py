# SPDX-License-Identifier: GPL-3.0-only
"""Embedded by upr-tnc. Stdout carries a startup status byte, then raw KISS."""
import asyncio
import json
import os
import sys
import threading
from uuid import UUID


def profile(path):
    with open(path, "rb") as source:
        raw = source.read(4097)
    if len(raw) > 4096:
        raise ValueError("BLE profile exceeds 4096 bytes")
    p = json.loads(raw)
    if not isinstance(p, dict) or p.keys() != {
        "device", "service", "rx", "tx", "response", "pair", "chunk", "interval_ms"
    }:
        raise ValueError("invalid BLE profile keys")
    if not isinstance(p["device"], str) or not p["device"].strip():
        raise ValueError("missing BLE device identifier")
    for key in ("service", "rx", "tx"):
        p[key] = str(UUID(p[key]))
    for key in ("response", "pair"):
        if type(p[key]) is not bool:
            raise ValueError(key)
    for key, low, high in (("chunk", 1, 512), ("interval_ms", 0, 1000)):
        if type(p[key]) is not int or not low <= p[key] <= high:
            raise ValueError(key)
    return p


def endpoints(client, p):
    # Fail closed on ambiguous service or characteristic discovery.
    service, = (s for s in client.services if s.uuid == p["service"])
    rx, = (c for c in service.characteristics if c.uuid == p["rx"])
    tx, = (c for c in service.characteristics if c.uuid == p["tx"])
    mode = "write" if p["response"] else "write-without-response"
    if not {"notify", "indicate"}.intersection(rx.properties) or mode not in tx.properties:
        raise ValueError("incompatible GATT properties")
    size = min(p["chunk"], client.mtu_size - 3)
    if not p["response"]:
        size = min(size, tx.max_write_without_response_size)
    if size <= 0:
        raise ValueError("invalid ATT limit")
    return rx, tx, size


async def transmit(client, tx, p, size, data, lost):
    for offset in range(0, len(data), size):
        if lost.is_set():
            raise ConnectionError("BLE disconnected")
        await asyncio.wait_for(client.write_gatt_char(
            tx, data[offset:offset + size], response=p["response"]
        ), timeout=10)
        if p["interval_ms"]:
            await asyncio.sleep(p["interval_ms"] / 1000)


def write_all(data):
    while data:
        n = os.write(1, data)
        if not n:
            raise BrokenPipeError()
        data = data[n:]


async def bridge(client, p, lost):
    rx, tx, size = endpoints(client, p)
    received = asyncio.Queue(maxsize=32)

    def notify(_, data):
        if received.full() or len(data) > 512:
            lost.set()
        elif data:
            received.put_nowait(bytes(data))

    await client.start_notify(rx, notify)
    if lost.is_set():
        raise ConnectionError("disconnected before subscription")
    write_all(b"R")
    loop = asyncio.get_running_loop()

    def read_pipe():
        # One outstanding read. A daemon avoids holding interpreter shutdown
        # hostage to a blocking stdin read on Windows after a GATT disconnect.
        try:
            while data := os.read(0, 512):
                asyncio.run_coroutine_threadsafe(
                    transmit(client, tx, p, size, data, lost), loop
                ).result()
        except Exception as exc:
            print(f"BLE TX: {exc}", file=sys.stderr)
        finally:
            if not loop.is_closed():
                loop.call_soon_threadsafe(lost.set)

    async def forward():
        while True:
            data = await received.get()
            await asyncio.to_thread(write_all, data)

    threading.Thread(target=read_pipe, daemon=True).start()
    tasks = [asyncio.create_task(forward()), asyncio.create_task(lost.wait())]
    try:
        done, _ = await asyncio.wait(tasks, return_when=asyncio.FIRST_COMPLETED)
        for task in done:
            task.result()
    finally:
        for task in tasks:
            task.cancel()
        await asyncio.gather(*tasks, return_exceptions=True)


async def main():
    p = profile(sys.argv[1])
    from bleak import BleakClient

    lost = asyncio.Event()
    async with BleakClient(p["device"], timeout=20, pair=p["pair"],
                           disconnected_callback=lambda _: lost.set()) as client:
        await bridge(client, p, lost)


if __name__ == "__main__":
    try:
        asyncio.run(main())
    except Exception as exc:
        sys.exit(f"BLE {type(exc).__name__}: {exc}")
