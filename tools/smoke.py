#!/usr/bin/env python3
"""Fail on Godot script/runtime errors even when the engine exits with status zero."""
import argparse
from pathlib import Path
import subprocess
import tempfile

parser = argparse.ArgumentParser()
parser.add_argument('godot', help='path to Godot (tested 4.6.3 and 4.7.2)')
args = parser.parse_args()
root = Path(__file__).resolve().parent.parent
with tempfile.TemporaryDirectory(prefix='rithmatics-smoke-') as directory:
    for options in [['--editor', '--import', '--quit'], ['--', '--smoke', f'--smoke-save={directory}/progression.json']]:
        result = subprocess.run([args.godot, '--headless', '--path', str(root / 'godot'), *options],
                            cwd=root, text=True, capture_output=True, timeout=90)
        output = result.stdout + result.stderr
        print(output, end='')
        if result.returncode or 'ERROR:' in output or 'SCRIPT ERROR:' in output:
            raise SystemExit('Godot import/smoke failed; inspect output above')
        if '--smoke' in options and any(marker not in output for marker in
                                       ['RITHMATICS_SMOKE_OK', 'RITHMATICS_PROGRESSION_OK', 'RITHMATICS_GUIDED_DIALOGUE_OK', 'RITHMATICS_REVIEWED_DIALOGUE_OK', 'RITHMATICS_LOADOUT_OK', 'RITHMATICS_SIMPLE_BOUNDARY_OK', 'RITHMATICS_SPATIAL_MENU_OK', 'RITHMATICS_TRACKING_PAUSE_OK', 'RITHMATICS_ARC_INSPECTION_OK', 'RITHMATICS_SLATE_PLACEMENT_OK', 'RITHMATICS_DIALOGUE_RECOVERY_OK', 'RITHMATICS_ENGAGEMENT_OK']):
            raise SystemExit('Godot did not reach the complete smoke-test gate')
