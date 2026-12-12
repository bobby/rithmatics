#!/usr/bin/env python3
"""Validate aggregate-only diagnostics and unchanged isolated native replay outcomes."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parent.parent
MARKER = 'RITHMATICS_POSE_REPLAY_OK '


def execute(godot, arguments, success=True, script=False):
    command = [godot, '--headless', '--path', str(ROOT / 'godot')]
    if script:
        command += ['--script', 'res://scripts/diagnostics_probe.gd']
    result = subprocess.run(command + ['--', *arguments], capture_output=True, text=True, timeout=30)
    output = result.stdout + result.stderr
    if success and (result.returncode or 'ERROR:' in output):
        raise RuntimeError(f'Diagnostics check failed: {output}')
    if not success and (result.returncode == 0 or MARKER in output):
        raise RuntimeError(f'Invalid diagnostics invocation did not fail closed: {output}')
    return output


def snapshot(output):
    rows = [json.loads(line[len(MARKER):]) for line in output.splitlines() if line.startswith(MARKER)]
    assert len(rows) == 1
    return rows[0]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('godot')
    args = parser.parse_args()
    replay = [f'--pose-replay={ROOT / "fixtures/poses/circle.json"}', '--pose-replay-fast']
    with tempfile.TemporaryDirectory(prefix='rithmatics-diagnostics-') as directory:
        root = Path(directory)
        contract = root / 'contract'
        contract.mkdir()
        output = execute(args.godot, [str(contract)], script=True)
        assert 'RITHMATICS_DIAGNOSTICS_CONTRACT_OK' in output
        execute(args.godot, [str(root), 'collision'], script=True, success=False)
        assert (root / 'collision/report.json').read_text() == 'preserve existing report'
        assert 'RITHMATICS_DIAGNOSTICS_STARTED' not in execute(args.godot, replay)
        baseline = snapshot(execute(args.godot, replay))
        capture = root / 'native'
        output = execute(args.godot, [*replay, f'--diagnostics={capture}'])
        assert snapshot(output) == baseline
        assert output.count('RITHMATICS_DIAGNOSTICS_OK') == 1
        report = json.loads((capture / 'report.json').read_text())
        assert report['context']['mode'] == 'pose_replay'
        assert report['stop_reason'] == 'tree_exit' and report['frames'] >= 1
        assert report['counters']['contact_begins'] == 1
        assert report['counters']['contact_lifts'] == 1
        assert report['counters']['contact_points'] == 97
        assert report['counters']['input_samples'] == 0  # Replay begins below the XR adapter.
        assert not report['xr_active_seen']
        assert set(report) == {'version', 'scope', 'context', 'stop_reason', 'elapsed_us',
                               'requested_duration_us', 'frames', 'intervals', 'invalid_clock_samples',
                               'frame_ms', 'counters', 'xr_active_seen'}
        assert set(report['context']) == {'mode', 'godot', 'os', 'arm64', 'headless'}
        assert (capture / 'report.json').stat().st_size < 4096
        original = (capture / 'report.json').read_bytes()
        execute(args.godot, [*replay, f'--diagnostics={capture}'], success=False)
        assert (capture / 'report.json').read_bytes() == original
        for options in [['--diagnostics'], ['--diagnostics=relative'], ['--diagnostics-seconds=5'],
                        [f'--diagnostics={root / "bad"}', '--diagnostics-seconds=601']]:
            execute(args.godot, [*replay, *options], success=False)
        assert not (root / 'bad').exists()
        smoke_capture = root / 'smoke'
        smoke = execute(args.godot, ['--smoke', f'--smoke-save={root / "isolated.json"}',
                                    f'--diagnostics={smoke_capture}'])
        assert 'RITHMATICS_SMOKE_OK' in smoke and 'RITHMATICS_TRACKING_PAUSE_OK' in smoke
        smoke_report = json.loads((smoke_capture / 'report.json').read_text())
        assert smoke_report['context']['mode'] == 'smoke'
        for counter in ['input_samples', 'input_unavailable_transitions', 'input_recoveries',
                        'contact_cancellations', 'interruption_requests']:
            assert smoke_report['counters'][counter] > 0, counter
        print('RITHMATICS_DIAGNOSTICS_TESTS_OK: deterministic statistics/limits; opt-in native state unchanged; no overwrite')


if __name__ == '__main__':
    main()
