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
        assert withheld_report['assessment']['actions'][0]['ticks_after_due'] >= 120
        assert withheld_report['assessment']['actions'][0]['job_id'] == late['job_id']

        def scouts(self, mode, raw, body):
            if mode != 'choice': return original_forward(self, mode, raw, body)
            criteria = body['questions']['tactic']['criteria']
            return assessment.provider.encoded({'model': body['model'], 'usage': {'input_tokens': 1, 'output_tokens': 0},
                'answers': {'tactic': {'type': 'choice', 'choice': 'SendChalkling', 'confidence': 1,
                    'probabilities': {key: int(key == 'SendChalkling') for key in criteria}}}})

        with patch.object(assessment.Relay, 'forward', scouts):
            scout_report = assessment.execute(prepared, root / 'scouts')
        assert scout_report['status'] == 'completed_requires_semantic_review'
        assert [r['effect_kind'] for r in scout_report['assessment']['actions']] == ['scout'] * 4

        def ready(name):
            output = root / name
            relay = assessment.Relay(prepared, output, 'test-native-secret', False)
            spool = output / 'history.ai'
            spool.mkdir()
            assessment.provider.save(spool / 'budget.json', {'calls': 1, 'attempts': {str(first['job_id']): 1}}, True)
            assessment.provider.save(spool / f"{first['job_id']}.request.json", first['job'], True)
            return relay

        raw = assessment.provider.encoded(first['request'])
        for defect in ['transport', 'http', 'model', 'echo', 'escaped-echo', 'oversized', 'truncated', 'malformed']:
            relay = ready(defect)
            if defect == 'transport':
                forward = lambda *_: (_ for _ in ()).throw(urllib.error.URLError('synthetic failure'))
            elif defect == 'http':
                forward = lambda *_: (_ for _ in ()).throw(urllib.error.HTTPError('https://example.invalid', 402, 'synthetic', {}, None))
            else:
                response = copy.deepcopy(first['response'])
                if defect == 'model': response['model'] = 'unapproved-model'
                if defect in ['echo', 'escaped-echo']: response['echo'] = relay.key
                if defect == 'oversized': response['padding'] = 'x' * 65537
                if defect == 'truncated': response['choices'][0]['finish_reason'] = 'length'
                if defect == 'malformed': response['choices'][0]['message']['content'] = '{}'
                forward = lambda *_, response=response: assessment.provider.encoded(response)
                if defect == 'escaped-echo':
                    encoded = assessment.provider.encoded(response).replace(relay.key.encode(),
                        ''.join('\\u%04x' % ord(c) for c in relay.key).encode())
                    forward = lambda *_: encoded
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

        for defect in ['plan-pair', 'plan-reformat']:
            relay = ready(defect)
            plan_path, checksum_path = prepared / 'plan.json', prepared / 'plan.sha256'
            saved_plan, saved_checksum = plan_path.read_bytes(), checksum_path.read_bytes()
            changed = copy.deepcopy(plan)
            if defect == 'plan-pair': changed['scope'] += ' changed after startup'
            plan_path.write_text(json.dumps(changed, indent=4) + '\n')
            checksum_path.write_text(assessment.native.sha(plan_path) + '\n')
            try:
                with patch.object(relay, 'forward', side_effect=AssertionError('changed plan must stop')):
                    expect_failure(lambda: relay.call(raw))
                assert relay.report['reservations'] == 0 and relay.failure.is_set()
                assert assessment.native.read(relay.ledger / 'claim.json')['plan_sha256'] == relay.plan_digest
            finally:
                plan_path.write_bytes(saved_plan)
                checksum_path.write_bytes(saved_checksum)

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
        original_run = assessment.run
        def dirty(*args, **kwargs):
            return b'M synthetic-dirty-source' if args == ('git', 'status', '--porcelain') else original_run(*args, **kwargs)
        with patch.object(assessment, 'run', dirty):
            expect_failure(lambda: assessment.verify(prepared, plan, True))
    print('Native assessment: three mock sessions, legal scouts/withholding/late fallback and all failure/artifact guards passed')


if __name__ == '__main__':
    main()
