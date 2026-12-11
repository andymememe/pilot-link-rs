"""Connect one local CloudpilotEmu page to a test serial endpoint."""

import argparse
import os
import select
from contextlib import ExitStack
from functools import partial
from http.server import ThreadingHTTPServer
from pathlib import Path
from threading import Lock
from time import monotonic

from serve import EmulatorFiles


MAX_TRANSFER = 65547  # SLP header, maximum payload and CRC.


class SerialBridge(EmulatorFiles):
    def __init__(self, *args, endpoint, trace, **kwargs):
        self.endpoint = endpoint
        self.trace = trace
        super().__init__(*args, **kwargs)

    def log_request(self, code="-", size="-"):
        if self.path != "/serial" or str(code) != "200":
            super().log_request(code, size)

    def do_GET(self):
        if self.path != "/serial":
            super().do_GET()
            return
        if not self.serial_request():
            return
        try:
            data = self.endpoint.read()
        except OSError as error:
            self.send_error(502, str(error))
            return
        self.record("host to Palm", data)
        self.reply(data)

    def do_POST(self):
        if not self.serial_request():
            return
        try:
            length = int(self.headers.get("Content-Length", "0"))
        except ValueError:
            length = 0
        if not 0 < length <= MAX_TRANSFER:
            self.send_error(400, "Invalid serial data length")
            return
        self.connection.settimeout(2)
        try:
            data = self.rfile.read(length)
            if len(data) != length:
                self.send_error(400, "Incomplete serial data")
                return
            self.endpoint.write(data)
        except OSError as error:
            self.send_error(502, str(error))
            return
        self.record("Palm to host", data)
        self.reply(b"")

    def serial_request(self):
        if self.path != "/serial":
            self.send_error(404)
            return False
        if (self.headers.get("Host") != f"127.0.0.1:{self.server.server_port}"
                or self.headers.get("X-Palm-Serial") != "1"):
            self.send_error(403)
            return False
        return True

    def record(self, direction, data):
        if self.trace and data:
            print(f"{direction}: {data.hex(' ')}", flush=True)

    def reply(self, data):
        self.send_response(200)
        self.send_header("Content-Type", "application/octet-stream")
        self.send_header("Content-Length", str(len(data)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(data)


class PtyEndpoint:
    def __init__(self, stack):
        import tty

        self.master, slave = os.openpty()
        stack.callback(os.close, self.master)
        stack.callback(os.close, slave)
        tty.setraw(slave)
        self.name = os.ttyname(slave)
        self.read_lock = Lock()

    def read(self):
        with self.read_lock:
            if select.select([self.master], [], [], 0.1)[0]:
                return os.read(self.master, 4096)
        return b""

    def write(self, data):
        deadline = monotonic() + 2
        remaining = memoryview(data)
        while remaining:
            if not select.select([], [self.master], [], max(0, deadline - monotonic()))[1]:
                raise TimeoutError("PTY write timed out")
            remaining = remaining[os.write(self.master, remaining[:1024]):]


class ComEndpoint:
    def __init__(self, stack, port):
        from serial import Serial

        self.serial = stack.enter_context(Serial(port, 9600, timeout=0.1, write_timeout=2))
        self.read_lock = Lock()

    def read(self):
        with self.read_lock:
            return self.serial.read(self.serial.in_waiting or 1)

    def write(self, data):
        self.serial.write(data)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--port", type=int, default=8088)
    parser.add_argument("--com", help="bridge side of an existing virtual COM pair")
    parser.add_argument("--trace", action="store_true", help="print test serial bytes")
    args = parser.parse_args()
    if not args.directory.is_dir():
        parser.error("directory must be an extracted CloudpilotEmu release")

    with ExitStack() as stack:
        try:
            endpoint = ComEndpoint(stack, args.com) if args.com else PtyEndpoint(stack)
        except ImportError as error:
            parser.error(f"PTY needs Linux, and --com needs pyserial ({error})")
        if not args.com:
            print(f"Serial endpoint: {endpoint.name}", flush=True)
        handler = partial(SerialBridge, directory=str(args.directory.resolve()),
                          endpoint=endpoint, trace=args.trace)
        with ThreadingHTTPServer(("127.0.0.1", args.port), handler) as server:
            print(f"http://127.0.0.1:{server.server_port}/serial.html?bridge", flush=True)
            server.serve_forever()


if __name__ == "__main__":
    main()
