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


def local_opener():
    return urllib.request.build_opener(urllib.request.ProxyHandler({}), NoRedirect)


def prepare_tools():
    host = next(line.split(': ', 1)[1] for line in run('rustc', '-vV').splitlines() if line.startswith('host: '))
    run('cargo', 'build', '--offline', '--locked', '--target-dir', str(ROOT / 'target'), '--target', host,
        '-p', 'state_local', '--example', 'tactic_choice_eval', '-p', 'ai_worker', '--example', 'request_fixture', '--example', 'validate_choice')
    directory = ROOT / 'target' / host / 'debug/examples'
    return {name: {'path': str(directory / name), 'sha256': hashlib.sha256((directory / name).read_bytes()).hexdigest()}
            for name in ['tactic_choice_eval', 'request_fixture', 'validate_choice']}


def wait_idle(opener):
    started = time.monotonic()
    while time.monotonic() - started < 60:
        with opener.open(URL + '/slots', timeout=3) as response:
            slots = json.loads(response.read(65537))
        if not isinstance(slots, list) or not slots or any('is_processing' not in slot for slot in slots):
            raise ValueError('Local server must expose slot processing status')
        if all(slot['is_processing'] is False for slot in slots):
            return time.monotonic() - started
        time.sleep(0.1)
    raise TimeoutError('Previous local inference did not drain; stop instead of queueing another')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True, help='fresh directory')
    parser.add_argument('--model-path', type=Path, required=True, help='existing pinned Bonsai GGUF')
    args = parser.parse_args()
    tools = prepare_tools()
    expected = json.loads((ROOT / 'fixtures/ai/bonsai25-runtime.json').read_text())
    digest = hashlib.sha256()
    with args.model_path.open('rb') as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b''):
            digest.update(chunk)
    if digest.hexdigest() != expected['sha256']:
        raise ValueError('Expected the previously approved pinned Bonsai model')
    opener = local_opener()
    with opener.open(URL + '/v1/models', timeout=3) as response:
        models = json.loads(response.read(65537))
    if MODEL not in [row['id'] for row in models['data']]:
        raise ValueError('Local server must advertise the pinned alias')
    wait_idle(opener)
    with opener.open(URL + '/props', timeout=3) as response:
        properties = json.loads(response.read(65537))
    output = args.output.resolve()
    output.mkdir()
    report = {
        'source_commit': run('git', 'rev-parse', 'HEAD').strip(),
        'source_dirty': bool(run('git', 'status', '--porcelain').strip()),
        'model_sha256': digest.hexdigest(), 'server_model': MODEL, 'executables': tools,
        'context_tokens_reported': properties['default_generation_settings']['n_ctx'],
        'requests_reserved': 0, 'max_generation_requests': 8, 'rows': [],
        'scope': 'proxy-disabled loopback HTTP;8-second socket timeout (not the worker total deadline);no retries;alternating v5/v11 per case;shared warm cache;wait for idle slot before each call;no cancellation queue carryover;logical clock frozen;accepted replay is not realtime or tactical quality proof',
    }
    def save():
        (output / 'report.json').write_text(json.dumps(report, indent=2) + '\n')
    save()
    driver = tools['tactic_choice_eval']['path']
    builder = tools['request_fixture']['path']
    validator = tools['validate_choice']['path']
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
            idle_wait = wait_idle(opener)
            row = {'case': case, 'version': version, 'job': job, 'request_body': body,
                   'status': 'reserved', 'http_seconds': None, 'idle_wait_seconds': idle_wait}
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
