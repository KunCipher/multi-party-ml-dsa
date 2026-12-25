"""Local test harness for the same outbound TLS connections used across hosts."""
import concurrent.futures
from contextlib import contextmanager
import hashlib
import json
from pathlib import Path
import secrets
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import mpc


@contextmanager
def relay():
    with subprocess.Popen([sys.executable, HERE / "relay.py", "--port", "0"],
                          stdout=subprocess.PIPE, text=True) as process:
        try:
            yield "127.0.0.1:" + str(int(process.stdout.readline()))
        finally:
            mpc.stop(process)


class Cluster:
    def __init__(self, binary, root, address, backend="talus", t=2, n=3):
        self.root = Path(root)
        self.bin = binary
        self.address = address
        self.n = n
        self.roles = list(range(n + (2 if backend == "talus" else 0)))
        self.nodes = [self.root / f"node-{i}" for i in self.roles]
        peers = []
        for i, node in enumerate(self.nodes):
            self.command("init", node, str(i))
            peers.append(node / "peer.json")
        raw = self.command("roster", backend, str(t), str(n), *peers)
        self.digest = hashlib.sha256(raw).hexdigest()
        for node in self.nodes:
            roster = node / "public.json"
            roster.write_bytes(raw)
            self.command("pin", node, roster, self.digest)

    def command(self, *args, msg=b""):
        result = subprocess.run([self.bin, "net", *args], input=msg,
                                capture_output=True, timeout=60)
        if result.returncode:
            raise RuntimeError(result.stderr.decode().strip())
        return result.stdout

    def run(self, operation, epoch=0, ids=(), msg=b"", sid=None, overrides=None):
        sid = sid or secrets.token_hex(16)
        roles = self.roles
        args = [operation]
        if operation in ("sign", "edgenet"):
            roles = list(ids) + self.roles[self.n:]
            args.extend([str(epoch), ",".join(map(str, ids))])
        elif operation == "refresh":
            args.append(str(epoch))

        def run_one(i):
            output = self.command("run", self.nodes[i], self.address, sid, *args,
                                  msg=(overrides or {}).get(i, msg))
            return json.loads(output)

        with concurrent.futures.ThreadPoolExecutor(len(roles)) as pool:
            results = list(pool.map(run_one, roles))
        public = results[0]
        if any(r != public for r in results):
            raise RuntimeError("public outputs disagree")
        if operation in ("sign", "edgenet"):
            ctx = bytes(public["address"]) if operation == "edgenet" else b""
            subprocess.run(["node", HERE.parent / "verify.mjs", ctx.hex()],
                           input=bytes(public["pk"] + public["signature"]) + msg, check=True)
        return public


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp, relay() as address:
        cluster = Cluster(mpc.executable(), tmp, address)
        for op, epoch, ids in [("keygen", 0, []), ("sign", 0, [0, 1]),
                               ("refresh", 0, []), ("sign", 1, [0, 2])]:
            output = cluster.run(op, epoch, ids, b"KunCipher TLS test")
            print(op, output["epoch"], mpc.b58(bytes(output["address"])), flush=True)
