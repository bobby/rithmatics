#!/usr/bin/env python3
"""Transfer scoped AI spool files over authorized ADB; never runs a model/provider."""
import argparse
import hashlib
import fcntl
import json
import os
from pathlib import Path
import re
import shlex
import subprocess
import time

PACKAGES = ['org.rithmatics.androidxrlab', 'org.rithmatics.openxrlab', 'org.rithmatics.laboratory', 'org.rithmatics.questlab']
REMOTE = 'files/demo-history-v2.ai'
JOB_NAME = re.compile(r'([1-9][0-9]{0,19})\.request\.json\Z')


def identity(raw):
    value = json.loads(raw)
    if (set(value) != {'transport_version', 'stream_id', 'domain_schema', 'ruleset'}
        or type(value['transport_version']) is not int or value['transport_version'] != 1
        or type(value['domain_schema']) is not int or value['domain_schema'] != 2
        or value['ruleset'] != 'demo-adaptation-v2'
        or not isinstance(value['stream_id'], str) or not re.fullmatch('[0-9a-f]{64}', value['stream_id'])):
        raise ValueError('Incompatible app spool identity')
    return value


def atomic(path, data):
    pending = path.with_suffix('.bridge-pending')
    with pending.open('wb') as stream:
        os.chmod(pending, 0o600)
        stream.write(data)
        stream.flush()
        os.fsync(stream.fileno())
    pending.replace(path)


class Adb:
    def __init__(self, executable, serial, package):
        self.command = [executable, '-s', serial, 'exec-out']
        self.package = package

    def execute(self, script, data=None, limit=66_049):
        command = 'run-as ' + shlex.quote(self.package) + ' sh -c ' + shlex.quote(script)
        result = subprocess.run([*self.command, command], input=data, capture_output=True, timeout=10)
        if result.returncode or len(result.stdout) > limit:
            raise RuntimeError('ADB app sandbox unavailable or operation rejected')
        return result.stdout

    def read(self, name, limit):
        if not re.fullmatch(r'(transport\.json|[1-9][0-9]{0,19}\.request\.json)', name):
            raise ValueError('Invalid remote spool name')
        return self.execute(f'head -c {limit+1} {REMOTE}/{name}', limit=limit)

    def requests(self):
        script = f'n=0; for f in {REMOTE}/*.request.json; do if [ -f "$f" ]; then n=$((n+1)); [ "$n" -le 16 ] || exit 42; basename "$f"; fi; done'
        return self.execute(script, limit=8192).decode().splitlines()

    def publish(self, name, data):
        if not re.fullmatch(r'[0-9a-f]{64}\.[1-9][0-9]{0,19}\.bridge\.json', name) or len(data) > 66_048:
            raise ValueError('Invalid bridge delivery')
        # Scope is rechecked by the authoritative receiver, not trusted to a shell race guard.
        path = REMOTE + '/' + name
        self.execute(f'if [ -f {path} ]; then exit 0; fi; cat > {path}.pending && mv {path}.pending {path}', data=data)


def cancel_inactive(directory, active):
    for pending in directory.glob('*.request.json'):
        if pending.name.removesuffix('.request.json') not in active:
            cancelled = pending.with_name(pending.name.replace('.request.json', '.cancelled.json'))
            if not cancelled.exists(): atomic(cancelled, b'{}')
            # Keep immutable request bytes for reconnect/conflict detection and receipts.


def sync(device, root):
    first = device.read('transport.json', 1024)
    scope = identity(first)
    names = device.requests()
    if len(names) > 16 or len(set(names)) != len(names):
        raise ValueError('Too many or duplicate active jobs')
    jobs = {}
    for name in names:
        match = JOB_NAME.fullmatch(name)
        if not match or int(match[1]) > 2**64-1:
            raise ValueError('Invalid app request filename')
        raw = device.read(name, 32768)
        job = json.loads(raw)
        if type(job.get('id')) is not int or job['id'] != int(match[1]):
            raise ValueError('Request ID mismatch')
        jobs[match[1]] = raw
    if device.read('transport.json', 1024) != first:
        raise RuntimeError('App save changed while reading jobs; retry a fresh pass')
    directory = root / scope['stream_id']
    directory.mkdir(parents=True, exist_ok=True, mode=0o700)
    binding = directory/'transport.json'
    if binding.exists() and binding.read_bytes() != first:
        raise ValueError('Host spool identity conflict')
    if not binding.exists(): atomic(binding, first)
    # Cancel only after obtaining a complete, stable snapshot; an unplug is not cancellation.
    current = root/'current.json'
    previous = None
    if current.exists():
        previous = json.loads(current.read_bytes())
        old = previous.get('stream_id')
        if set(previous) != {'stream_id'} or not isinstance(old, str) or not re.fullmatch('[0-9a-f]{64}', old):
            raise ValueError('Invalid host bridge binding')
        if old != scope['stream_id']:
            cancel_inactive(root/old, set())
    cancel_inactive(directory, set(jobs))
    if previous != {'stream_id':scope['stream_id']}:
        atomic(current, json.dumps({'stream_id':scope['stream_id']}).encode())
    delivered = 0
    for number, raw in jobs.items():
        request = directory/(number+'.request.json')
        if request.exists() and request.read_bytes() != raw:
            raise ValueError('Immutable host request conflict')
        if not request.exists(): atomic(request, raw)
        request.with_name(number+'.cancelled.json').unlink(missing_ok=True)
        outcome = None
        result = directory/(number+'.result.json')
        failure = directory/(number+'.failure.json')
        if result.exists():
            with result.open('rb') as stream: result_raw = stream.read(65537)
            if len(result_raw) > 65536: raise ValueError('Oversized worker result')
            parsed = json.loads(result_raw)
            if type(parsed.get('job_id')) is not int or parsed['job_id'] != int(number):
                raise ValueError('Worker result ID mismatch')
            # Preserve the worker's exact JSON numeric/text bytes inside the envelope.
            outcome = b'{"Result":' + result_raw + b'}'
        elif failure.exists():
            outcome = b'"Unavailable"' # Never copy provider error text/credentials to the device.
        if outcome is not None:
            header = json.dumps({'transport_version':1, 'stream_id':scope['stream_id'],
                                 'request_sha256':hashlib.sha256(raw).hexdigest()}, separators=(',', ':')).encode()
            envelope = header[:-1] + b',"outcome":' + outcome + b'}'
            device.publish(scope['stream_id']+'.'+number+'.bridge.json', envelope)
            delivered += 1
    return {'stream_id':scope['stream_id'], 'host_spool':str(directory), 'active':len(jobs), 'delivered':delivered}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--adb', default='adb')
    parser.add_argument('--serial', required=True, help='explicit authorized device serial; never auto-select')
    parser.add_argument('--package', choices=PACKAGES, default=PACKAGES[0])
    parser.add_argument('--host-root', type=Path, required=True)
    parser.add_argument('--watch', action='store_true', help='poll for at most one hour; no provider invocation')
    args = parser.parse_args()
    device = Adb(args.adb, args.serial, args.package)
    root = args.host_root.resolve()
    root.mkdir(parents=True, exist_ok=True, mode=0o700)
    with (root/'.bridge.lock').open('a') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        deadline = time.monotonic() + 3600
        while True:
            print(json.dumps(sync(device, root)), flush=True)
            if not args.watch or time.monotonic() >= deadline: break
            time.sleep(0.5)


if __name__ == '__main__':
    main()
