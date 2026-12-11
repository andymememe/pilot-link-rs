"""Record a Palm NetSync connection and recognize its wake-up frame."""

import argparse
import socket
import struct


def read_exact(stream, size):
    data = stream.read(size)
    if data is None or len(data) != size:
        raise EOFError("peer disconnected before the frame was complete")
    return data


def read_wakeup(stream):
    first = read_exact(stream, 1)
    if first == b"\x90":
        transaction = None
        data = first + read_exact(stream, 21)
    else:
        header = first + read_exact(stream, 5)
        kind, transaction, size = struct.unpack(">BBI", header)
        if kind != 1 or size != 22:
            raise ValueError(f"unexpected NetSync header: {header.hex(' ')}")
        data = read_exact(stream, size)
    if data[:2] != b"\x90\x01":
        raise ValueError(f"unexpected NetSync wake-up payload: {data.hex(' ')}")
    return transaction, data


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--timeout", type=float, default=60)
    args = parser.parse_args()
    if args.timeout <= 0:
        parser.error("--timeout must be positive")

    with socket.socket() as listener:
        try:
            listener.settimeout(args.timeout)
        except (ValueError, OverflowError):
            parser.error("--timeout must be a finite, supported duration")
        listener.bind(("127.0.0.1", 14238))
        listener.listen(1)
        print("Listening on 127.0.0.1:14238", flush=True)
        try:
            connection, peer = listener.accept()
            with connection:
                print(f"TCP connected from {peer[0]}:{peer[1]}", flush=True)
                connection.settimeout(args.timeout)
                with connection.makefile("rb") as stream:
                    transaction, payload = read_wakeup(stream)
        except (TimeoutError, EOFError, ValueError, ConnectionError) as error:
            parser.exit(1, f"NetSync wake-up unverified: {error or 'timed out'}\n")
    frame = "headerless" if transaction is None else f"transaction {transaction:#04x}"
    print(f"NetSync wake-up received ({frame}): {payload.hex(' ')}")
    print("Probe ended after the first frame.")


if __name__ == "__main__":
    main()
