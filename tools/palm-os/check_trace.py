"""Check recorded m130 SLP frames without opening a serial connection."""

from binascii import crc_hqx


def check_trace(path):
    streams = {"host to Palm": bytearray(), "Palm to host": bytearray()}
    with path.open(encoding="utf-8-sig") as source:
        for number, line in enumerate(source, 1):
            for direction, stream in streams.items():
                if line.startswith(direction):
                    label, sep, data = line.partition(":")
                    if not sep or label != direction:
                        raise ValueError(f"line {number}: invalid direction")
                    try:
                        stream.extend(bytes.fromhex(data))
                    except ValueError:
                        raise ValueError(f"line {number}: invalid hex") from None

    checked = skipped = 0
    for direction, stream in streams.items():
        offset = 0
        before_cmp = True
        while offset < len(stream):
            where = f"{direction} byte {offset}"
            header = stream[offset:offset + 10]
            if len(header) < 10 or header[:3] != b"\xbe\xef\xed":
                raise ValueError(f"{where}: invalid or truncated SLP header")
            size = 12 + int.from_bytes(header[6:8], "big")
            frame = stream[offset:offset + size]
            if len(frame) != size:
                raise ValueError(f"{where}: truncated frame")
            offset += size
            if crc_hqx(frame[:-2], 0) != int.from_bytes(frame[-2:], "big"):
                # The m130 capture has empty type 3 packets before the first CMP.
                if before_cmp and header[5] == 3 and size == 12:
                    skipped += 1
                    continue
                raise ValueError(f"{where}: CRC mismatch")
            if sum(header[:9]) % 256 != header[9]:
                raise ValueError(f"{where}: header checksum mismatch")
            if header[5] == 2 and frame[10:11] == b"\x01" and size > 12:
                before_cmp = False
            checked += 1
    return checked, skipped
