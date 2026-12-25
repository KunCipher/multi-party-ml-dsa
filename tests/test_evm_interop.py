"""Check the recorded threshold vectors offline without contacting any RPC."""
import base64
import json
from pathlib import Path
import subprocess
import unittest

ROOT = Path(__file__).resolve().parents[1]
RUNNER = ROOT / "research/rotation/check_evm.mjs"
FIXTURE = ROOT / "tests/fixtures/evm-interop.json"


class ThresholdInterop(unittest.TestCase):
    def test_recorded_vectors(self):
        data = json.loads(FIXTURE.read_bytes())
        result = subprocess.run(["node", RUNNER], input=FIXTURE.read_bytes(),
                                capture_output=True, check=True)
        self.assertEqual(json.loads(result.stdout)["local"],
                         dict(verified=12, alteredRejected=12, unchangedGroups=6))
        chapel = next(net for net in data["networks"] if net["id"] == 97)
        expected = {f"ML-DSA-65 {r['t']}/{r['n']} {r['epoch']}"
                    for r in data["vectors"] if r["algorithm"] == "ML-DSA-65"}
        self.assertEqual({row["label"] for row in chapel["checks"]}, expected)
        self.assertEqual(len(chapel["checks"]), 6)
        for row in chapel["checks"]:
            self.assertEqual(row["address"], "0x71")
            self.assertEqual(row["original"], "0x" + "00" * 31 + "01")
            self.assertEqual(row["altered"], "0x" + "00" * 32)

    def test_wrong_group_rejected(self):
        data = json.loads(FIXTURE.read_bytes())
        vectors = data["vectors"]
        vectors[0]["pk"] = vectors[4]["pk"]
        result = subprocess.run(["node", RUNNER], input=json.dumps(data).encode(), capture_output=True)
        self.assertNotEqual(result.returncode, 0)

    def test_edgenet_wire_sizes(self):
        # Compare actual field lengths against the existing v2 0x01 layout.
        rows = json.loads(FIXTURE.read_bytes())["vectors"]
        receipt = json.loads((ROOT / "tests/fixtures/edgenet-network.json").read_bytes())
        packet = base64.b64decode(receipt["transactions"][0]["packet"], validate=True)
        self.assertEqual((packet[0], packet[164], len(packet)), (0x82, 0x01, 3898))
        for row in rows:
            size = sum(len(base64.b64decode(row[field], validate=True)) for field in ("pk", "signature"))
            if row["algorithm"] == "ML-DSA-44":
                self.assertEqual(size, len(packet) - 166)
            else:
                self.assertEqual(size, 5261)
                self.assertGreater(size, 4096)


if __name__ == "__main__":
    unittest.main()
