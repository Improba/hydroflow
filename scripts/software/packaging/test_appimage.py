"""Exercise the trial installer using inert files and an isolated XDG data directory."""
import tempfile
import unittest
from pathlib import Path

from appimage import IMAGE, app_directory, fingerprint, install, remove

REPOSITORY = Path(__file__).resolve().parents[3]
HEADER = bytes.fromhex('7f 45 4c 46 02 01 01 00 41 49 02 00 00 00 00 00 02 00 3e 00')


class AppImageTrialTests(unittest.TestCase):
    def setUp(self):
        base = REPOSITORY / '.work/packaging'
        base.mkdir(parents=True, exist_ok=True)
        scratch = tempfile.TemporaryDirectory(prefix='test-appimage-', dir=base)
        self.addCleanup(scratch.cleanup)
        self.trial = Path(scratch.name)
        self.image = self.trial / 'fixture.AppImage'
        self.image.write_bytes(HEADER + b'inert fixture')
        self.expected = fingerprint(self.image)
        self.study = self.trial / 'study'
        self.study.write_text('preserved study')

    def test_roundtrip_preserves_study(self):
        installed = install(self.trial, self.image, self.expected)
        self.assertEqual(fingerprint(installed), self.expected)
        with self.assertRaises(FileExistsError):
            install(self.trial, self.image, self.expected)
        remove(self.trial)
        self.assertFalse(installed.exists())
        self.assertEqual(self.study.read_text(), 'preserved study')

    def test_refuses_untrusted_bytes(self):
        with self.assertRaisesRegex(ValueError, 'trusted build digest'):
            install(self.trial, self.image, '0' * 64)
        self.image.write_bytes(b'wrong format')
        with self.assertRaisesRegex(ValueError, 'Type 2 AppImage'):
            install(self.trial, self.image, fingerprint(self.image))
        self.assertFalse(app_directory(self.trial).exists())

    def test_removal_refuses_changed_or_unowned_files(self):
        installed = install(self.trial, self.image, self.expected)
        installed.write_bytes(b'changed')
        with self.assertRaisesRegex(ValueError, 'trusted build digest'):
            remove(self.trial)
        installed.write_bytes(self.image.read_bytes())
        unknown = installed.parent / 'unowned'
        unknown.write_text('preserve')
        with self.assertRaisesRegex(ValueError, 'unexpected files'):
            remove(self.trial)
        self.assertEqual(fingerprint(installed), self.expected)
        self.assertEqual(unknown.read_text(), 'preserve')

    def test_refuses_symlinked_paths(self):
        target = self.trial / 'outside-data'
        target.mkdir()
        (self.trial / 'xdg-data').symlink_to(target, target_is_directory=True)
        with self.assertRaisesRegex(ValueError, 'regular XDG data directory'):
            install(self.trial, self.image, self.expected)
        self.assertEqual(list(target.iterdir()), [])
        (self.trial / 'xdg-data').unlink()
        installed = install(self.trial, self.image, self.expected)
        installed.unlink()
        (installed.parent / IMAGE).symlink_to(self.image)
        with self.assertRaisesRegex(ValueError, 'regular file'):
            remove(self.trial)
        self.assertEqual(fingerprint(self.image), self.expected)


if __name__ == '__main__':
    unittest.main()
