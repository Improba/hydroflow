"""Small launcher tests with a dummy executable, no wave replay."""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import patch_trial as trial


class Trial(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.exe = self.root / 'stub'
        self.exe.write_text("""#!/bin/sh
set -eu
test "$1" = wave
test "$4" = 0
test -z "$(ls -A "$5")"
for name in eta psi gradient flux pressure; do
    printf %s "$2" > "$5/$name.bin"
done
printf '{"output_bytes":5}\\n'
""")
        self.exe.chmod(0o700)

    def test_only_identical_copies_are_recycled(self):
        first = trial.launch(self.exe, self.root/'first', 'W', 'two')
        self.assertEqual(first['payload_bytes'], 5)
        trial.launch(self.exe, self.root/'second', 'W', 'two', first)
        self.assertTrue((self.root/'second'/'receipt.json').is_file())
        self.assertFalse((self.root/'second'/'eta.bin').exists())
        with self.assertRaisesRegex(ValueError, 'Output changed'):
            trial.launch(self.exe, self.root/'third', 'O', 'two', first)
        for directory in ('first', 'third'):
            self.assertTrue(all((self.root/directory/key).is_file() for key in trial.FILES))
        with self.assertRaises(FileExistsError):
            trial.launch(self.exe, self.root/'first', 'O', 'two')

    def test_paired_decision(self):
        def compare(times):
            return trial.comparison(
                [{'patch': {'elapsed_ns': t}, 'control': {'elapsed_ns': 100}} for t in times],
                'patch', 'control')
        self.assertTrue(compare([80, 90, 90, 95, 105])['passed'])
        self.assertFalse(compare([80, 89, 90, 100, 105])['passed'])
        self.assertFalse(compare([80, 90, 91, 95, 98])['passed'])


if __name__ == '__main__':
    unittest.main()
