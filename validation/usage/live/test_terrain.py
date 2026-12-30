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
            rejected = {'at_ms': 1.5, 'sha256': first_sha, 'status': 400}
            accepted = {'at_ms': 3.5, 'sha256': corrected_sha, 'status': 200}
            rows = [
                {'observed_at_ms': 1, 'selected_file': 'First.tif', 'selected_sha256': first_sha},
                {'observed_at_ms': 2, 'rejection': 'missing a vertical CRS or metre elevation units',
                 'terrain_imports': [rejected]},
                {'observed_at_ms': 3, 'selected_file': 'Corrected.tif', 'selected_sha256': corrected_sha,
                 'terrain_imports': [rejected]},
                {'observed_at_ms': 4, 'inspected_input_sha256': corrected_sha,
                 'terrain_imports': [rejected, accepted]},
                {'observed_at_ms': 5, 'launch_responses': [{'id': 'run-1', 'at_ms': 4.5}]},
                {'observed_at_ms': 6, 'monitor_id': 'run-1', 'monitor_state': 'completed'},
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
                    self.assertIn('observation_issue', terrain.capture(fixture, root))
                stale_first = dict(rows[0], terrain_imports=[rejected])
                save([stale_first] + rows[1:])
                self.assertIn('observation_issue', terrain.capture(fixture, root))
                stale_corrected = dict(rows[2], terrain_imports=[rejected, accepted])
                save(rows[:2] + [stale_corrected] + rows[3:])
                self.assertIn('observation_issue', terrain.capture(fixture, root))
                later_failure = {'at_ms': 3.8, 'sha256': corrected_sha, 'status': 400}
                stale_display = dict(rows[3], terrain_imports=[rejected, accepted, later_failure])
                save(rows[:3] + [stale_display] + rows[4:])
                self.assertIn('observation_issue', terrain.capture(fixture, root))
                early_launch = dict(rows[4], launch_responses=[{'id': 'run-1', 'at_ms': 3.9}])
                save(rows[:4] + [early_launch] + rows[5:])
                self.assertIn('observation_issue', terrain.capture(fixture, root))
                save(rows[:3])
                partial = terrain.capture(fixture, root)
                self.assertEqual(partial['events'], ['first_file_rejected', 'reason_shown'])
                self.assertEqual(partial['runs'], {})
                save(rows)
                archive.side_effect = ValueError('damaged archive')
                self.assertIn('archive unverified', terrain.capture(fixture, root)['observation_issue'])
                archive.side_effect = None
                (fixture / 'Corrected.tif').write_bytes(first)
                with self.assertRaises(ValueError):
                    terrain.capture(fixture, root)


if __name__ == '__main__':
    unittest.main()
