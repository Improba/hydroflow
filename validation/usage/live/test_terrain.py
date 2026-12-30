"""Controls for recovery observation ordering and independent file pins."""
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import terrain


class CaptureTests(unittest.TestCase):
    def test_order_and_missing_evidence(self):
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp)
            fixture = base / 'fixture'
            fixture.mkdir()
            root = base / 'runs'
            root.mkdir()
            first = terrain.raster(False)
            corrected = terrain.raster(True)
            (fixture / 'First.tif').write_bytes(first)
            (fixture / 'Corrected.tif').write_bytes(corrected)
            first_sha, corrected_sha = terrain.sha(first), terrain.sha(corrected)
            (fixture / 'fixture.json').write_text(json.dumps({
                'corrected_sha256': corrected_sha, 'missing_field': 'vertical reference'}))
            rows = [
                {'selected_file': 'First.tif', 'selected_sha256': first_sha},
                {'rejection': 'missing a vertical CRS or metre elevation units',
                 'terrain_imports': [{'sha256': first_sha, 'status': 400}]},
                {'selected_file': 'Corrected.tif', 'selected_sha256': corrected_sha},
                {'inspected_input_sha256': corrected_sha,
                 'terrain_imports': [{'sha256': corrected_sha, 'status': 200}]},
                {'launches': ['run-1']},
                {'monitor_id': 'run-1', 'monitor_state': 'completed'},
            ]
            observations = base / 'browser-observations.jsonl'

            def save(items):
                observations.write_text(''.join(json.dumps(item) + '\n' for item in items))

            with patch('archive.Archive') as archive, patch.object(terrain, 'inputs_for', return_value={}):
                archive.return_value.normalized.return_value = {'id': 'run-1'}
                save(rows)
                self.assertEqual(len(terrain.capture(fixture, root)['events']), 5)
                for index in range(len(rows)):
                    save(rows[:index] + rows[index + 1:])
                    with self.assertRaises(ValueError):
                        terrain.capture(fixture, root)
                save([{'launches': ['run-1']}] + rows)
                with self.assertRaises(ValueError):
                    terrain.capture(fixture, root)
                save(rows)
                (fixture / 'Corrected.tif').write_bytes(first)
                with self.assertRaises(ValueError):
                    terrain.capture(fixture, root)


if __name__ == '__main__':
    unittest.main()
