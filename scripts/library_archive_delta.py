"""Version 2 archive frames: a page-offset table and the literal database pages."""
import hashlib
import struct
import zlib


PAGE_BYTES = 4096
LITERAL = 0xffffffff


def check_size(size):
    if type(size) is not int or not 0 < size <= PAGE_BYTES * LITERAL or size % PAGE_BYTES:
        raise ValueError("invalid page-aligned database length")


def page_key(data):
    return hashlib.blake2b(data, digest_size=16).digest()


def page_index(base):
    check_size(len(base))
    return {
        page_key(base[offset:offset + PAGE_BYTES]): offset // PAGE_BYTES
        for offset in range(0, len(base), PAGE_BYTES)
    }


def encode(data, base, index):
    check_size(len(data))
    offsets = bytearray()
    literals = bytearray()
    for pos in range(0, len(data), PAGE_BYTES):
        page = data[pos:pos + PAGE_BYTES]
        number = index.get(page_key(page))
        if number is None or base[number * PAGE_BYTES:(number + 1) * PAGE_BYTES] != page:
            number = LITERAL
            literals.extend(page)
        offsets.extend(struct.pack("<I", number))
    return zlib.compress(struct.pack("<I", len(offsets)) + offsets + literals, 3)


def decode(path, part, size, base):
    check_size(size)
    table_bytes = (size // PAGE_BYTES) * 4
    frame_limit = 4 + table_bytes + size
    # zlib's compressBound for default deflate settings.
    compressed_limit = frame_limit + (frame_limit >> 12) + (frame_limit >> 14) + (frame_limit >> 25) + 13
    if type(part.get("bytes")) is not int or not 0 < part["bytes"] <= compressed_limit:
        raise ValueError("invalid delta part length")
    with path.open("rb") as stream:
        encoded = stream.read(part["bytes"] + 1)
    if len(encoded) != part["bytes"] or hashlib.sha256(encoded).hexdigest() != part["sha256"]:
        raise ValueError("delta part differs from its manifest")
    inflater = zlib.decompressobj()
    frame = inflater.decompress(encoded, frame_limit + 1)
    if len(frame) > frame_limit or not inflater.eof or inflater.unused_data:
        raise ValueError("invalid compressed delta frame")
    cursor = 4 + table_bytes
    if len(frame) < cursor or int.from_bytes(frame[:4], "little") != table_bytes:
        raise ValueError("invalid delta page table")
    result = bytearray()
    for (number,) in struct.iter_unpack("<I", frame[4:cursor]):
        if number == LITERAL:
            if cursor + PAGE_BYTES > len(frame):
                raise ValueError("truncated literal page")
            result.extend(frame[cursor:cursor + PAGE_BYTES])
            cursor += PAGE_BYTES
        else:
            start = number * PAGE_BYTES
            if start + PAGE_BYTES > len(base):
                raise ValueError("delta references a page outside its base")
            result.extend(base[start:start + PAGE_BYTES])
    if cursor != len(frame):
        raise ValueError("unexpected data after literal pages")
    return result
