"""Retrieve or check the two pinned Córdoba workbooks without a spreadsheet app."""

import argparse
import hashlib
from pathlib import Path
import struct
import tempfile
import tomllib
import urllib.request
import zlib


def fetch(archive_url, archive_size, member):
    offset, end = member["offset"], member["end"]
    count = end - offset + 1
    request = urllib.request.Request(
        archive_url, headers={"Range": f"bytes={offset}-{end}"}
    )
    with urllib.request.urlopen(request, timeout=30) as response:
        expected = f"bytes {offset}-{end}/{archive_size}"
        if response.status != 206 or response.headers.get("Content-Range") != expected:
            raise ValueError(f"{member['path']}: server did not return the pinned range")
        body = response.read(count + 1)
    if len(body) != count:
        raise ValueError(f"{member['path']}: incomplete archive member")

    signature, _, flags, method, _, _, crc32, compressed, size, name, extra = (
        struct.unpack_from("<4s5H3I2H", body)
    )
    data_offset = 30 + name + extra
    if (
        signature != b"PK\x03\x04"
        or flags != 0
        or method != 8
        or body[30:30 + name] != member["path"].encode()
        or crc32 != member["crc32"]
        or size != member["bytes"]
        or compressed != member["compressed_bytes"]
        or len(body) != data_offset + compressed
    ):
        raise ValueError(f"{member['path']}: archive member header mismatch")

    inflater = zlib.decompressobj(wbits=-15)
    data = inflater.decompress(body[data_offset:], member["bytes"] + 1)
    if not inflater.eof or inflater.unused_data:
        raise ValueError(f"{member['path']}: invalid DEFLATE payload")
    return data


def verify(data, member):
    if (
        len(data) != member["bytes"]
        or zlib.crc32(data) != member["crc32"]
        or hashlib.sha256(data).hexdigest() != member["sha256"]
    ):
        raise ValueError(f"{member['path']}: size or digest mismatch")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--check", action="store_true", help="check local files only")
    options = parser.parse_args()
    with Path(__file__).with_name("cordoba.toml").open("rb") as stream:
        manifest = tomllib.load(stream)
    if not options.check:
        options.directory.mkdir(parents=True, exist_ok=True)
    for member in manifest["member"]:
        target = options.directory / Path(member["path"]).name
        if options.check:
            verify(target.read_bytes(), member)
        else:
            data = fetch(manifest["archive_url"], manifest["archive_size"], member)
            verify(data, member)
            with tempfile.NamedTemporaryFile(dir=options.directory, delete=False) as stream:
                temporary = Path(stream.name)
                try:
                    stream.write(data)
                    stream.close()
                    temporary.replace(target)
                finally:
                    temporary.unlink(missing_ok=True)
        print(f"{member['sha256']}  {target.name}")


if __name__ == "__main__":
    main()
