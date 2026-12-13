#!/usr/bin/env python3
"""Offline native assessment/guard checks. Never uses hosted APIs or credentials."""
import argparse
import copy
import json
from pathlib import Path
import tempfile
import time
from unittest.mock import patch
import urllib.error

import evaluate_native_rival as assessment


def expect_failure(call):
    try:
        call()
    except (ValueError, RuntimeError, FileExistsError):
        return
    raise AssertionError('Unsafe or repeated action was permitted')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('godot')
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix='rithmatics-native-assessment-') as directory:
        root = Path(directory)
        prepared = root / 'prepared'
        # Preparation cannot use HTTP, read .env or claim the real allowance.
        with patch.object(assessment.urllib.request, 'build_opener', side_effect=AssertionError('offline')):
            plan = assessment.prepare(prepared, args.godot)
        assessment.verify(prepared, plan, False)
        with patch.dict(assessment.os.environ, {'SUBQ_API_KEY': 'must-not-reach-children'}):
            assert 'SUBQ_API_KEY' not in assessment.native.clean_env()
            report = assessment.execute(prepared, root / 'normal')
        assert report['status'] == 'completed_requires_semantic_review' and report['reservations'] == 14
        assert all(r['approved'] for r in report['assessment']['dialogue'])
        assert len(report['assessment']['actions']) == 4
        assert not report['hosted'] and report['assessment']['semantic_quality'] == 'unreviewed'
        first = report['calls'][0]

        # Withholding and a slow first tactic must remain measured outcomes.
        original_answer = assessment.native.Fixtures.answer
        original_forward = assessment.Relay.forward
        delayed = set()

        def withheld(self, body):
            if 'questions' in body and 'facts' in body['questions']:
                self.reviews = 0
            return original_answer(self, body)

        def slow(self, mode, raw, body):
            if mode == 'choice' and not delayed:
                delayed.add(True)
                time.sleep(6)
            return original_forward(self, mode, raw, body)

        with patch.object(assessment.native.Fixtures, 'answer', withheld), patch.object(assessment.Relay, 'forward', slow):
            withheld_report = assessment.execute(prepared, root / 'withheld')
        assert withheld_report['status'] == 'completed_requires_semantic_review'
        assert not any(r['approved'] for r in withheld_report['assessment']['dialogue'])
        assert withheld_report['assessment']['actions'][0]['source'] == 'scripted-fallback'
        late = [r for r in withheld_report['assessment']['calls'] if r['kind'] == 'Tactic'][0]
        assert late['expired_or_canceled'] and not late['accepted_completion']

        def ready(name):
            output = root / name
            relay = assessment.Relay(prepared, output, 'test-native-secret', False)
            spool = output / 'history.ai'
            spool.mkdir()
            assessment.provider.save(spool / 'budget.json', {'calls': 1, 'attempts': {str(first['job_id']): 1}}, True)
            assessment.provider.save(spool / f"{first['job_id']}.request.json", first['job'], True)
            return relay

        raw = assessment.provider.encoded(first['request'])
        for defect in ['transport', 'model', 'echo', 'truncated', 'malformed']:
            relay = ready(defect)
            if defect == 'transport':
                forward = lambda *_: (_ for _ in ()).throw(urllib.error.URLError('synthetic failure'))
            else:
                response = copy.deepcopy(first['response'])
                if defect == 'model': response['model'] = 'unapproved-model'
                if defect == 'echo': response['echo'] = relay.key
                if defect == 'truncated': response['choices'][0]['finish_reason'] = 'length'
                if defect == 'malformed': response['choices'][0]['message']['content'] = '{}'
                forward = lambda *_, response=response: assessment.provider.encoded(response)
            with patch.object(relay, 'forward', side_effect=forward) as operation:
                expect_failure(lambda: relay.call(raw))
                expect_failure(lambda: relay.call(raw))
                assert operation.call_count == 1
            assert relay.report['reservations'] == 1 and relay.failure.is_set()
            assert assessment.native.read(relay.ledger / '1.json')['job_id'] == first['job_id']
            assert not any(relay.key.encode() in p.read_bytes() for p in relay.output.rglob('*') if p.is_file())
            expect_failure(lambda: assessment.Relay(prepared, relay.output, 'test-native-secret', False))

        relay = ready('repeat')
        relay.call(raw)
        assessment.provider.save(relay.output / 'history.ai/budget.json', {'calls': 2, 'attempts': {str(first['job_id']): 2}})
        with patch.object(relay, 'forward', side_effect=AssertionError('must not retry')):
            expect_failure(lambda: relay.call(raw))
        assert relay.report['reservations'] == 1

        for defect in ['body', 'limit', 'artifact', 'registry']:
            relay = ready('guard-' + defect)
            modified = copy.deepcopy(first['request'])
            restore = None
            if defect == 'body': modified['temperature'] = 999
            elif defect == 'limit': relay.report['reservations'] = assessment.LIMIT
            else:
                path = prepared / ('executables/subq_eval' if defect == 'artifact' else 'project/.godot/extension_list.cfg')
                path.chmod(0o700)
                restore = path, path.read_bytes()
                path.write_bytes(restore[1] + b'changed')
            try:
                with patch.object(relay, 'forward', side_effect=AssertionError('no provider I/O')):
                    expect_failure(lambda: relay.call(assessment.provider.encoded(modified)))
            finally:
                if restore: restore[0].write_bytes(restore[1])

        # Constructor-only simulation, patched ledger/validation; no provider I/O.
        with patch.object(assessment, 'LEDGER', root / 'one-use'), patch.object(assessment, 'verify'), \
                patch.object(assessment.urllib.request, 'build_opener', side_effect=AssertionError('offline')):
            assessment.Relay(prepared, root / 'claim1', 'test-native-secret', True)
            expect_failure(lambda: assessment.Relay(prepared, root / 'claim2', 'test-native-secret', True))
        assert not report['hosted'] and not withheld_report['hosted']
        saved = (prepared / 'plan.sha256').read_bytes()
        (prepared / 'plan.sha256').write_text('changed')
        expect_failure(lambda: assessment.Relay(prepared, root / 'bad-plan', 'test-native-secret', False))
        (prepared / 'plan.sha256').write_bytes(saved)
        dirty = copy.deepcopy(plan)
        dirty['source_dirty'] = True
        expect_failure(lambda: assessment.verify(prepared, dirty, True))
    print('Native assessment: two mock sessions, withholding/late fallback, failure/no-retry/echo and artifact guards passed')


if __name__ == '__main__':
    main()
