"""Two ephemeral threshold wallets on Solana Edgenet. Offline by default."""
import argparse
import base64
import json
from pathlib import Path
import subprocess
import time

from ceremony import approve, executable

RPC = "https://edgenet.solana.com"
GENESIS = "AE5oKD8UMTERYvmqBFaUepp6YFXUHzaeZfsxm4swKqFC"
ALPHABET = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"


def b58(data):
    n = int.from_bytes(data, "big")
    result = ""
    while n:
        n, digit = divmod(n, 58)
        result = ALPHABET[digit] + result
    return "1" * (len(data) - len(data.lstrip(b"\0"))) + result


def blockhash(value):
    n = 0
    for digit in value:
        n = 58 * n + ALPHABET.index(digit)
    raw = n.to_bytes(32, "big")
    if b58(raw) != value:
        raise ValueError("invalid blockhash")
    return raw


def transfer(sender, payee, amount, recent):
    # v2 uses the v1 message body. The one signer is also the fee payer.
    return (bytes([0x82, 1, 0, 1, 12, 0, 0, 0]) + recent + bytes([1, 3])
            + sender + payee + bytes(32)  # System Program
            + (10_000).to_bytes(4, "little") + (32_768).to_bytes(4, "little")
            + bytes([2, 2, 12, 0, 0, 1, 2, 0, 0, 0]) + amount.to_bytes(8, "little"))


def rpc(method, *params):
    response = subprocess.check_output(
        ["curl", "-q", "-sS", "--max-time", "25", "--proto", "=https",
         "-H", "Content-Type: application/json", "--data-binary", "@-", RPC],
        input=json.dumps(dict(jsonrpc="2.0", id=1, method=method, params=params)).encode())
    result = json.loads(response)
    if "error" in result:
        raise RuntimeError(f"{method} failed: {result['error']}")
    return result["result"]


def balance(address):
    return rpc("getBalance", b58(address), {"commitment": "confirmed"})["value"]


def wait_for(query):
    deadline = time.monotonic() + 75
    while time.monotonic() < deadline:
        value = query()
        if value:
            return value
        time.sleep(1)
    raise TimeoutError("Edgenet confirmation timeout")


def submit(packet, txid):
    encoded = base64.b64encode(packet).decode()
    simulation = rpc("simulateTransaction", encoded, {
        "encoding": "base64", "sigVerify": True, "commitment": "confirmed"})["value"]
    if simulation["err"] is not None:
        raise RuntimeError(f"simulation failed: {simulation['err']} {simulation.get('logs')}")
    print("simulation passed", txid, flush=True)
    handle = rpc("sendTransaction", encoded, {
        "encoding": "base64", "skipPreflight": False,
        "preflightCommitment": "confirmed", "maxRetries": 3})
    print("submitted", handle, flush=True)
    if handle != txid:
        raise RuntimeError("unexpected transaction ID")
    return confirm(packet, txid)


def confirm(packet, txid):
    encoded = base64.b64encode(packet).decode()
    result = wait_for(lambda: rpc("getTransaction", txid, {
        "encoding": "base64", "maxSupportedTransactionVersion": 2, "commitment": "finalized"}))
    meta = result["meta"]
    if meta["err"] is not None or result["transaction"] != [encoded, "base64"]:
        raise RuntimeError("transaction failed or on-chain bytes differ")
    amount = int.from_bytes(packet[156:164], "little")
    before, after = meta["preBalances"], meta["postBalances"]
    if before[0] - after[0] != amount + meta["fee"] or after[1] - before[1] != amount:
        raise RuntimeError("unexpected account balance changes")
    return dict(txid=txid, confirmationStatus="finalized", slot=result["slot"], fee=meta["fee"],
                preBalances=before, postBalances=after, packet=encoded)


def run(binary, live=False, receipt=None):
    evidence = dict(rpc=RPC, genesis=GENESIS, transactions=[])
    if live and rpc("getGenesisHash") != GENESIS:
        raise RuntimeError("unexpected Edgenet genesis hash")

    def recent():
        if not live:
            return bytes(range(32))
        return blockhash(rpc("getLatestBlockhash", {"commitment": "confirmed"})["value"]["blockhash"])

    def send(signed, roster):
        packet, txid = signed
        if subprocess.check_output([binary, "--verify-edgenet"], input=packet).decode().strip() != txid:
            raise RuntimeError("invalid packet or transaction ID")
        print(roster, b58(packet[42:74]), "->", b58(packet[74:106]), txid, flush=True)
        if live:
            record = submit(packet, txid)
            record.update(roster=roster, sender=b58(packet[42:74]), recipient=b58(packet[74:106]),
                          lamports=int.from_bytes(packet[156:164], "little"))
            evidence["transactions"].append(record)
            print("finalized in slot", record["slot"], flush=True)
            if receipt:
                receipt.write_text(json.dumps(evidence, indent=2) + "\n")

    # Keep group B alive during A's transfer. Each group signs once.
    def return_payment(group_b):
        def first_payment(group_a):
            if live:
                evidence["airdrop"] = rpc("requestAirdrop", b58(group_a), 10_000_000)
                print("airdrop", b58(group_a), evidence["airdrop"], flush=True)
                wait_for(lambda: balance(group_a) >= 10_000_000)
            return transfer(group_a, group_b, 3_000_000, recent())

        first = approve(binary, 2, [0, 1], first_payment, edgenet=True)
        send(first, "2/2")
        return transfer(group_b, first[0][42:74], 1_000_000, recent())

    send(approve(binary, 3, [0, 2], return_payment, edgenet=True), "2/3")
    return evidence


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--live", action="store_true", help="airdrop and broadcast on Edgenet")
    parser.add_argument("--receipt", type=Path, help="save public confirmed transactions")
    args = parser.parse_args()
    if args.receipt and (not args.live or args.receipt.exists()):
        parser.error("use --receipt with --live and a new path")
    run(executable(), args.live, args.receipt)
