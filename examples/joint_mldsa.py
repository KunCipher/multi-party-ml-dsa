"""A local one-output ledger for threshold ML-DSA-44. No external network."""
import argparse
import hashlib
import json
import subprocess

from ceremony import ROOT, approve, executable

DOMAIN = "KunCipher/local-ml-dsa-44/v1"


def account(pk):
    if len(pk) != 1312:
        raise ValueError("invalid ML-DSA-44 public key length")
    return hashlib.sha256(pk).hexdigest()


def encode(payment):
    return json.dumps(payment, sort_keys=True, separators=(",", ":")).encode()


class Ledger:
    """Trusted in-memory genesis state. This is a functional test, not consensus."""
    def __init__(self):
        self.unspent = {}

    def fund(self, owner, amount):
        if self.unspent or amount <= 0:
            raise ValueError("invalid initial allocation")
        self.unspent["genesis:0"] = (owner, amount)

    def apply(self, payment, pk, signature):
        if payment.get("network") != DOMAIN or len(signature) != 2420:
            raise ValueError("wrong network or signature encoding")
        prev = self.unspent.get(payment["input"])
        if not prev or prev != (account(pk), payment["amount"]) or payment["from"] != account(pk):
            raise ValueError("spent output, wrong key or wrong amount")
        if len(bytes.fromhex(payment["to"])) != 32:
            raise ValueError("invalid destination")
        msg = encode(payment)
        subprocess.run(["node", ROOT / "examples/verify.mjs"], input=pk+signature+msg, check=True)
        txid = hashlib.sha256(msg).hexdigest()
        del self.unspent[payment["input"]]
        self.unspent[txid + ":0"] = (payment["to"], payment["amount"])
        return txid


def transfer(binary, n, active):
    ledger = Ledger()
    payment = {}
    # The recipient also has a genuine threshold public key. All shares are
    # ephemeral. No money or real chain is involved.
    recipient, _ = approve(binary, n, active, b"KunCipher/local-recipient/v1")

    def prepare(group_pk):
        sender = account(group_pk)
        ledger.fund(sender, 100)
        payment.update(network=DOMAIN, input="genesis:0", amount=100,
                       **{"from": sender, "to": account(recipient)})
        return encode(payment)

    pk, sig = approve(binary, n, active, prepare)
    txid = ledger.apply(payment, pk, sig)
    print(f"Local ML-DSA-44 {len(active)}/{n} account {account(pk)}")
    print(f"One {len(sig)} byte signature verified. Local transaction {txid}")
    return ledger, payment, pk, sig, txid


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--n", type=int, default=3)
    parser.add_argument("--active", default="0,2")
    args = parser.parse_args()
    transfer(executable(), args.n, list(map(int, args.active.split(","))))
