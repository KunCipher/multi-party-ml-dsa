"""Launch a fresh group of separate, local research participants."""
import argparse
import concurrent.futures
import json
import os
import select
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]


def executable():
    subprocess.run(["cargo", "build", "--locked", "--release", "--example", "party"],
                   cwd=ROOT, check=True)
    meta = subprocess.check_output(["cargo", "metadata", "--locked", "--no-deps",
                                    "--format-version", "1"], cwd=ROOT)
    return Path(json.loads(meta)["target_directory"]) / "release/examples/party"


def approve(binary, n, active, message, *, overrides=None, edgenet=False):
    active = sorted(active)
    if not 2 <= len(active) <= n <= 6 or len(set(active)) != len(active) or not set(active) <= set(range(n)):
        raise ValueError("invalid signing roster")
    # Announce the actual group key before requesting any signatures. A callback
    # can create a payment against that public key without seeing any share.
    children = []
    with tempfile.TemporaryDirectory(prefix="kc-", dir="/tmp") as directory:
        try:
            for i in range(n):
                command = [binary, directory, str(i), str(n), ",".join(map(str, active)),
                           "--edgenet" if edgenet else "--announce"]
                children.append(subprocess.Popen(command, stdin=subprocess.PIPE,
                                                 stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                                 env={"PATH": os.environ["PATH"]}))
            public = set()
            for child in children:
                if not select.select([child.stdout], [], [], 45)[0]:
                    raise TimeoutError("DKG timeout")
                line = child.stdout.readline(8192)
                if not line:
                    raise RuntimeError("participant failed during DKG")
                public.add(bytes(json.loads(line)))
            if len(public) != 1:
                raise RuntimeError("DKG public keys disagree")
            announced = public.pop()
            if len(announced) != 1312:
                raise RuntimeError("unexpected group key size")
            context = b""
            if edgenet:
                derived = json.loads(subprocess.check_output([binary, "--derive"], input=announced))
                context = bytes(derived["address"])
                message = message(context)
            elif callable(message):
                message = message(announced)

            def run(i):
                child = children[i]
                output, error = child.communicate((overrides or {}).get(i, message), timeout=90)
                if child.returncode:
                    raise RuntimeError(f"party {i} aborted: {error.decode().strip()}")
                result = json.loads(output)
                if result["id"] != i or (result["signature"] is not None) != (i in active):
                    raise RuntimeError("inconsistent participant result")
                return result

            with concurrent.futures.ThreadPoolExecutor(n) as pool:
                results = list(pool.map(run, range(n)))
        finally:
            for child in children:
                if child.poll() is None:
                    child.kill()
                child.wait()
                for stream in (child.stdin, child.stdout, child.stderr):
                    stream.close()
    keys = {bytes(r["pk"]) for r in results}
    signatures = {bytes(results[i]["signature"]) for i in active}
    if keys != {announced} or len(signatures) != 1:
        raise RuntimeError("participants did not agree")
    pk, sig = keys.pop(), signatures.pop()
    if len(pk) != 1312 or len(sig) != 2420:
        raise RuntimeError("wrong ML-DSA-44 encoding")
    # Check the receipt independently of the signer implementations.
    subprocess.run(["node", ROOT / "examples/verify.mjs", context.hex()],
                   input=pk + sig + message, check=True)
    if edgenet:
        ids = {r["txid"] for r in results}
        if len(ids) != 1:
            raise RuntimeError("participants disagree on transaction ID")
        return message + bytes([1, derived["bump"]]) + pk + sig, ids.pop()
    return pk, sig


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--n", type=int, default=3)
    parser.add_argument("--active", default="0,2")
    parser.add_argument("--message", default="KunCipher research")
    args = parser.parse_args()
    roster = list(map(int, args.active.split(",")))
    key, signature = approve(executable(), args.n, roster, args.message.encode())
    print(f"{len(roster)}/{args.n} verified by OpenSSL. Public key {len(key)} B, signature {len(signature)} B")
