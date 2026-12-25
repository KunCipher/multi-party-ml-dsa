"""Run two disposable Edgenet wallets before and after one refresh. Offline by default."""
import argparse
import base64
from contextlib import contextmanager
import json
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
EXAMPLES = HERE.parents[1] / "examples"
sys.path.insert(0, str(EXAMPLES))
import mpc
from ceremony import executable as verifier
from solana_edgenet import GENESIS, RPC, b58, balance, blockhash, rpc, submit, transfer, wait_for


def executable():
    subprocess.run(["cargo", "build", "--release", "--locked"], check=True, cwd=HERE)
    info = subprocess.check_output(["cargo", "metadata", "--locked", "--format-version", "1",
                                    "--no-deps"], cwd=HERE)
    return Path(json.loads(info)["target_directory"]) / "release/kuncipher-refresh-lab"


@contextmanager
def wallet(binary, n):
    with subprocess.Popen([binary, str(n)], stdin=subprocess.PIPE, stdout=subprocess.PIPE) as child:
        try:
            public = json.loads(child.stdout.readline())
            sender = bytes(public["address"])
            pk = bytes(public["pk"])

            def sign(message, epoch):
                child.stdin.write(message)
                child.stdin.flush()
                signed = json.loads(child.stdout.readline())
                packet = bytes(signed["packet"])
                if (packet[:164] != message or packet[42:74] != sender or packet[166:1478] != pk
                        or signed["epoch"] != epoch or len(packet) != 3898):
                    raise RuntimeError("unexpected address, key, epoch or transfer")
                subprocess.run(["node", EXAMPLES / "verify.mjs", sender.hex()],
                               input=packet[166:] + message, check=True)
                return packet, signed["txid"], signed["signers"]

            yield sender, sign
            if child.wait(timeout=10):
                raise RuntimeError("wallet process failed")
        finally:
            if child.poll() is None:
                child.kill()


@contextmanager
def multiprocess_wallet(binary, n):
    # A new set of independent processes loads the local generation on every operation.
    with tempfile.TemporaryDirectory(prefix="kc-wallet-") as tmp:
        root = Path(tmp)
        public = mpc.run(binary, root, "keygen", backend="talus", t=2, n=n)
        sender = bytes(public["address"])

        def sign(message, epoch):
            if epoch:
                mpc.run(binary, root, "refresh", expected=epoch - 1)
            ids = [0, n - 1 if epoch else 1]
            signed = mpc.run(binary, root, "sign", ids=ids, msg=message, edgenet=True, expected=epoch)
            packet = bytes(signed["packet"])
            if (packet[:164] != message or packet[42:74] != sender
                    or packet[166:1478] != bytes(public["pk"]) or signed["epoch"] != epoch):
                raise RuntimeError("payment or wallet mismatch")
            return packet, signed["txid"], ids

        yield sender, sign


@contextmanager
def network_wallet(binary, n):
    from network.cluster import Cluster, relay
    with tempfile.TemporaryDirectory(prefix="kc-tls-") as tmp, relay() as address:
        cluster = Cluster(binary, tmp, address, n=n)
        public = cluster.run("keygen")
        sender = bytes(public["address"])

        def sign(message, epoch):
            if epoch:
                cluster.run("refresh", epoch - 1)
            ids = [0, n-1 if epoch else 1]
            signed = cluster.run("edgenet", epoch, ids, message)
            packet = bytes(signed["packet"])
            if (packet[:164] != message or packet[42:74] != sender
                    or packet[166:1478] != bytes(public["pk"]) or signed["epoch"] != epoch):
                raise RuntimeError("payment or wallet mismatch")
            return packet, signed["txid"], ids

        yield sender, sign


def run(live=False, receipt=None, multiprocess=False, network=False):
    factory = network_wallet if network else multiprocess_wallet if multiprocess else wallet
    binary = mpc.executable() if network or multiprocess else executable()
    if live and rpc("getGenesisHash") != GENESIS:
        raise RuntimeError("unexpected Edgenet genesis hash")
    evidence = dict(network="edgenet" if live else "offline", transactions=[])
    if network:
        evidence["driver"] = "kc-party-net"
    elif multiprocess:
        evidence["driver"] = "kc-party"
    with factory(binary, 2) as (a, sign_a), factory(binary, 3) as (b, sign_b):
        if live:
            evidence.update(rpc=RPC, genesis=GENESIS, airdrop=rpc("requestAirdrop", b58(a), 10_000_000))
            wait_for(lambda: balance(a) >= 10_000_000)
        for epoch in (0, 1):
            for n, sender, recipient, sign, amount in (
                (2, a, b, sign_a, 3_000_000 - epoch * 1_000_000),
                (3, b, a, sign_b, 1_000_000 + epoch * 500_000),
            ):
                recent = (blockhash(rpc("getLatestBlockhash", {"commitment": "confirmed"})
                                    ["value"]["blockhash"]) if live else bytes([n + epoch * 10]) * 32)
                message = transfer(sender, recipient, amount, recent)
                packet, txid, ids = sign(message, epoch)
                record = dict(txid=txid, packet=base64.b64encode(packet).decode())
                if live:
                    record = submit(packet, txid)
                record.update(epoch=epoch, roster=f"2/{n}", signers=ids, sender=b58(sender),
                              recipient=b58(recipient), lamports=amount)
                evidence["transactions"].append(record)
                if receipt:
                    receipt.write_text(json.dumps(evidence, indent=2) + "\n")
                print(f"2/{n} epoch {epoch}", b58(sender), txid, record.get("slot","offline"), flush=True)
    return evidence


def verify_receipt(evidence):
    """Verify the four public packets. Epoch and signer IDs are local metadata."""
    records = evidence["transactions"]
    if len(records) != 4 or len({r["txid"] for r in records}) != 4:
        raise ValueError("expected four distinct transactions")
    if evidence["network"] == "edgenet":
        if evidence["genesis"] != GENESIS or evidence["rpc"] != RPC:
            raise ValueError("unexpected network")
    elif evidence["network"] != "offline":
        raise ValueError("unrecognized network")
    binary = verifier()
    keys = {}
    for i, item in enumerate(records):
        epoch, side = divmod(i, 2)
        roster = f"2/{side+2}"
        packet = base64.b64decode(item["packet"], validate=True)
        sender, recipient, key = packet[42:74], packet[74:106], packet[166:1478]
        if (item["epoch"] != epoch or item["roster"] != roster
                or item["signers"] != [0, 1 + side * epoch]
                or item["sender"] != b58(sender) or item["recipient"] != b58(recipient)
                or item["lamports"] != int.from_bytes(packet[156:164], "little")
                or keys.setdefault(roster, (sender, key)) != (sender, key)
                or item["recipient"] != records[1-side]["sender"]):
            raise ValueError("wallet identity or transfer metadata changed")
        txid = subprocess.check_output([binary, "--verify-edgenet"], input=packet).decode().strip()
        if item["txid"] != txid:
            raise ValueError("transaction id mismatch")
        subprocess.run(["node", EXAMPLES / "verify.mjs", sender.hex()],
                       input=packet[166:] + packet[:164], check=True)
        if evidence["network"] == "edgenet":
            before, after = item["preBalances"], item["postBalances"]
            if (item["confirmationStatus"] != "finalized"
                    or before[0] - after[0] != item["lamports"] + item["fee"]
                    or after[1] - before[1] != item["lamports"]):
                raise ValueError("inconsistent receipt metadata")
    print("Verified 4 transfers, 2 unchanged public keys and 2 unchanged addresses")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    action = parser.add_mutually_exclusive_group()
    action.add_argument("--verify", type=Path, help="verify a receipt offline")
    action.add_argument("--live", action="store_true", help="use only the pinned Edgenet faucet and RPC")
    driver = parser.add_mutually_exclusive_group()
    driver.add_argument("--network", action="store_true", help="mutually authenticated TLS through a local TCP relay")
    driver.add_argument("--multiprocess", action="store_true", help="one independent process per MPC role")
    parser.add_argument("--receipt", type=Path)
    args = parser.parse_args()
    if args.verify and args.receipt:
        parser.error("--verify does not create a receipt")
    if args.receipt and args.receipt.exists():
        parser.error("choose a new receipt file")
    if args.verify:
        verify_receipt(json.loads(args.verify.read_text()))
    else:
        run(args.live, args.receipt, args.multiprocess, args.network)
