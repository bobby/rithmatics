#!/usr/bin/env python3
"""Validate frozen Jev diagnostics offline; --live needs a separately approved allowance."""
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import subprocess
import time

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / 'fixtures/ai/jev-perspective-prepared-v1.json'
MANIFEST_SHA = 'b34089dbdfc855feb542b7d741c26169b68a10055c306ae7a56994cccec61a7c'
LEDGER = ROOT / 'build/evaluations/jev-perspective-v4-v1'
MODEL = 'jev-1.14.0'
DIMENSIONS = ('facts', 'rules', 'roles', 'lesson')
LIMIT = 25


def sha(data):
    return hashlib.sha256(data).hexdigest()


def run(*args):
    return subprocess.check_output(args, cwd=ROOT)


def load_manifest():
    data = MANIFEST.read_bytes()
    if sha(data) != MANIFEST_SHA:
        raise ValueError('Frozen diagnostic manifest changed; review a new experiment before execution')
    manifest = json.loads(data)
    if len(manifest['cases']) != LIMIT or manifest['model_requested'] != MODEL:
        raise ValueError('Unexpected diagnostic scope')
    for name, expected in manifest['input_sha256'].items():
        if sha((ROOT / 'fixtures/ai' / name).read_bytes()) != expected:
            raise ValueError('Frozen source input changed: ' + name)
    return manifest


def build_tools():
    host = next(line.split(': ', 1)[1] for line in run('rustc', '-vV').decode().splitlines() if line.startswith('host: '))
    output = run('cargo', 'build', '--offline', '--locked', '--target', host, '--target-dir', str(ROOT / 'target'),
                 '--message-format=json', '-p', 'ai_worker', '--example', 'atomic_review_once', '--example', 'request_fixture')
    artifacts = [json.loads(line) for line in output.splitlines()]
    result = {}
    for name in ('atomic_review_once', 'request_fixture'):
        paths = [Path(row['executable']).resolve(strict=True) for row in artifacts
                 if row.get('reason') == 'compiler-artifact' and row.get('target', {}).get('name') == name
                 and row.get('target', {}).get('kind') == ['example'] and row.get('executable')]
        if len(paths) != 1:
            raise ValueError('Cargo did not report one executable: ' + name)
        result[name] = {'path': str(paths[0]), 'sha256': sha(paths[0].read_bytes())}
    return host, result


def preflight(prepared, manifest, tools):
    # Check ALL bytes and current worker request generation before permitting any I/O.
    plan = []
    for row in manifest['cases']:
        directory = prepared / row['group'] / row['case']
        job = directory / f'{row["job"]["id"]}.request.json'
        body = directory / 'http-request.json'
        job_bytes, body_bytes = job.read_bytes(), body.read_bytes()
        if sha(job_bytes) != row['job_sha256'] or sha(body_bytes) != row['request_sha256']:
            raise ValueError('Prepared job/request changed: ' + row['case'])
        current_body = run(tools['request_fixture']['path'], str(job), MODEL, '--typesafe-review').rstrip(b'\n')
        if sha(current_body) != row['request_sha256']:
            raise ValueError('Current worker no longer matches the frozen request: ' + row['case'])
        plan.append((row, job_bytes))
    return plan


def sync_directory(path):
    descriptor = os.open(path, os.O_RDONLY)
    try:
        os.fsync(descriptor)
    finally:
        os.close(descriptor)


def save_new(path, data):
    descriptor = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    with os.fdopen(descriptor, 'wb') as stream:
        stream.write(data)
        stream.flush()
        os.fsync(stream.fileno())
    sync_directory(path.parent)


def save_report(path, report):
    pending = path.with_name(path.name + '.pending')
    save_new(pending, (json.dumps(report, indent=2, allow_nan=False) + '\n').encode())
    os.replace(pending, path)
    sync_directory(path.parent)


def create_ledger(ledger):
    # Persist every newly created ancestor before the single-use claim directory.
    missing = []
    parent = ledger.parent
    while not parent.exists():
        missing.append(parent)
        parent = parent.parent
    for directory in reversed(missing):
        try:
            directory.mkdir(mode=0o700)
        except FileExistsError:
            pass
        sync_directory(directory.parent)
    ledger.mkdir(mode=0o700)  # Atomic winner; NEVER resume/reset this allowance implicitly.
    sync_directory(ledger.parent)


def assess(result, row, manifest):
    job = row['job']
    if (result['job_id'] != job['id'] or result['context_revision'] != job['observation']['revision']
            or result['prompt_version'] != job['prompt_version'] or result['model'] != MODEL):
        raise ValueError('Result identity/model differs from frozen job')
    scores = result['review_judgments']
    if set(scores) != {'policy', *DIMENSIONS} or scores['policy'] != 'atomic-review-v1':
        raise ValueError('Unexpected judgment policy')
    if any(type(scores[key]) not in (int, float) or not math.isfinite(scores[key]) or not 0 <= scores[key] <= 1 for key in DIMENSIONS):
        raise ValueError('Invalid probability')
    primary_accepted = all(scores[key] >= .9 for key in DIMENSIONS)
    # The authoritative primary result comes from Rust; use the same acceptance boundary.
    assessment = result['output']['DialogueAssessment']
    if (assessment['verdict'] == 'Supported') != primary_accepted or assessment['claim'] != job['proposal']['text']:
        raise ValueError('Result disagrees with its proposal/probabilities')
    thresholds = manifest['shadow_acceptance_policy']['thresholds']
    return {'primary_verdict': assessment['verdict'], 'primary_accepted': primary_accepted,
            'shadow_accepted': all(scores[key] >= thresholds[key] for key in DIMENSIONS)}


def summarize(report):
    rows = report['cases']
    unavailable = sum(row.get('assessment') is None for row in rows)
    policies = {}
    for policy in ('primary', 'shadow'):
        valid = [row for row in rows if row.get('assessment') is not None]
        key = policy + '_accepted'
        true_accepts = sum(row['expected_supported'] and row['assessment'][key] for row in valid)
        false_accepts = sum(not row['expected_supported'] and row['assessment'][key] for row in valid)
        policies[policy] = {'supported_accepted': true_accepts, 'unsupported_accepted': false_accepts,
                            'unavailable': unavailable, 'unattempted': LIMIT - len(rows),
                            'gate': 'passed' if len(rows) == LIMIT and not unavailable and true_accepts == 12 and not false_accepts else 'failed'}
    return policies


def execute(plan, manifest, tools, ledger, env, report):
    if len(plan) != LIMIT or len({(row['group'], row['case']) for row, _ in plan}) != LIMIT:
        raise ValueError('Expected exactly25 unique frozen cases')
    create_ledger(ledger)
    save_new(ledger / 'allowance.json', json.dumps({'manifest_sha256': MANIFEST_SHA, 'limit': LIMIT, 'retries': 0}).encode())
    worker_bytes = Path(tools['atomic_review_once']['path']).read_bytes()
    if sha(worker_bytes) != tools['atomic_review_once']['sha256']:
        raise ValueError('Worker changed after preflight; allowance remains claimed')
    worker_path = ledger / 'atomic_review_once'
    save_new(worker_path, worker_bytes)
    worker_path.chmod(0o500)
    report['status'] = 'running'
    try:
        for index, (case, job_bytes) in enumerate(plan):
            if report['request_reservations'] >= LIMIT:
                raise ValueError('Global physical-request allowance exhausted')
            directory = ledger / f'{index:02}'
            directory.mkdir(mode=0o700)
            sync_directory(ledger)
            save_new(directory / f'{case["job"]["id"]}.request.json', job_bytes)
            row = {key: case[key] for key in ('group', 'case', 'expected_supported', 'job_sha256', 'request_sha256')}
            # A lost/uncertain attempt consumes its slot. No code path launches it again.
            save_new(directory / 'reservation.json', json.dumps({'index': index, **row,
                     'worker_sha256': tools['atomic_review_once']['sha256']}).encode())
            report['request_reservations'] += 1
            report['cases'].append(row)
            save_report(ledger / 'report.json', report)
            started = time.monotonic()
            try:
                worker = subprocess.run([str(worker_path), str(directory)], env=env,
                                        capture_output=True, timeout=20)
                save_new(directory / 'worker.log', worker.stdout + worker.stderr)
                budget = json.loads((directory / 'budget.json').read_text())
                if budget['calls'] != 1:
                    raise ValueError('Expected one worker call reservation')
                row['worker_budget'] = budget
                result_path = directory / f'{case["job"]["id"]}.result.json'
                result_bytes = result_path.read_bytes()
                if worker.returncode or len(result_bytes) > 65536:
                    raise ValueError('Worker failed or returned oversized result')
                result = json.loads(result_bytes)
                row['result'] = result
                row['result_sha256'] = sha(result_bytes)
                row['assessment'] = assess(result, case, manifest)
            except (subprocess.SubprocessError, OSError, ValueError, KeyError, TypeError) as error:
                row['assessment'] = None
                row['unavailable_reason'] = type(error).__name__
                failure = directory / f'{case["job"]["id"]}.failure.json'
                if failure.is_file() and failure.stat().st_size <= 65536:
                    row['worker_failure'] = json.loads(failure.read_bytes())
                report['status'] = 'stopped_unavailable'
            finally:
                row['worker_seconds'] = time.monotonic() - started
                report['policies'] = summarize(report)
                save_report(ledger / 'report.json', report)
            if report['status'] == 'stopped_unavailable':
                break  # Preserve the remaining allowance; never retry or hide missing cases.
        else:
            report['status'] = 'completed'
    finally:
        if report['status'] == 'running':
            report['status'] = 'interrupted_no_resume'
        report['policies'] = summarize(report)
        save_report(ledger / 'report.json', report)
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--prepared', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True, help='fresh report file; parent must exist')
    parser.add_argument('--live', action='store_true', help='requires separately approved25-request allowance; no retries/resume')
    args = parser.parse_args()
    if args.output.exists():
        parser.error('Refusing to overwrite an evaluation report')
    manifest = load_manifest()
    host, tools = build_tools()
    plan = preflight(args.prepared.resolve(), manifest, tools)
    report = {'experiment': manifest['experiment'], 'mode': 'live' if args.live else 'offline_preflight',
              'source_commit': run('git', 'rev-parse', 'HEAD').decode().strip(),
              'source_dirty': bool(run('git', 'status', '--porcelain').strip()),
              'manifest_sha256': MANIFEST_SHA, 'host_target': host, 'tools': tools,
              'driver_sha256': sha(Path(__file__).read_bytes()),
              'request_reservations': 0, 'max_physical_requests': LIMIT, 'questions_per_request': 4,
              'validated_cases': len(plan),
              'allowance_scope': 'One designated checkout; other worktrees/clones do not share this local ledger.',
              'retries': 0, 'cases': [], 'status': 'preflight_passed',
              'scope': 'Frozen development diagnostics only; shadow policy is report-only. No game commands or model promotion.'}
    if args.live:
        api_key = os.environ.get('TYPESAFE_API_KEY', '').strip()
        if not api_key:
            parser.error('Live execution requires TYPESAFE_API_KEY and an approved allowance')
        env = {key: value for key, value in os.environ.items() if not key.startswith(('RITHMATICS_', 'TYPESAFE_'))}
        env.update(TYPESAFE_API_KEY=api_key, TYPESAFE_MODEL=MODEL, RITHMATICS_REVIEW_PROVIDER='typesafe', TYPESAFE_PROVIDER_ID=os.environ.get('TYPESAFE_PROVIDER_ID','typesafe'))
        if os.environ.get('TYPESAFE_ENDPOINT'):
            env['TYPESAFE_ENDPOINT'] = os.environ['TYPESAFE_ENDPOINT']
    # Prove the requested report is writable before any possible provider launch.
    save_new(args.output, (json.dumps(report, indent=2, allow_nan=False) + '\n').encode())
    if args.live:
        execute(plan, manifest, tools, LEDGER, env, report)
        save_report(args.output, report)
    print(args.output)


if __name__ == '__main__':
    main()
