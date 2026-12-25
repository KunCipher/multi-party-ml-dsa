"""Offline tests for the v2 transactions and their public Edgenet receipts."""
import base64
import json
from pathlib import Path
import subprocess
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples"))
from ceremony import ROOT, executable
from solana_edgenet import GENESIS, b58, blockhash, run, transfer


class Edgenet(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.binary = executable()
        receipt = json.loads((ROOT / "tests/fixtures/edgenet.json").read_text())
        cls.genesis = receipt["genesis"]
        cls.records = receipt["transactions"]

    def verify(self, packet):
        return subprocess.run([self.binary, "--verify-edgenet"], input=packet, capture_output=True)

    def test_fresh_groups(self):
        with patch("solana_edgenet.rpc", side_effect=AssertionError("unexpected RPC")):
            run(self.binary)

    def test_public_transactions(self):
        self.assertEqual(self.genesis, GENESIS)
        first, second = self.records
        self.assertEqual((first["sender"], first["recipient"]), (second["recipient"], second["sender"]))
        for record, roster, amount in [(first, "2/2", 3_000_000), (second, "2/3", 1_000_000)]:
            packet = base64.b64decode(record["packet"], validate=True)
            result = self.verify(packet)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(result.stdout.decode().strip(), record["txid"])
            self.assertEqual(record["roster"], roster)
            self.assertEqual(record["lamports"], amount)
            self.assertEqual(record["sender"], b58(packet[42:74]))
            self.assertEqual(record["recipient"], b58(packet[74:106]))
            self.assertEqual(packet[:164], transfer(packet[42:74], packet[74:106], amount,
                                                    blockhash(b58(packet[8:40]))))
            key_and_signature = packet[166:]
            for context in [packet[42:74], packet[74:106], b""]:
                checked = subprocess.run(["node", ROOT / "examples/verify.mjs", context.hex()],
                                         input=key_and_signature + packet[:164], capture_output=True)
                self.assertEqual(checked.returncode == 0, context == packet[42:74])

    def test_reject_altered_packets(self):
        packet = base64.b64decode(self.records[0]["packet"])
        for i in (0, 42, 74, 106, 138, 156, 164, 165, 166, -1):
            altered = bytearray(packet)
            altered[i] ^= 1
            with self.subTest(offset=i):
                self.assertNotEqual(self.verify(altered).returncode, 0)
        self.assertNotEqual(self.verify(packet[:-1]).returncode, 0)


if __name__ == "__main__":
    unittest.main()
