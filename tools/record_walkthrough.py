#!/usr/bin/env python3
"""Record the isolated synthetic desktop loop with existing Godot/system encoders."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import struct
import subprocess
import sys

ROOT = Path(__file__).resolve().parent.parent
MARKER = 'RITHMATICS_WALKTHROUGH_OK '


def validate_report(report):
    if report['version'] != 1 or report['presentation_fps'] != 30 or report['frames'] != 1310:
        raise ValueError('Unexpected walkthrough protocol')
    rows = report['checkpoints']
    if len(rows) != 16 or [row['stage'] for row in rows] != list(range(16)):
        raise ValueError('Incomplete walkthrough')
    if any(row['pending_ai'] != 0 for row in rows):
        raise ValueError('Unexpected model jobs in scripted walkthrough')
    if rows[0]['chalk'] != 5000 or len(rows[1]['player_arcs']) != 48 or rows[3]['chalk'] != 0 or rows[4]['chalk'] != 5000:
        raise ValueError('Preparation/depletion/refill was not demonstrated')
    damaged = [i for i, arc in enumerate(rows[6]['player_arcs']) if arc['damage'] > 0]
    if not damaged:
        raise ValueError('No actual player arc damage')
    arc = damaged[0]
    before, after = rows[6]['player_arcs'][arc], rows[8]['player_arcs'][arc]
    if before['damage'] != after['damage'] or after['material'] <= before['material']:
        raise ValueError('Repair did not preserve damage/add material')
    outcome = rows[9]['live_phase']
    if outcome not in ('Won', 'Lost') or rows[9]['encounters'] != 1:
        raise ValueError('No completed duel')
    if rows[10]['phase'] != 'Dueling' or rows[10]['live_phase'] != outcome or rows[11]['phase'] != outcome:
        raise ValueError('Historical before/after view does not match live outcome')
    if not rows[12]['diameter_unlocked'] or rows[13]['encounters'] != 1 or rows[15]['braces'] != 1:
        raise ValueError('Study/rematch/learned construction missing')


def parse_output(result):
    output = result.stdout + result.stderr
    reports = [json.loads(line[len(MARKER):]) for line in output.splitlines() if line.startswith(MARKER)]
    if result.returncode or 'ERROR:' in output or 'SCRIPT ERROR:' in output or len(reports) != 1:
        raise ValueError('Walkthrough failed; inspect capture.log')
    validate_report(reports[0])
    return reports[0]


def digest(path):
    value = hashlib.sha256()
    with path.open('rb') as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b''):
            value.update(chunk)
    return value.hexdigest()


def avi_header(path):
    with path.open('rb') as stream:
        header = stream.read(4096)
    if header[:4] != b'RIFF' or header[8:12] != b'AVI ':
        raise ValueError('Expected Godot AVI output')
    offset = header.find(b'avih')
    if offset < 0 or len(header) < offset + 64:
        raise ValueError('Missing AVI main header')
    values = struct.unpack_from('<14I', header, offset + 8)
    if values[4] <= 0 or (values[8], values[9]) != (1440, 900) or abs(values[0] - 1_000_000 / 30) > 1:
        raise ValueError('Unexpected AVI duration/dimensions/FPS')
    return {'frames': values[4], 'width': values[8], 'height': values[9], 'microseconds_per_frame': values[0]}


def convert_movie(movie, output, provenance):
    encoder = shutil.which('avconvert')
    if not encoder:
        return
    mp4 = output / 'walkthrough.mp4'
    try:
        converted = subprocess.run([encoder, '--source', str(movie), '--preset', 'PresetHighestQuality', '--output', str(mp4)],
                                   text=True, capture_output=True, timeout=180)
        (output / 'conversion.log').write_text(converted.stdout + converted.stderr)
        provenance['mp4_conversion_succeeded'] = converted.returncode == 0 and mp4.is_file() and mp4.stat().st_size > 0
    except (subprocess.TimeoutExpired, OSError) as error:
        provenance['mp4_conversion_succeeded'] = False
        provenance['mp4_conversion_error'] = str(error)
        (output / 'conversion.log').write_text(str(error) + '\n')
    if provenance['mp4_conversion_succeeded']:
        provenance['artifacts'][mp4.name] = {'bytes': mp4.stat().st_size, 'sha256': digest(mp4)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--godot', default='godot')
    parser.add_argument('--output', type=Path, required=True, help='fresh directory')
    args = parser.parse_args()
    output = args.output.resolve()
    if ROOT in output.parents and ROOT / 'build' not in output.parents:
        parser.error('Repository output must be under build/')
    output.mkdir(parents=True, exist_ok=False)
    frames = output / 'frames'
    frames.mkdir()
    version = subprocess.check_output([args.godot, '--version'], text=True).strip()
    if not version.startswith('4.7.2.stable.'):
        parser.error('Capture pins Godot4.7.2 stable')
    build = subprocess.run([sys.executable, str(ROOT / 'tools/build.py')], cwd=ROOT, text=True, capture_output=True, timeout=300)
    (output / 'build.log').write_text(build.stdout + build.stderr)
    if build.returncode:
        raise RuntimeError('Native build failed')
    movie = output / 'walkthrough.avi'
    result = subprocess.run([args.godot, '--path', str(ROOT / 'godot'), '--xr-mode', 'off', '--resolution', '1440x900',
                             '--fixed-fps', '30', '--disable-vsync', '--write-movie', str(movie), '--', '--walkthrough',
                             '--walkthrough-output=' + str(frames)], cwd=ROOT, text=True, capture_output=True, timeout=180)
    (output / 'capture.log').write_text(result.stdout + result.stderr)
    report = parse_output(result)
    header = avi_header(movie)
    if abs(header['frames'] - report['frames']) > 2:
        raise ValueError('Rendered frame count differs from presentation')
    images = sorted(frames.glob('*.png'))
    if [path.name for path in images] != [f'{index:02}.png' for index in range(16)]:
        raise ValueError('Missing checkpoint images')
    provenance = {
        'source_commit': subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip(),
        'source_dirty': bool(subprocess.check_output(['git', 'status', '--porcelain'], cwd=ROOT)),
        'godot': version, 'scope': report['scope'], 'walkthrough': report, 'avi_header': header,
        'artifacts': {movie.name: {'bytes': movie.stat().st_size, 'sha256': digest(movie)}},
        'frame_sha256': {path.name: digest(path) for path in images},
        'new_provider_calls': 0, 'hardware_tests': 'unrun',
    }
    convert_movie(movie, output, provenance)
    (output / 'report.json').write_text(json.dumps(provenance, indent=2) + '\n')
    print(output / 'report.json')


if __name__ == '__main__':
    main()
