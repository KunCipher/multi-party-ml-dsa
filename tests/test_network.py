"""Process-level checks using independent node homes and real TCP connections."""
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import secrets
import socket
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "examples"))
import mpc
from network.cluster import Cluster, relay


class NetworkTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.binary = mpc.executable()

    def cluster(self, **options):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        bridge = relay()
        address = bridge.__enter__()
        self.addCleanup(bridge.__exit__, None, None, None)
        return Cluster(self.binary, tmp.name, address, **options)

    def test_mithril_sessions(self):
        c = self.cluster(backend="mithril", n=2)
        wallet = c.run("keygen")
        sid = secrets.token_hex(16)
        with self.assertRaisesRegex(RuntimeError, "peers disagree"):
            c.run("sign", ids=[0, 1], msg=b"approved", overrides={1: b"other"}, sid=sid)
        with self.assertRaisesRegex(RuntimeError, "already used"):
            c.run("sign", ids=[0, 1], msg=b"approved", sid=sid)
        signed = c.run("sign", ids=[0, 1], msg=b"approved")
        self.assertEqual(wallet["pk"], signed["pk"])

    def test_roster_and_tls_identity(self):
        c = self.cluster(backend="mithril", n=2)
        extra = c.root / "extra"
        c.command("init", extra, "0")
        roster = c.nodes[0] / "public.json"
        with self.assertRaisesRegex(RuntimeError, "fingerprint mismatch"):
            c.command("pin", extra, roster, "0" * 64)
        with self.assertRaisesRegex(RuntimeError, "local identity missing"):
            c.command("pin", extra, roster, c.digest)
        # A valid ML-DSA credential for another installation of the same role.
        (c.nodes[0] / "tls.key").write_bytes((extra / "tls.key").read_bytes())
        with self.assertRaises(RuntimeError):
            c.run("keygen")
        for node in c.nodes:
            self.assertFalse((node / "generation.json").exists())

    def test_talus_refresh(self):
        for t, n in [(2, 3), (3, 5)]:
            with self.subTest(t=t, n=n):
                c = self.cluster(t=t, n=n)
                wallet = c.run("keygen")
                first = c.run("sign", ids=range(t), msg=b"one")
                rotated = c.run("refresh")
                last = c.run("sign", 1, range(n - t, n), b"two")
                for out in [first, rotated, last]:
                    self.assertEqual(wallet["pk"], out["pk"])
                    self.assertEqual(wallet["address"], out["address"])
                with self.assertRaisesRegex(RuntimeError, "stale epoch"):
                    c.run("sign", 0, range(t), b"stale")
                for node in c.nodes[n:]:
                    self.assertFalse((node / "shares").exists())
                    self.assertFalse((node / "unlock.key").exists())

    def test_connection_dropped_during_handshake(self):
        c = self.cluster(backend="mithril", n=2)
        sid = secrets.token_hex(16)
        with socket.socket() as listener, ThreadPoolExecutor(2) as pool:
            listener.bind(("127.0.0.1", 0))
            listener.listen()
            listener.settimeout(5)
            endpoint = f"127.0.0.1:{listener.getsockname()[1]}"
            jobs = [pool.submit(c.command, "run", node, endpoint, sid, "keygen")
                    for node in c.nodes]
            # Consume both route headers, then cut TCP after the client starts TLS.
            with listener.accept()[0] as first, listener.accept()[0] as second:
                for conn in (first, second):
                    conn.settimeout(5)
                    header = conn.recv(33, socket.MSG_WAITALL)
                    self.assertEqual(len(header), 33)
                    if header[-1] == 1:
                        self.assertEqual(conn.recv(1), b"\x16")
            for job in jobs:
                with self.assertRaises(RuntimeError):
                    job.result(timeout=8)
        self.assertEqual(c.run("recover", sid=sid), {"committed": False, "active": None})
        self.assertEqual(c.run("keygen")["epoch"], 0)

    def test_resume_staged_decision(self):
        c = self.cluster()
        sid = secrets.token_hex(16)
        wallet = c.run("keygen", sid=sid)
        # Recreate the durable state immediately before party 0's commit.
        path = c.nodes[0] / "generation.json"
        j = json.loads(path.read_bytes())
        j["pending"], j["active"] = j["active"], None
        path.write_text(json.dumps(j))
        with self.assertRaisesRegex(RuntimeError, "unresolved generation"):
            c.command("run", c.nodes[0], c.address, secrets.token_hex(16), "refresh", "0")
        decision = c.run("recover", sid=sid)
        self.assertTrue(decision["committed"])
        self.assertEqual(decision, c.run("recover", sid=sid))
        self.assertEqual(wallet["pk"], c.run("sign", 0, [0, 2], b"recovered")["pk"])

    def test_recover_incomplete_refresh(self):
        c = self.cluster()
        wallet = c.run("keygen")
        sid = secrets.token_hex(16)
        # Reserve a port without a listener. The initiator loses the relay.
        with socket.socket() as port:
            port.bind(("127.0.0.1", 0))
            with self.assertRaises(RuntimeError):
                c.command("run", c.nodes[0], f"127.0.0.1:{port.getsockname()[1]}",
                          sid, "refresh", "0")
        self.assertTrue((c.nodes[0] / (sid + ".used")).exists())
        # One auxiliary role persisted its public vote before the interruption.
        path = c.nodes[c.n] / "generation.json"
        j = json.loads(path.read_bytes())
        j["pending"] = dict(j["active"], current=sid, epoch=1)
        path.write_text(json.dumps(j))
        decision = c.run("recover", sid=sid)
        self.assertFalse(decision["committed"])
        self.assertIsNone(json.loads(path.read_bytes())["pending"])
        self.assertEqual(wallet["pk"], c.run("sign", 0, [0, 1], b"old epoch")["pk"])
        self.assertEqual(c.run("refresh")["epoch"], 1)


if __name__ == "__main__":
    unittest.main()
