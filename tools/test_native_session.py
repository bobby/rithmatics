#!/usr/bin/env python3
"""Native HTTP integration plus adversarial evidence/mode checks; no inference."""
import argparse
import copy
from pathlib import Path
import subprocess
import tempfile

import validate_native_session as session


def rejected(call):
    try:
        call()
    except (ValueError, KeyError):
        return
    raise RuntimeError('Corrupted evidence was accepted')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('godot')
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix='rithmatics-native-session-test-') as directory:
        root = Path(directory)
        output = root / 'session'
        report = session.validate(output, args.godot)
        assert report['passed'] and report['http_calls'] == 15
        original = session.read(output / 'audit.json')
        for defect in ['charge', 'early', 'tool', 'completion', 'revision', 'pending']:
            audit = copy.deepcopy(original)
            for batch in audit['batches']:
                events = batch['events']
                for event in events:
                    if defect == 'charge' and 'ChalkSpent' in event and event['ChalkSpent']['actor'] == 'Rival':
                        event['ChalkSpent']['amount'] = 0
                    if defect == 'early' and 'AiRequested' in event and event['AiRequested']['job']['kind'] == 'Tactic':
                        event['AiRequested']['job']['scheduled_tick'] += 1000
                    if defect == 'tool' and 'ProjectileLaunched' in event:
                        event['ProjectileLaunched']['projectile']['tool'] = 'RoundWave'
                    if defect == 'revision' and 'AiCompleted' in event:
                        verdict = event['AiCompleted']['result']['output'].get('DialogueAssessment')
                        if verdict: verdict['verdict'] = 'Supported'
                if defect == 'completion' and any('RivalScheduled' in e for e in events):
                    batch['events'] = [e for e in events if 'AiCompleted' not in e]
            if defect == 'pending': audit['state']['pending_ai'] = [{'id': 1}]
            rejected(lambda: session.verify_audit(audit))

        existing = root / 'existing'
        existing.mkdir()
        sentinel = existing / 'history.json'
        sentinel.write_text('preserve owner data')
        config = existing / 'config.json'
        session.save(config, {'version': 1, 'phase': 1})
        modes = [
            ['--provider-session='],
            ['--rival-conversation', '--provider-session=/nonexistent/session.json'],
            ['--rival-conversation', '--provider-session=' + str(config)],
            ['--rival-conversation', '--provider-session=' + str(config), '--smoke'],
            ['--rival-conversation', '--provider-session=' + str(config), '--campaign-dialogue'],
        ]
        for arguments in modes:
            result = subprocess.run([args.godot, '--headless', '--path', str(session.ROOT / 'godot'),
                                     '--xr-mode', 'off', '--', *arguments], env=session.clean_env(),
                                    text=True, capture_output=True, timeout=20)
            assert result.returncode != 0 and 'RITHMATICS_PROVIDER_STAGE' not in result.stdout
        assert sentinel.read_text() == 'preserve owner data'
        assert sorted(p.name for p in existing.iterdir()) == ['config.json', 'history.json']
        try:
            session.validate(output, args.godot)
        except FileExistsError:
            pass
        else:
            raise RuntimeError('Existing session resumed or overwritten')
    print('Native session: two processes, 15 mock HTTP calls, 6 corrupted audits and 5 invalid modes rejected')


if __name__ == '__main__':
    main()
