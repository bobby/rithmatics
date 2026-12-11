#!/usr/bin/env python3
"""Eight local-only v5/v11 tactical calls, with real parsing and accepted replay."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import time
import urllib.request

ROOT = Path(__file__).resolve().parent.parent
URL = 'http://127.0.0.1:8087'
MODEL = 'rithmatics-bonsai25-27b'
CASES = ['plain', 'braced-after-probe', 'scout-on-line', 'scout-off-line']


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args, **kwargs):
        raise ValueError('Local model redirect refused')


def run(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True, stderr=subprocess.PIPE)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True, help='fresh directory')
    parser.add_argument('--model-path', type=Path, required=True, help='existing pinned Bonsai GGUF')
    args = parser.parse_args()
    expected = json.loads((ROOT / 'fixtures/ai/bonsai25-runtime.json').read_text())
    digest = hashlib.sha256()
    with args.model_path.open('rb') as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b''):
            digest.update(chunk)
    if digest.hexdigest() != expected['sha256']:
        raise ValueError('Expected the previously approved pinned Bonsai model')
    opener = urllib.request.build_opener(NoRedirect)
    with opener.open(URL + '/v1/models', timeout=3) as response:
        models = json.loads(response.read(65537))
    if MODEL not in [row['id'] for row in models['data']]:
        raise ValueError('Local server must advertise the pinned alias')
    output = args.output.resolve()
    output.mkdir()
    report = {
        'source_commit': run('git', 'rev-parse', 'HEAD').strip(),
        'source_dirty': bool(run('git', 'status', '--porcelain').strip()),
        'model_sha256': digest.hexdigest(), 'server_model': MODEL,
        'requests_reserved': 0, 'max_generation_requests': 8, 'rows': [],
        'scope': 'local HTTP only;8-second timeout;no retries;alternating v5/v11 per case;shared warm cache;logical clock frozen;accepted replay is not realtime or tactical quality proof',
    }
    def save():
        (output / 'report.json').write_text(json.dumps(report, indent=2) + '\n')
    save()
    driver = str(ROOT / 'target/debug/examples/tactic_choice_eval')
    builder = str(ROOT / 'target/debug/examples/request_fixture')
    validator = str(ROOT / 'target/debug/examples/validate_choice')
    for version, command in [('v5', 'prepare'), ('v11', 'prepare-spatial')]:
        run(driver, command, str(output / version))
    for case in CASES:
        for version in ['v5', 'v11']:
            directory = output / version / case
            jobs = list((directory / 'history.ai').glob('*.request.json'))
            if len(jobs) != 1:
                raise ValueError('Expected one accepted pending job')
            job = json.loads(jobs[0].read_text())
            body = run(builder, str(jobs[0]), MODEL).strip()
            if len(body.encode()) > 32768 or report['requests_reserved'] >= 8:
                raise ValueError('Request budget exceeded')
            row = {'case': case, 'version': version, 'job': job, 'request_body': body,
                   'status': 'reserved', 'http_seconds': None}
            report['requests_reserved'] += 1
            report['rows'].append(row)
            save()  # Reservation precedes HTTP; never resume/retry a partial run.
            started = time.monotonic()
            try:
                request = urllib.request.Request(URL + '/v1/chat/completions', data=body.encode(), headers={'Content-Type': 'application/json'})
                with opener.open(request, timeout=8) as response:
                    raw = response.read(65537)
                row['http_seconds'] = time.monotonic() - started
                if len(raw) > 65536:
                    raise ValueError('Oversized model response')
                response_path = directory / 'local-response.json'
                response_path.write_bytes(raw)
                row['response'] = json.loads(raw)
                row['response_sha256'] = hashlib.sha256(raw).hexdigest()
                result = run(validator, '--chat', str(jobs[0]), str(response_path))
                result_path = directory / 'history.ai' / f"{job['id']}.result.json"
                result_path.write_text(result)
                run(driver, 'apply', str(output / version), case)
                accepted = json.loads((directory / 'accepted.json').read_text())
                row.update(status='accepted', result=json.loads(result), replay_matches=accepted['replay_matches'])
            except Exception as error:
                if row['http_seconds'] is None:
                    row['http_seconds'] = time.monotonic() - started
                row.update(status='unavailable', error_type=type(error).__name__)
            save()
            print(case, version, row['status'], round(row['http_seconds'], 3), flush=True)
    print(output / 'report.json')


if __name__ == '__main__':
    main()
