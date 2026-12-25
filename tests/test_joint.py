"""Opt-in DKG tests. A disposable local ledger uses no public network."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples"))
from joint_mldsa import transfer, account
from ceremony import executable


class JointWallet(unittest.TestCase):
    def test_mldsa(self):
        rust = executable()
        for n, ids in [(2, [0, 1]), (3, [0, 2]), (5, [0, 2, 4])]:
            with self.subTest(n=n):
                ledger, msg, pk, sig, txid = transfer(rust, n, ids)
                self.assertEqual(msg["from"], account(pk))
                self.assertEqual(ledger.unspent, {txid + ":0": (msg["to"], 100)})
                with self.assertRaises(ValueError):
                    ledger.apply(msg, pk, sig)

if __name__ == "__main__":
    unittest.main(verbosity=2)
