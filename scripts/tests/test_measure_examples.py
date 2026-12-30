"""Regression controls for the local timing launcher's Linux process lifecycle."""

import os
import signal
import subprocess
import sys
import tempfile
import textwrap
import time
import unittest
from pathlib import Path
from unittest.mock import patch

from scripts import measure_examples as measurement


@unittest.skipUnless(sys.platform == "linux" and hasattr(os, "pidfd_open"), "Linux pidfds required")
class ProcessControlTest(unittest.TestCase):
    def assert_timeout_reaps_worker(self, ignore_stop):
        with tempfile.TemporaryDirectory(prefix="hydroflow-timing-control-") as tmp:
            directory = Path(tmp)
            cli = directory / "cli"
            cli.write_text(f"#!{sys.executable}\n" + textwrap.dedent(f"""\
                import signal
                import subprocess
                import sys
                from pathlib import Path
                directory = Path(sys.argv[2]).parent
                worker_code = '''
                import os
                import signal
                from pathlib import Path
                signal.signal(signal.SIGTERM, signal.{'SIG_IGN' if ignore_stop else 'SIG_DFL'})
                Path({str(directory / 'ready')!r}).write_text(str(os.getpid()))
                signal.pause()
                '''
                worker = subprocess.Popen([sys.executable, "-c", worker_code], process_group=0)
                signal.signal(signal.SIGTERM, lambda *_: worker.terminate())
                (directory / "cli-ready").touch()
                (directory / "worker-exit").write_text(str(worker.wait()))
                """))
            cli.chmod(0o700)

            wait = measurement.wait_exit
            worker = []
            expired = False

            def expire_after_worker_starts(fd, deadline):
                nonlocal expired
                if not expired:
                    expired = True
                    ready = directory / "ready"
                    cli_ready = directory / "cli-ready"
                    end = time.monotonic() + 5
                    while time.monotonic() < end:
                        if cli_ready.exists() and ready.exists() and ready.stat().st_size:
                            worker.append(os.pidfd_open(int(ready.read_text())))
                            break
                        time.sleep(0.005)
                    return False
                return wait(fd, deadline)

            try:
                with (patch.object(measurement, "wait_exit", side_effect=expire_after_worker_starts),
                      patch.object(measurement, "STOP_GRACE_S", 0.1)):
                    with self.assertRaises(subprocess.TimeoutExpired):
                        measurement.launch(cli, directory, directory / "synthetic.json", True, 5)
                self.assertTrue(worker, "test worker never became ready")
                self.assertTrue(wait(worker[0], 0), "worker still active after timeout")
                expected = -signal.SIGKILL if ignore_stop else -signal.SIGTERM
                self.assertEqual(int((directory / "worker-exit").read_text()), expected)
            finally:
                for fd in worker:
                    os.close(fd)

    def test_timeout_drains_a_worker_in_its_own_process_group(self):
        self.assert_timeout_reaps_worker(ignore_stop=False)

    def test_forced_timeout_drains_a_worker_that_ignores_term(self):
        self.assert_timeout_reaps_worker(ignore_stop=True)


class PeakMemoryTest(unittest.TestCase):
    def test_parses_one_positive_linux_rss_record(self):
        prefix = "hydroflow-worker-peak-rss-kib="
        self.assertEqual(measurement.peak_rss_bytes(prefix + "4096"), 4 * 1024 * 1024)
        for malformed in ("", prefix + "-1", prefix + "true", prefix + "1\n" + prefix + "2"):
            with self.subTest(malformed=malformed), self.assertRaises(ValueError):
                measurement.peak_rss_bytes(malformed)
