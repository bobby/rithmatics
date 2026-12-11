#!/usr/bin/env python3
"""Exercise the real Godot fingertip/deposition path without hardware or player saves."""
import argparse
import copy
import json
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parent.parent
MARKER = 'RITHMATICS_POSE_REPLAY_OK '


def run(godot, path, fps=None, success=True, plain=False):
    options = [] if plain else (['--pose-replay-fast'] if fps is None else ['--pose-replay-exit'])
    command = [godot, '--headless', '--path', str(ROOT / 'godot')]
    if fps:
        command += ['--fixed-fps', str(fps)]
    command += ['--', f'--pose-replay={path}', *options]
    result = subprocess.run(command, text=True, capture_output=True, timeout=60)
    output = result.stdout + result.stderr
    reports = [line[len(MARKER):] for line in output.splitlines() if line.startswith(MARKER)]
    if success:
        if result.returncode or 'ERROR:' in output or len(reports) != 1:
            raise RuntimeError(f'Replay failed: {command}\n{output}')
        return json.loads(reports[0])
    if result.returncode == 0 or reports:
        raise RuntimeError(f'Invalid trace did not fail closed: {path}\n{output}')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('godot', help='Godot executable; rebuild extension before running')
    args = parser.parse_args()
    baseline = json.loads((ROOT / 'fixtures/poses/circle.json').read_text())
    with tempfile.TemporaryDirectory(prefix='rithmatics-poses-') as directory:
        root = Path(directory)
        for scenario in ['circle', 'dropout', 'frame-change', 'timestamp-gap', 'stale', 'jitter', 'unterminated']:
            trace = copy.deepcopy(baseline)
            samples = trace['samples']
            if scenario == 'dropout':
                samples[48]['tracked'] = False
            elif scenario == 'frame-change':
                for sample in samples[48:]:
                    sample['frame_id'] = 2
            elif scenario == 'timestamp-gap':
                for sample in samples[48:]:
                    sample['time_us'] += 200000
            elif scenario == 'stale':
                samples[48]['time_us'] = samples[47]['time_us']
            elif scenario == 'jitter':
                for index, sample in enumerate(samples[:-1]):
                    sample['position'][0] += 0.0003 * (index % 3 - 1)
            elif scenario == 'unterminated':
                samples.pop()
            broken = scenario in ['dropout', 'frame-change', 'timestamp-gap', 'unterminated']
            # End checks on truncated contact run before implicit EOF cancellation.
            samples[-1]['expect'] = {
                'defense': not broken,
                'pending': scenario == 'unterminated',
                'chalk_min': 17950,
                'chalk_max': 18100,
            }
            path = root / f'{scenario}.json'
            path.write_text(json.dumps(trace))
            fast = run(args.godot, path)
            for fps in [30, 144]:
                paced = run(args.godot, path, fps)
                if fast != paced:
                    raise RuntimeError(f'{scenario}: rendering cadence changed accepted state ({fps} FPS)')
            if fast['snapshot']['pending_stroke'] is not None:
                raise RuntimeError(f'{scenario}: contact remained open at EOF')
            print(f'{scenario}: identical fast/30/144 FPS; chalk={fast["snapshot"]["player"]["chalk"]}')
        invalid = [None, {}, {'version': 2}, copy.deepcopy(baseline), copy.deepcopy(baseline), copy.deepcopy(baseline)]
        invalid[3]['samples'][1]['at_us'] = invalid[3]['samples'][0]['at_us']
        invalid[4]['samples'][0]['position'] = [False, 0, 0]
        invalid[5]['samples'][-1]['expect'] = {'defense': False}
        for index, trace in enumerate(invalid):
            path = root / f'invalid-{index}.json'
            path.write_text(json.dumps(trace))
            run(args.godot, path, success=False)
        run(args.godot, root / 'missing.json', success=False)
        # A failed expectation must also exit nonzero in ordinary visual mode.
        run(args.godot, root / 'invalid-5.json', success=False, plain=True)
        for scenario in ['lift', 'eof', 'auto-flush', 'timed-flush']:
            count = 64 if scenario == 'auto-flush' else 3 if scenario in ['lift', 'timed-flush'] else 2
            samples = [dict(at_us=i * 100, time_us=i * 100, frame_id=1,
                            position=[5 + i * .002, 0, .75], tracked=True, engaged=True)
                       for i in range(count)]
            if scenario == 'lift':
                samples[-1]['engaged'] = False
            elif scenario == 'timed-flush':
                samples[-1]['at_us'] = samples[-1]['time_us'] = 60000
            path = root / f'rejected-{scenario}.json'
            path.write_text(json.dumps(dict(version=1, space='arena-local-meters', samples=samples)))
            # Schema-valid positions outside the authority's ±4 m drawing bounds.
            run(args.godot, path, success=False)
            run(args.godot, path, success=False, plain=True)
        print('16 malformed/missing/failed-expectation/authority-rejection runs failed closed')
    print('RITHMATICS_POSE_TESTS_OK')


if __name__ == '__main__':
    main()
