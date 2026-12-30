"""Deterministic local GeoTIFFs for the terrain recovery exercise."""
import struct


def raster(vertical):
    """Return a Float32 GeoTIFF; only the vertical reference differs between variants."""
    columns, rows = 32, 24
    keys = [(1024, 1), (1025, 1), (3072, 2154), (3076, 9001)]
    if vertical:
        keys += [(4096, 5720), (4099, 9001)]
    pixels = b''.join(struct.pack('<f', 40 + row / 8 + col / 16)
                      for row in range(rows) for col in range(columns))
    tags = [
        (256, 3, [columns]), (257, 3, [rows]), (258, 3, [32]), (259, 3, [1]),
        (262, 3, [1]), (273, 4, [0]), (277, 3, [1]), (278, 4, [rows]),
        (279, 4, [len(pixels)]), (339, 3, [3]), (33550, 12, [2, 2, 0]),
        (33922, 12, [0, 0, 0, 650000, 7000000, 0]),
        (34735, 3, [1, 1, 0, len(keys)] + [x for key, value in keys for x in (key, 0, 1, value)]),
        (42113, 2, list(b'-9999\0')),
    ]
    header = bytearray(8 + 2 + len(tags) * 12 + 4)
    struct.pack_into('<2sHIH', header, 0, b'II', 42, 8, len(tags))
    offset = len(header)
    blocks = []
    for i, (tag, kind, values) in enumerate(tags):
        entry = 10 + i * 12
        struct.pack_into('<HHI', header, entry, tag, kind, len(values))
        fmt = {2: 'B', 3: 'H', 4: 'I', 12: 'd'}[kind]
        data = struct.pack('<' + str(len(values)) + fmt, *values)
        if len(data) <= 4:
            header[entry + 8:entry + 8 + len(data)] = data
        else:
            struct.pack_into('<I', header, entry + 8, offset)
            offset += len(data)
            blocks.append(data)
    strip = next(i for i, (tag, _, _) in enumerate(tags) if tag == 273)
    struct.pack_into('<I', header, 10 + strip * 12 + 8, offset)
    return bytes(header) + b''.join(blocks) + pixels
