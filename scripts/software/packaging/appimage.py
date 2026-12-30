#!/usr/bin/env python3
"""Install or remove a verified unsigned AppImage inside a disposable trial."""
import argparse
import hashlib
import re
import shutil
import stat
from pathlib import Path

REPOSITORY = Path(__file__).resolve().parents[3]
IMAGE = 'HydroFlow.AppImage'
RECEIPT = 'payload.sha256'


def fingerprint(path):
    if not stat.S_ISREG(path.lstat().st_mode):
        raise ValueError(f'expected a regular file: {path}')
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def check_image(path, expected):
    if not re.fullmatch(r'[0-9a-f]{64}', expected) or fingerprint(path) != expected:
        raise ValueError('AppImage differs from the trusted build digest')
    with path.open('rb') as stream:
        header = stream.read(20)
    if header[:6] != b'\x7fELF\x02\x01' or header[8:11] != b'AI\x02' or header[18:20] != b'\x3e\x00':
        raise ValueError('expected an x86-64 Type 2 AppImage')


def app_directory(trial):
    # The trial's XDG_DATA_HOME is isolated from its study root and the user's home.
    data = trial / 'xdg-data'
    if data.is_symlink() or (data.exists() and not data.is_dir()):
        raise ValueError('expected a regular XDG data directory in the trial')
    return data / 'hydroflow-packaging-trial'


def install(trial, source, expected):
    check_image(source, expected)
    destination = app_directory(trial)
    destination.parent.mkdir(exist_ok=True, mode=0o700)
    destination.mkdir(mode=0o700)
    image = destination / IMAGE
    receipt = destination / RECEIPT
    try:
        with image.open('xb') as output, source.open('rb') as stream:
            shutil.copyfileobj(stream, output)
        check_image(image, expected)
        image.chmod(0o700)
        with receipt.open('x') as output:
            output.write(expected + '\n')
    except BaseException:
        receipt.unlink(missing_ok=True)
        image.unlink(missing_ok=True)
        destination.rmdir()
        raise
    return image


def remove(trial):
    destination = app_directory(trial)
    if destination.is_symlink() or not destination.is_dir():
        raise ValueError('expected a regular per-user trial installation')
    if {entry.name for entry in destination.iterdir()} != {IMAGE, RECEIPT}:
        raise ValueError('installation contains unexpected files')
    receipt = destination / RECEIPT
    if not stat.S_ISREG(receipt.lstat().st_mode):
        raise ValueError('expected a regular installation receipt')
    check_image(destination / IMAGE, receipt.read_text().strip())
    (destination / IMAGE).unlink()
    receipt.unlink()
    destination.rmdir()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('label')
    commands = parser.add_subparsers(dest='operation', required=True)
    add = commands.add_parser('install')
    add.add_argument('image', type=Path)
    add.add_argument('sha256', help='SHA-256 from the trusted build record')
    commands.add_parser('remove')
    options = parser.parse_args()
    base = REPOSITORY / '.work/packaging'
    if not re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9_-]*', options.label):
        parser.error('expected a trial label')
    trial = base / options.label
    try:
        if trial.resolve(strict=True) != trial or not trial.is_dir():
            raise ValueError('expected a regular directory inside .work/packaging')
        if options.operation == 'install':
            print(install(trial, options.image, options.sha256))
        else:
            remove(trial)
            print('Removed the trial application.')
    except (OSError, ValueError) as error:
        parser.exit(1, f'{error}\n')


if __name__ == '__main__':
    main()
