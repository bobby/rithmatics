#!/usr/bin/env python3
"""Offline request/summary checks. Never reads credentials or executes inference."""
import contextlib
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import prepare_grounded_memory as m

class Tests(unittest.TestCase):
    def test_prepared_cases_and_sourced_compact_narration(self):
        with tempfile.TemporaryDirectory() as root:
            out=Path(root)/'prepared'
            with patch.object(m.base.urllib.request,'build_opener',side_effect=AssertionError('offline')):
                with contextlib.redirect_stdout(io.StringIO()):m.prepare(out)
            r=m.base.read(out/'report.json');self.assertEqual(r['provider_calls'],0);self.assertEqual(len(r['cases']),28)
            self.assertEqual(sum(row['expected_supported']for row in r['cases']),14)
            for row in r['cases']:
                self.assertEqual(row['generation_job']['prompt_version'],'sera-v14');self.assertEqual(row['review_job']['prompt_version'],'sera-review-v6')
                self.assertEqual(row['generation_job']['observation']['dialogue_context']['catalog_version'],'dialogue-evidence-v2')
                self.assertEqual(row['atomic_review_request']['state']['trusted_sources']['evidence']['diameter_brace_rule']['eligible_arcs_per_diameter'],6)
                for key in ['generation_request','atomic_review_request','chat_review_request']:self.assertNotIn('expected_supported',json.dumps(row[key]))
            self.assertEqual(len(r['memory']),2)
            for row in r['memory']:
                s=row['summary'];self.assertEqual(s['learning_event']['value']['learner'],'Player');self.assertEqual(s['learning_event']['value']['source']['breached_arc'],36)
                self.assertEqual(len(s['recent_outcomes']),3);self.assertLess(len(json.dumps(s)),3000)
                body=row['request'];payload=json.loads(body['messages'][1]['content']);self.assertEqual(payload['accepted_memory_summary'],s)
                schema=body['response_format']['json_schema']['schema'];self.assertEqual(set(schema['properties']),{'reply'})
                self.assertNotIn('visible_events',json.dumps(body));self.assertEqual(s['current_encounter'],s['completed_encounters']+1)
            first=r['memory'][0]['summary'];self.assertEqual(first['last_breach']['value']['breached_arc'],5)
            self.assertNotEqual(first['last_breach']['value'],first['learning_event']['value']['source'])
if __name__=='__main__':unittest.main()
