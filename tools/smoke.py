#!/usr/bin/env python3
"""Fail on Godot script/runtime errors even when the engine exits with status zero."""
import argparse
from pathlib import Path
import subprocess

parser = argparse.ArgumentParser()
parser.add_argument('godot', help='path to Godot (tested 4.6.3 and 4.7.2)')
args = parser.parse_args()
root = Path(__file__).resolve().parent.parent
for options in [['--editor', '--import', '--quit'], ['--', '--smoke']]:
    result = subprocess.run([args.godot, '--headless', '--path', str(root / 'godot'), *options],
                            cwd=root, text=True, capture_output=True, timeout=90)
    output = result.stdout + result.stderr
    print(output, end='')
    if result.returncode or 'ERROR:' in output or 'SCRIPT ERROR:' in output:
        raise SystemExit('Godot import/smoke failed; inspect output above')
    if options[-1] == '--smoke' and 'RITHMATICS_SMOKE_OK' not in output:
        raise SystemExit('Godot did not reach the complete smoke-test gate')
