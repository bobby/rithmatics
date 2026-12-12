#!/usr/bin/env python3
"""Offline formatter/projection checks; no provider, credentials or allowance required."""
import contextlib
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import prepare_dialogue_evidence as preparation

class EvidencePreparationTests(unittest.TestCase):
    def test_fresh_cases_and_owned_memory_stay_outside_live_execution(self):
        with tempfile.TemporaryDirectory() as root:
            root=Path(root)/'prepared'
            with patch.object(preparation.transport.urllib.request,'build_opener',side_effect=AssertionError('offline only')):
                with contextlib.redirect_stdout(io.StringIO()): preparation.prepare(root)
            report=preparation.transport.read(root/'report.json')
            self.assertEqual(report['provider_calls'],0)
            self.assertEqual(len(report['cases']),24)
            self.assertEqual(sum(row['expected_supported'] for row in report['cases']),12)
            self.assertEqual(len({row['case'] for row in report['cases']}),24)
            for row in report['cases']:
                self.assertEqual(row['generation_job']['prompt_version'],'sera-v13')
                self.assertEqual(row['review_job']['prompt_version'],'sera-review-v5')
                sources=row['atomic_review_request']['state']['trusted_sources']
                self.assertEqual(sources['evidence']['player_progression']['owner'],'Player')
                self.assertEqual(sources['speech_perspective']['first_person'],'Rival')
                for key in ['generation_request','chat_review_request','atomic_review_request']:
                    raw=json.dumps(row[key])
                    self.assertNotIn('expected_supported',raw)
                    self.assertNotIn('training_loadout',raw)
                    self.assertNotIn('player_chalk',raw)
            for row in report['memory']:
                self.assertEqual(row['projection_version'],'player-owned-memory-v2')
                self.assertTrue(row['truth']['player_diameter_bracing_learned'])
                self.assertNotIn('diameter_bracing_learned',row['truth'])
                self.assertNotIn('expected_supported',json.dumps(row['request']))
                context=json.loads(row['request']['messages'][1]['content'])
                if row['case'].endswith('events'):
                    learned=[e for e in context['visible_events'] if 'TechniqueLearned' in e['event']]
                    self.assertEqual(len(learned),1)
                    self.assertTrue(all(e['learner']=='Player' for e in learned))

if __name__=='__main__':unittest.main()
