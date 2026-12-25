"""Explicit, offline integration suite. No external network calls."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples"))
from ceremony import approve, executable


class Integration(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.binary = executable()

    def test_multiprocess(self):
        for n in range(2, 7):
            for t in range(2, n + 1):
                with self.subTest(n=n, t=t):
                    approve(self.binary, n, list(range(n - t, n)), b"test\0joint\xff")

    def test_disagree(self):
        with self.assertRaisesRegex(RuntimeError, "peers disagree"):
            approve(self.binary, 3, [0, 2], b"amount=1000", overrides={2: b"amount=2000"})

    def test_invalid_roster(self):
        for roster in [[1], [1, 1], [1, 3]]:
            with self.assertRaises(ValueError):
                approve(self.binary, 3, roster, b"test")

if __name__ == "__main__":
    unittest.main(verbosity=2)
