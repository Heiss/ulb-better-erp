#!/usr/bin/env python3
"""Live smoke (#277): a Pusher client subscribes through the proxy, the app
publishes one event with `live:check`, the client must receive it.

    python3 tests/live/smoke.py ws://127.0.0.1:8000 KEY_FILE SECRET_FILE -- TRIGGER...

KEY_FILE and SECRET_FILE hold the live server's key and secret (`-` reads
the secret from stdin); TRIGGER is the command that runs `live:check`, such
as `docker compose exec -T app /ulb live:check`. Standard library only, so
the CI needs nothing installed. The client signs its own subscription with
the secret: no browser may subscribe to `private-live-check` (the app
registers no such channel).
"""

import base64
import hashlib
import hmac
import json
import os
import socket
import struct
import subprocess
import sys
import time
from urllib.parse import urlparse

CHANNEL = "private-live-check"
EVENT = "live.check"
TIMEOUT = 15


def read_secret(path):
    data = sys.stdin.read() if path == "-" else open(path, encoding="utf-8").read()
    return data.strip()


class Socket:
    def __init__(self, url, key):
        parsed = urlparse(url)
        port = parsed.port or 80
        self.sock = socket.create_connection((parsed.hostname, port), timeout=TIMEOUT)
        nonce = base64.b64encode(os.urandom(16)).decode()
        path = f"/app/{key}?protocol=7&client=ulb-smoke&version=1.0"
        request = (
            f"GET {path} HTTP/1.1\r\nHost: {parsed.hostname}:{port}\r\n"
            "Upgrade: websocket\r\nConnection: Upgrade\r\n"
            f"Sec-WebSocket-Key: {nonce}\r\nSec-WebSocket-Version: 13\r\n\r\n"
        )
        self.sock.sendall(request.encode())
        head = b""
        while b"\r\n\r\n" not in head:
            chunk = self.sock.recv(1)
            if not chunk:
                raise SystemExit("closed during the handshake")
            head += chunk
        status = head.split(b"\r\n", 1)[0].decode()
        if " 101 " not in f"{status} ":
            raise SystemExit(f"no WebSocket upgrade through {url}: {status}")

    def _exact(self, size):
        data = b""
        while len(data) < size:
            chunk = self.sock.recv(size - len(data))
            if not chunk:
                raise SystemExit("connection closed")
            data += chunk
        return data

    def send(self, message, opcode=1):
        payload = message.encode() if isinstance(message, str) else message
        mask = os.urandom(4)
        size = len(payload)
        if size < 126:
            header = struct.pack("!BB", 0x80 | opcode, 0x80 | size)
        elif size < 65536:
            header = struct.pack("!BBH", 0x80 | opcode, 0x80 | 126, size)
        else:
            header = struct.pack("!BBQ", 0x80 | opcode, 0x80 | 127, size)
        masked = bytes(byte ^ mask[index % 4] for index, byte in enumerate(payload))
        self.sock.sendall(header + mask + masked)

    def receive(self):
        """The next Pusher message as a dict; answers pings on the way."""
        while True:
            first, second = self._exact(2)
            opcode, size = first & 0x0F, second & 0x7F
            if size == 126:
                size = struct.unpack("!H", self._exact(2))[0]
            elif size == 127:
                size = struct.unpack("!Q", self._exact(8))[0]
            payload = self._exact(size)
            if opcode == 9:
                self.send(payload, opcode=10)
            elif opcode == 8:
                raise SystemExit(f"closed by the server: {payload[2:].decode(errors='replace')}")
            elif opcode == 1:
                message = json.loads(payload)
                if message.get("event") == "pusher:ping":
                    self.send(json.dumps({"event": "pusher:pong", "data": {}}))
                    continue
                return message

    def expect(self, event, deadline):
        while time.monotonic() < deadline:
            message = self.receive()
            if message.get("event") == event:
                return message
            if message.get("event") == "pusher:error":
                raise SystemExit(f"pusher error: {message.get('data')}")
        raise SystemExit(f"no {event} within {TIMEOUT} s")


def main(argv):
    if "--" not in argv or argv.index("--") != 4:
        raise SystemExit(__doc__)
    url, key_file, secret_file = argv[1:4]
    trigger = argv[5:]
    key, secret = read_secret(key_file), read_secret(secret_file)
    deadline = time.monotonic() + TIMEOUT
    client = Socket(url, key)
    established = client.expect("pusher:connection_established", deadline)
    socket_id = json.loads(established["data"])["socket_id"]
    signature = hmac.new(secret.encode(), f"{socket_id}:{CHANNEL}".encode(), hashlib.sha256).hexdigest()
    client.send(json.dumps({"event": "pusher:subscribe", "data": {"channel": CHANNEL, "auth": f"{key}:{signature}"}}))
    client.expect("pusher_internal:subscription_succeeded", deadline)
    subprocess.run(trigger, check=True, timeout=TIMEOUT)
    received = client.expect(EVENT, time.monotonic() + TIMEOUT)
    if received.get("channel") != CHANNEL:
        raise SystemExit(f"{EVENT} on the wrong channel: {received}")
    print(f"live smoke: {EVENT} received on {CHANNEL} through {url}")


if __name__ == "__main__":
    main(sys.argv)
