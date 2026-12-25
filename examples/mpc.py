"""Start a local HTTP rendezvous and one independent Rust process per role."""
import argparse
import fcntl
import hashlib
import re
import json
import os
from pathlib import Path
import secrets
import shlex
import subprocess
import sys
import tempfile
import time
from contextlib import ExitStack, contextmanager

from solana_edgenet import b58

EXAMPLES = Path(__file__).resolve().parent
CRATE = EXAMPLES.parent / "crates/protocol"


def executable():
    subprocess.run(["cargo", "build", "--release", "--locked"], cwd=CRATE, check=True)
    meta = subprocess.check_output(["cargo", "metadata", "--format-version", "1",
                                    "--no-deps", "--locked"], cwd=CRATE)
    return Path(json.loads(meta)["target_directory"]) / "release/kc-party"


def private(path):
    path.mkdir(mode=0o700, parents=True, exist_ok=True)
    if path.is_symlink() or path.stat().st_mode & 0o077:
        raise ValueError(f"private directory required: {path}")
    return path


@contextmanager
def locked(root):
    fd = os.open(private(root), os.O_RDONLY)
    try:
        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        yield
    finally:
        os.close(fd)


def publish(root, wallet):
    # This public manifest is the one local commit point for all participants.
    tmp = root / (wallet["current"] + ".tmp")
    with tmp.open("x") as f:
        json.dump(wallet, f)
        f.flush()
        os.fsync(f.fileno())
    os.replace(tmp, root / "wallet.json")
    fd = os.open(root, os.O_RDONLY)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)


def stop(process):
    if process.poll() is None:
        process.terminate()
    try:
        process.wait(timeout=3)
    except subprocess.TimeoutExpired:
        process.kill()
        process.wait()


def session(binary, root, plan, manual):
    with tempfile.TemporaryDirectory(prefix="kc-", dir="/tmp") as tmp, ExitStack() as stack:
        directory = Path(tmp)
        (directory / "setup").mkdir(mode=0o700)
        raw = json.dumps(plan).encode()
        (directory / "plan.json").write_bytes(raw)
        roles = plan["ids"].copy()
        n = plan["n"]
        if plan["backend"] == "talus":
            roles += [n, n + 1]
        server = subprocess.Popen([sys.executable, EXAMPLES / "manager/server.py", directory,
                                   ",".join(map(str, roles)), hashlib.sha256(raw).hexdigest()],
                                  stdout=subprocess.PIPE)
        stack.callback(server.stdout.close)
        stack.callback(stop, server)
        if not server.stdout.readline():
            raise RuntimeError("manager startup failed")
        processes = []
        outputs = []
        for i in roles:
            cmd = [str(binary), tmp, str(i)]
            if i < n:
                cmd += [str(private(root / f"party-{i}")), str(private(root / "unlock") / f"{i}.key")]
            path = directory / f"{i}.out"
            outputs.append(path)
            if manual and i < n:
                print(shlex.join(cmd), ">", path, file=sys.stderr, flush=True)
                continue
            with path.open("xb") as out:
                child = subprocess.Popen(cmd, stdout=out)
            stack.callback(stop, child)
            processes.append(child)

        deadline = time.monotonic() + (180 if manual else 80)
        while True:
            if server.poll() is not None or any(p.poll() not in (None, 0) for p in processes):
                raise RuntimeError("role aborted, wallet generation unchanged")
            if all(p.poll() == 0 for p in processes) and all(
                    p.exists() and p.read_bytes().endswith(b"\n") for p in outputs):
                break
            if time.monotonic() > deadline:
                raise TimeoutError("session deadline exceeded")
            time.sleep(0.02)
        results = [json.loads(p.read_bytes()) for p in outputs]
        if not all(r == results[0] for r in results):
            raise RuntimeError("roles disagree")
        return results[0]


def run(binary, root, op, *, backend="talus", t=2, n=3, ids=None, msg=b"", edgenet=False,
        expected=None, manual=False):
    if op not in ("keygen", "sign", "refresh"):
        raise ValueError("unknown operation")
    root = root.absolute()
    with locked(root):
        manifest = root / "wallet.json"
        if op == "keygen":
            if manifest.exists():
                raise ValueError("wallet already exists")
            state = dict(backend=backend, t=t, n=n, epoch=0, current="", pk=[])
        else:
            state = json.loads(manifest.read_text())
            if not re.fullmatch("[a-f0-9]{32}", state["current"]):
                raise ValueError("invalid generation ID")
            n, t, backend = state["n"], state["t"], state["backend"]
        if expected is not None and expected != state["epoch"]:
            raise ValueError("stale wallet epoch")
        if op == "refresh" and backend != "talus":
            raise ValueError("Mithril does not support refresh")
        if backend not in ("mithril", "talus") or not 2 <= t <= n <= 6:
            raise ValueError("invalid configuration")
        if backend == "talus" and (t, n) not in ((2, 2), (2, 3), (3, 5)):
            raise ValueError("TALUS supports 2/2, 2/3 and 3/5 in this lab")
        roster = list(range(n)) if op != "sign" else sorted(ids or [])
        if op == "sign" and (len(roster) != t or len(set(roster)) != t or not set(roster) <= set(range(n))):
            raise ValueError("expected t distinct valid signers")
        if len(msg) > 65536:
            raise ValueError("message too large")
        plan = dict(state, run=secrets.token_hex(16), op=op, ids=roster, msg=list(msg), edgenet=edgenet)
        with discard_uncommitted(root, plan):
            return complete(binary, root, plan, state, manual)


@contextmanager
def discard_uncommitted(root, plan):
    try:
        yield
    finally:
        # Under the wallet lock. Never remove the generation selected by
        # the manifest, even if fsync reported an error after the rename.
        manifest = root / "wallet.json"
        active = json.loads(manifest.read_text())["current"] if manifest.exists() else None
        if active != plan["run"]:
            for i in plan["ids"]:
                for suffix in (".share", ".tmp"):
                    (root / f"party-{i}" / (plan["run"] + suffix)).unlink(missing_ok=True)
            (root / (plan["run"] + ".tmp")).unlink(missing_ok=True)


def complete(binary, root, plan, state, manual):
    op, n = plan["op"], state["n"]
    msg, edgenet = bytes(plan["msg"]), plan["edgenet"]
    result = session(binary, root, plan, manual)
    if op != "keygen" and result["pk"] != state["pk"]:
        raise RuntimeError("unexpected public key")
    if result["epoch"] != state["epoch"] + int(op == "refresh"):
        raise RuntimeError("unexpected epoch")
    if op == "sign":
        ctx = bytes(result["address"]) if edgenet else b""
        subprocess.run(["node", EXAMPLES / "verify.mjs", ctx.hex()],
                       input=bytes(result["pk"] + result["signature"]) + msg, check=True)
    else:
        for i in range(n):
            if not (root / f"party-{i}" / (plan["run"] + ".share")).is_file():
                raise RuntimeError("missing staged share")
        publish(root, dict(state, pk=result["pk"], current=plan["run"], epoch=result["epoch"]))
        if op == "refresh":
            for i in range(n):
                try:
                    (root / f"party-{i}" / (state["current"] + ".share")).unlink()
                except OSError:
                    print(f"WARNING: epoch committed, old file retained for party {i}", file=sys.stderr)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", required=True, type=Path)
    parser.add_argument("--manual", action="store_true", help="print the independent party commands")
    sub = parser.add_subparsers(dest="op", required=True)
    new = sub.add_parser("keygen")
    new.add_argument("--backend", choices=["mithril", "talus"], required=True)
    new.add_argument("--t", type=int, default=2)
    new.add_argument("--n", type=int, default=3)
    sign = sub.add_parser("sign")
    sign.add_argument("--active", required=True, help="zero-based IDs separated by commas")
    sign.add_argument("--edgenet", action="store_true", help="read a raw v2 transfer message on stdin")
    sign.add_argument("--epoch", type=int, required=True)
    sub.add_parser("refresh").add_argument("--epoch", type=int, required=True)
    args = parser.parse_args()
    options = dict(manual=args.manual)
    if args.op == "keygen":
        options.update(backend=args.backend, t=args.t, n=args.n)
    else:
        options["expected"] = args.epoch
        if args.op == "sign":
            options.update(ids=list(map(int,args.active.split(","))), msg=sys.stdin.buffer.read(65537),
                           edgenet=args.edgenet)
    result = run(executable(), args.root, args.op, **options)
    print(json.dumps({"address": b58(bytes(result["address"])), "epoch":result["epoch"],
                      **{k:bytes(result[k]).hex() for k in ("pk","signature","packet") if result.get(k)},
                      **({"txid":result["txid"]} if "txid" in result else {})}))


if __name__ == "__main__":
    main()
