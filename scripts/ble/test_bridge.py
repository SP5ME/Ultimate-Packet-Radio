# SPDX-License-Identifier: GPL-3.0-only
"""Offline GATT contract tests. No BLE adapter or device is accessed."""
import asyncio
import io
import json
import sys
from pathlib import Path
from types import SimpleNamespace
import unittest
from unittest.mock import AsyncMock, MagicMock, patch

import bridge


class BridgeTest(unittest.IsolatedAsyncioTestCase):
    def setUp(self):
        self.p = bridge.profile(Path(__file__).with_name("example.json"))
        self.char = SimpleNamespace(
            uuid=self.p["tx"], properties=["notify", "write-without-response"],
            max_write_without_response_size=7,
        )
        self.service = SimpleNamespace(uuid=self.p["service"], characteristics=[self.char])
        self.client = SimpleNamespace(
            services=[self.service], mtu_size=23, write_gatt_char=AsyncMock()
        )

    async def test_discovery_keeps_matching_names_and_unnamed_devices(self):
        found = {}
        for address, name in (("CC", "TNC"), ("AA", "TNC"), ("BB", None)):
            found[address] = (SimpleNamespace(address=address, name=name),
                              SimpleNamespace(local_name=None, rssi=-60, service_uuids=[]))
        scanner = SimpleNamespace(discover=AsyncMock(return_value=found))
        results = await bridge.scan(scanner)
        scanner.discover.assert_awaited_once_with(timeout=8.0, return_adv=True)
        self.assertEqual([(r["device"], r["name"]) for r in results],
                         [("AA", "TNC"), ("BB", None), ("CC", "TNC")])

    async def test_inspection_is_read_only_and_keeps_unknown_uuids(self):
        self.client.services.append(SimpleNamespace(uuid="other", characteristics=[]))
        result = bridge.inspect_services(self.client)
        self.assertEqual(result[0]["characteristics"], [
            {"uuid": self.p["tx"], "properties": ["notify", "write-without-response"]}
        ])
        self.assertEqual(result[1], {"service": "other", "characteristics": []})
        self.client.write_gatt_char.assert_not_called()

    async def test_cli_inspection_connects_only_requested_device(self):
        client = MagicMock()
        client.return_value.__aenter__.return_value = self.client
        with patch.dict(sys.modules, {"bleak": SimpleNamespace(BleakClient=client)}), \
                patch.object(sys, "argv", ["bridge.py", "--inspect", "DEVICE"]), \
                patch.object(sys, "stdout", io.StringIO()) as output:
            await bridge.main()
        client.assert_called_once_with("DEVICE", timeout=20)
        client.return_value.__aexit__.assert_awaited_once()
        self.assertEqual(json.loads(output.getvalue()), bridge.inspect_services(self.client))
        self.client.write_gatt_char.assert_not_called()

    async def test_order_and_disconnect(self):
        p = dict(self.p, interval_ms=0)
        rx, tx, size = bridge.endpoints(self.client, p)
        self.assertIs(rx, tx)
        self.assertEqual(size, 7)
        lost = asyncio.Event()
        await bridge.transmit(self.client, tx, p, size, b"123456\xdb\xdc9", lost)
        writes = self.client.write_gatt_char.await_args_list
        self.assertEqual([call.args[1] for call in writes], [b"123456\xdb", b"\xdc9"])
        self.assertTrue(all(call.kwargs == {"response": False} for call in writes))
        lost.set()
        with self.assertRaises(ConnectionError):
            await bridge.transmit(self.client, tx, p, size, b"stale", lost)
        self.assertEqual(len(writes), 2)

    async def test_split_characteristics(self):
        rx = SimpleNamespace(uuid="different", properties=["indicate"])
        self.service.characteristics.append(rx)
        self.char.properties = ["write"]
        p = dict(self.p, rx=rx.uuid, response=True, chunk=128)
        self.assertEqual(bridge.endpoints(self.client, p), (rx, self.char, 20))
        self.service.characteristics.append(rx)
        with self.assertRaises(ValueError):
            bridge.endpoints(self.client, p)

    async def test_incompatible_mode(self):
        with self.assertRaises(ValueError):
            bridge.endpoints(self.client, dict(self.p, response=True))

    async def test_rx_overload_prevents_start(self):
        async def subscribe(_, notify):
            for _ in range(33):
                notify(None, b"123")

        self.client.start_notify = subscribe
        with patch.object(bridge, "write_all") as output:
            with self.assertRaises(ConnectionError):
                await bridge.bridge(self.client, self.p, asyncio.Event())
            output.assert_not_called()


if __name__ == "__main__":
    unittest.main()
