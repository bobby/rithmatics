#!/usr/bin/env python3
"""Offline/mock-only campaign assessment checks. Never reads credentials."""
import contextlib
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import urllib.error
import evaluate_campaign_dialogue as m


class Tests(unittest.TestCase):
    def test_offline_then_complete_mock_revision_chains(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            prepared = root / 'prepared'
            with patch.object(m.base.urllib.request, 'build_opener', side_effect=AssertionError('offline')):
                with contextlib.redirect_stdout(io.StringIO()):
                    m.prepare(prepared)
            plan = m.base.read(prepared / 'plan.json')
            self.assertEqual(plan['provider_calls'], 0)
            self.assertEqual(len(plan['authored']), 16)
            self.assertEqual(sum(r['expected_supported'] for r in plan['authored']), 8)
            self.assertEqual([r['case'] for r in plan['chains']], ['0', '3', '8', '16'])
            for row in plan['chains']:
                memory = row['job']['observation']['dialogue_context']['evidence']['accepted_memory']
                count = int(row['case'])
                self.assertEqual(memory['completed_encounters'], count)
                self.assertEqual(memory['current_encounter'], count + 1)
                if count:
                    self.assertEqual(memory['learning_event']['value']['source']['encounter'], 1)
                    self.assertEqual(memory['learning_event']['value']['source']['breached_arc'], 36)
            self.assertEqual(m.base.LIMIT, 79)  # Historical allowance configuration is untouched.
            plan['source_dirty'] = False
            m.base.save(prepared / 'plan.json', plan)
            (prepared / 'plan.sha256').write_text(m.base.sha((prepared / 'plan.json').read_bytes()))
            real_run = m.base.run

            def run(*args):
                return b'' if args == ('git', 'status', '--porcelain') else real_run(*args)

            labels = {m.base.sha(m.base.encoded(r['body'])): r['expected_supported'] for r in plan['authored']}
            calls = []

            class Opener:
                def open(self, request, timeout):
                    body = json.loads(request.data)
                    calls.append(body)
                    if body['model'] == m.base.SNAP:
                        digest = m.base.sha(m.base.encoded(body))
                        if digest in labels:
                            supported = labels[digest]
                        else:
                            # Every first review rejects; the one permitted revision then passes.
                            review_index = len(calls) - 16
                            supported = review_index % 4 == 0
                        response = {'model': m.base.SNAP, 'usage': {'input_tokens': 1, 'output_tokens': 0},
                                    'answers': {k: {'type': 'noul', 'noul': int(supported)}
                                                for k in ['facts', 'rules', 'roles', 'lesson']}}
                    else:
                        context = json.loads(body['messages'][1]['content'])
                        lesson = context['lessons'][0]
                        answer = {'observation': context['facts'][0], 'lesson': lesson['id'], 'text': lesson['guidance']}
                        response = {'model': m.base.SAVANT, 'usage': {'prompt_tokens': 1, 'completion_tokens': 1},
                                    'choices': [{'finish_reason': 'stop', 'message': {'content': json.dumps(answer)}}]}
                    return io.BytesIO(json.dumps(response).encode())

            with patch.object(m, 'LEDGER', root / 'allowance'), patch.object(m.base, 'run', side_effect=run), \
                    patch.object(m.base.urllib.request, 'build_opener', return_value=Opener()):
                # Integrity failures occur before an allowance or HTTP attempt exists.
                job_path = Path(plan['authored'][0]['path'])
                original = job_path.read_bytes()
                job_path.write_bytes(original + b'\n')
                with self.assertRaises(m.base.IntegrityError):
                    m.Live(prepared, root / 'bad-job', 'synthetic-secret-only')
                job_path.write_bytes(original)
                digest_path = prepared / 'plan.sha256'
                original_digest = digest_path.read_text()
                digest_path.write_text('invalid')
                with self.assertRaises(m.base.IntegrityError):
                    m.Live(prepared, root / 'bad-plan', 'synthetic-secret-only')
                digest_path.write_text(original_digest)
                self.assertFalse((root / 'allowance').exists())
                self.assertEqual(len(calls), 0)
                # Mutations after startup and during HTTP are terminal, not unavailable/retried.
                for tag, target, trigger_model, attempts in [
                    ('authored', Path(plan['authored'][0]['path']), m.base.SNAP, 1),
                    ('root-job', Path(plan['chains'][0]['directory']) / 'job.json', m.base.SAVANT, 17),
                    ('history', Path(plan['chains'][0]['directory']) / 'history.json', m.base.SAVANT, 17),
                ]:
                    original_bytes = target.read_bytes()

                    class MutatingOpener(Opener):
                        def open(self, request, timeout):
                            body = json.loads(request.data)
                            if body['model'] == trigger_model:
                                target.write_bytes(original_bytes + b'\n')
                            return super().open(request, timeout)

                    try:
                        with patch.object(m, 'LEDGER', root / (tag + '-allowance')), \
                                patch.object(m.base.urllib.request, 'build_opener', return_value=MutatingOpener()):
                            with self.assertRaises(RuntimeError):
                                m.live(prepared, root / (tag + '-failure'), 'synthetic-secret-only')
                    finally:
                        target.write_bytes(original_bytes)
                    failed = m.base.read(root / (tag + '-failure/report.json'))
                    self.assertEqual(failed['status'], 'stopped_after_local_failure')
                    self.assertEqual(failed['reservations'], attempts)
                    self.assertEqual(len(calls), attempts)
                    calls.clear()
                with contextlib.redirect_stdout(io.StringIO()):
                    m.live(prepared, root / 'live', 'synthetic-secret-only')
                self.assertTrue((root / 'allowance/claim.json').exists())
                # Changed prefix files make the spent plan unusable even before its one-use ledger guard.
                with self.assertRaises(m.base.IntegrityError):
                    m.live(prepared, root / 'repeat', 'synthetic-secret-only')
            report = m.base.read(root / 'live/report.json')
            self.assertEqual(report['status'], 'completed')
            self.assertEqual(report['reservations'], 32)
            self.assertEqual(len(calls), 32)
            self.assertEqual(len(list((root / 'allowance').glob('*.json'))), 33)
            self.assertTrue(all(r['supported'] == r['expected_supported'] for r in report['authored']))
            self.assertEqual(len(report['chains']), 4)
            for row in report['chains']:
                self.assertTrue(row['approved'])
                self.assertEqual(len(row['stages']), 4)
                pinned = row['stages'][0]['job']['observation']['dialogue_context']['evidence']['accepted_memory']
                for stage in row['stages']:
                    self.assertEqual(stage['job']['observation']['dialogue_context']['evidence']['accepted_memory'], pinned)
                    for key in ['replay_matches', 'checkpoint_reopen_matches', 'duplicate_receipt_matches']:
                        self.assertTrue(stage['accepted'][key])
                self.assertEqual(row['stages'][-1]['accepted']['source']['evidence']['accepted_memory'], pinned)
            self.assertNotIn('synthetic-secret-only', json.dumps(report))

    def test_caps_unavailable_and_terminal_failure(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            state = object.__new__(m.Live)
            state.plan = {}
            state.tools, state.output, state.ledger = {}, root, root / 'ledger'
            state.ledger.mkdir()
            state.key, state.continuation, state.previous = 'synthetic-secret-only', True, {}
            state.allowed = {'one', 'two', 'three'}
            state.report = {'status': 'running', 'reservations': 0, 'reserved_guard_usd': 0, 'calls': []}
            with patch.object(m, 'verify_clean'), patch.object(m.base.urllib.request, 'build_opener') as opener:
                opener.return_value.open.side_effect = TimeoutError()
                self.assertIsNone(state.call('one', {'model': m.base.SNAP}))
                with self.assertRaises(m.base.IntegrityError):
                    state.call('one', {'model': m.base.SNAP})
                with self.assertRaises(m.base.IntegrityError):
                    state.call('unapproved', {'model': m.base.SNAP})
                self.assertEqual(opener.return_value.open.call_count, 1)
                opener.return_value.open.side_effect = urllib.error.HTTPError('https://redacted.invalid', 401, 'unauthorized', {}, None)
                with self.assertRaises(RuntimeError):
                    state.call('two', {'model': m.base.SNAP})
                self.assertEqual(state.report['reservations'], 2)
                with self.assertRaises(ValueError):
                    state.call('three', {'model': m.base.SNAP})
                self.assertEqual(opener.return_value.open.call_count, 2)
                state.report['status'], state.report['reservations'] = 'running', 32
                with self.assertRaises(m.base.IntegrityError):
                    state.call('three', {'model': m.base.SNAP})
                self.assertEqual(opener.return_value.open.call_count, 2)


if __name__ == '__main__':
    unittest.main()
