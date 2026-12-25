"""Offline integration of independent wallets, storage, rounds and rotation."""
import concurrent.futures
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples"))
import mpc
from manager.server import Rounds
from solana_edgenet import transfer


class Protocol(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.binary = mpc.executable()

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)

    def op(self, op, **kwargs):
        return mpc.run(self.binary, self.root, op, **kwargs)

    def share(self, i):
        current = json.loads((self.root / "wallet.json").read_text())["current"]
        return self.root / f"party-{i}" / (current + ".share")

    def test_mithril_restart(self):
        public = self.op("keygen", backend="mithril")
        before = [self.share(i).read_bytes() for i in range(3)]
        signed = self.op("sign", ids=[0, 2], msg=b"session-1")
        self.assertEqual(signed["pk"], public["pk"])
        for i in range(3):
            self.assertEqual(before[i] == self.share(i).read_bytes(), i == 1)
        self.op("sign", ids=[1, 2], msg=b"session-2")
        with self.assertRaisesRegex(ValueError, "Mithril"):
            self.op("refresh")
        with self.assertRaisesRegex(ValueError, "already exists"):
            self.op("keygen")

    def test_talus_staged_refresh_and_new_subset(self):
        original = self.op("keygen")
        old = [self.share(i) for i in range(3)]
        self.op("sign", ids=[0, 1], msg=b"before")
        with patch.object(mpc, "publish", side_effect=OSError("commit interrupted")):
            with self.assertRaisesRegex(OSError, "interrupted"):
                self.op("refresh", expected=0)
        self.assertEqual(set(self.root.glob("party-*/*.share")), set(old))
        self.op("sign", ids=[0, 2], msg=b"still usable", expected=0)
        self.assertEqual(self.op("refresh", expected=0)["pk"], original["pk"])
        self.assertFalse(any(p.exists() for p in old))
        for op in ("refresh", "sign"):
            with self.assertRaisesRegex(ValueError, "stale"):
                self.op(op, expected=0)
        signed = self.op("sign", ids=[1, 2], expected=1, edgenet=True,
                         msg=transfer(bytes(original["address"]), bytes([7])*32, 1_000_000, bytes([9])*32))
        self.assertEqual(len(signed["packet"]), 3898)
        self.assertEqual(signed["address"], original["address"])
        self.assertEqual(self.op("refresh", expected=1)["epoch"], 2)

    def test_tampered_share_fails_closed(self):
        self.op("keygen", n=2)
        record = self.share(0)
        before = record.read_bytes()
        self.assertEqual(record.stat().st_mode & 0o077, 0)
        record.write_bytes(before[:-1] + bytes([before[-1] ^ 1]))
        with self.assertRaisesRegex(RuntimeError, "role aborted"):
            self.op("refresh")
        self.assertEqual(record, self.share(0))
        record.write_bytes(before)
        self.op("sign", ids=[0, 1], msg=b"ok")

    def test_three_of_five(self):
        initial = self.op("keygen", n=5, t=3)
        self.op("refresh", expected=0)
        self.assertEqual(self.op("sign", ids=[0, 2, 4], msg=b"three")["pk"], initial["pk"])
        for ids in ([0, 2], [0, 0, 1], [0, 2, 5]):
            with self.assertRaises(ValueError):
                self.op("sign", ids=ids, msg=b"bad")

    def test_manager_mismatch_and_duplicate(self):
        rounds = Rounds([0, 1], "a")
        self.assertFalse(rounds.arrive("ready", 0, "a"))
        with concurrent.futures.ThreadPoolExecutor(2) as pool:
            self.assertTrue(all(pool.map(lambda i: rounds.arrive("join", i, "a"), [0, 1])))
            self.assertFalse(rounds.arrive("join", 1, "a"))
            self.assertFalse(any(pool.map(lambda i: rounds.arrive("ready", i, str(i)), [0, 1])))


if __name__ == "__main__":
    unittest.main()
