#!/usr/bin/env python3
"""Run the synthetic loop and reject unsafe developer-mode combinations."""
import argparse
import copy
from pathlib import Path
import subprocess
import tempfile
from unittest.mock import patch

from record_walkthrough import MARKER, ROOT, convert_movie, parse_output, validate_report


def run(godot, arguments):
    return subprocess.run([godot, '--headless', '--path', str(ROOT / 'godot'),
                           '--fixed-fps', '30', '--', *arguments],
                          text=True, capture_output=True, timeout=90)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('godot', help='rebuild extension before running')
    args = parser.parse_args()
    report = parse_output(run(args.godot, ['--walkthrough']))
    # A success marker alone must not hide omitted evidence or altered mechanics.
    for corrupt in ['missing', 'ai', 'repair', 'outcome', 'review', 'progress']:
        broken = copy.deepcopy(report)
        rows = broken['checkpoints']
        if corrupt == 'missing': rows.pop()
        elif corrupt == 'ai': rows[4]['pending_ai'] = 1
        elif corrupt == 'repair':
            for arc in rows[8]['player_arcs']: arc['material'] = 0
        elif corrupt == 'outcome': rows[9]['live_phase'] = 'Dueling'
        elif corrupt == 'review': rows[10]['phase'] = 'Won'
        elif corrupt == 'progress': rows[15]['braces'] = 0
        try:
            validate_report(broken)
        except ValueError:
            continue
        raise RuntimeError('Incomplete evidence passed validation: ' + corrupt)
    with tempfile.TemporaryDirectory(prefix='rithmatics-walkthrough-test-') as directory:
        root = Path(directory)
        sentinel = root / 'keep.txt'
        sentinel.write_text('preserve existing files')
        invalid = [
            ['--walkthrough-output=' + str(root)],
            ['--walkthrough-typo'],
            ['--walkthrough', '--walkthrough'],
            ['--walkthrough', '--walkthrough-output='],
            ['--walkthrough', '--smoke'],
            ['--walkthrough', '--pose-replay-fast'],
            ['--walkthrough', '--capture=' + str(root / 'forbidden.png')],
            ['--walkthrough', '--spatial-menu-preview'],
            ['--walkthrough', '--unknown'],
            ['--walkthrough', '--walkthrough-output=' + str(root)],
        ]
        for arguments in invalid:
            result = run(args.godot, arguments)
            if result.returncode == 0 or MARKER in result.stdout + result.stderr:
                raise RuntimeError('Invalid walkthrough accepted: ' + repr(arguments))
        if sorted(path.name for path in root.iterdir()) != ['keep.txt'] or sentinel.read_text() != 'preserve existing files':
            raise RuntimeError('Rejected capture changed existing files')
        for failure in [subprocess.TimeoutExpired('avconvert', 180), OSError('encoder unavailable')]:
            provenance = {'artifacts': {'walkthrough.avi': {'sha256': 'retained'}}}
            with patch('record_walkthrough.shutil.which', return_value='/fake/avconvert'), patch('record_walkthrough.subprocess.run', side_effect=failure):
                convert_movie(root / 'walkthrough.avi', root, provenance)
            if provenance['mp4_conversion_succeeded'] or 'walkthrough.avi' not in provenance['artifacts'] or not (root / 'conversion.log').is_file():
                raise RuntimeError('Optional encoder failure lost successful capture provenance')
    print('Walkthrough: 16 stages; 6 invalid reports, 10 invalid modes and 2 encoder failures checked')


if __name__ == '__main__':
    main()
