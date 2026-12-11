#!/usr/bin/env python3
"""Build the extension and copy the native artifact into Godot's declared library path."""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import sys

parser = argparse.ArgumentParser()
parser.add_argument('--release', action='store_true')
parser.add_argument('--android', action='store_true', help='requires cargo-ndk and ANDROID_NDK_HOME')
args = parser.parse_args()
root = Path(__file__).resolve().parent.parent
profile = 'release' if args.release else 'debug'
command = ['cargo']
if args.android:
    if not os.environ.get('ANDROID_NDK_HOME'):
        parser.error('set ANDROID_NDK_HOME to the Android NDK installation')
    command += ['ndk', '-t', 'arm64-v8a', '-o', str(root / 'godot/bin/android')]
command += ['build', '--locked', '-p', 'engine_adapter']
if args.release:
    command += ['--release']
environment = os.environ.copy()
if args.android:
    # Keep ARM64 LOAD segments compatible with Android's 16 KiB page-size devices.
    environment['RUSTFLAGS'] = environment.get('RUSTFLAGS', '') + ' -C link-arg=-Wl,-z,max-page-size=16384'
subprocess.run(command, cwd=root, env=environment, check=True)
if not args.android:
    name = {'darwin': 'libengine_adapter.dylib', 'linux': 'libengine_adapter.so', 'win32': 'engine_adapter.dll'}[sys.platform]
    destination = root / 'godot/bin' / name
    destination.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(root / 'target' / profile / name, destination)
    print(destination)
    # Register before the editor's first discovery pass (documented gdext setup).
    # Preserve any other extension registrations, including future vendor plugins.
    registry = root / 'godot/.godot/extension_list.cfg'
    registry.parent.mkdir(parents=True, exist_ok=True)
    entries = registry.read_text().splitlines() if registry.exists() else []
    if 'res://rithmatics.gdextension' not in entries:
        entries.append('res://rithmatics.gdextension')
        registry.write_text('\n'.join(entries) + '\n')
