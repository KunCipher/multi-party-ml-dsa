"""Loopback-only HTTP rendezvous. No wallet paths, shares or signing messages."""
import hmac
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
import re
import secrets
import sys
from threading import Condition


class Rounds:
    def __init__(self, roles, digest):
        self.tokens = {i: secrets.token_hex(32) for i in roles}
        self.digests = {"join": digest}
        self.arrivals = {"join": set(), "ready": set()}
        self.condition = Condition()
        self.failed = False

    def arrive(self, phase, role, digest):
        with self.condition:
            seen = self.arrivals[phase]
            if (self.failed or role not in self.tokens or role in seen
                    or phase == "ready" and len(self.arrivals["join"]) != len(self.tokens)):
                return False
            if digest != self.digests.setdefault(phase, digest):
                self.failed = True
            seen.add(role)
            self.condition.notify_all()
            if not self.condition.wait_for(lambda: self.failed or len(seen) == len(self.tokens), 40):
                self.failed = True
                self.condition.notify_all()
            return not self.failed


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_POST(self):
        self.connection.settimeout(5)
        m = re.fullmatch(r"/(join|ready)/([0-7])", self.path)
        if not m or self.headers.get("Content-Length") != "64":
            return self.send_error(400)
        phase, role = m[1], int(m[2])
        rounds = self.server.rounds
        auth = self.headers.get("Authorization", "")
        if role not in rounds.tokens or not hmac.compare_digest(auth, "Bearer " + rounds.tokens[role]):
            return self.send_error(403)
        data = self.rfile.read(64)
        if not re.fullmatch(b"[0-9a-f]{64}", data):
            return self.send_error(400)
        self.send_response(204 if rounds.arrive(phase, role, data.decode()) else 409)
        self.end_headers()


def serve(directory, roles, digest):
    with ThreadingHTTPServer(("127.0.0.1", 0), Handler) as http:
        http.rounds = Rounds(roles, digest)
        for role, token in http.rounds.tokens.items():
            with (directory / f"{role}.json").open("x") as f:
                json.dump({"port": http.server_port, "token": token}, f)
        print(http.server_port, flush=True)
        http.serve_forever()


if __name__ == "__main__":
    serve(Path(sys.argv[1]), [int(x) for x in sys.argv[2].split(",")], sys.argv[3])
