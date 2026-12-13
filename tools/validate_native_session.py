#!/usr/bin/env python3
"""Run the actual native scene + ordinary worker against loopback HTTP fixtures.

No hosted mode, credential loading, model inference, or normal save modification.
"""
import argparse
import hashlib
from http.server import BaseHTTPRequestHandler, HTTPServer
import json
import os
from pathlib import Path
import shutil
import subprocess
import threading
import time

ROOT = Path(__file__).resolve().parent.parent


def read(path):
    return json.loads(path.read_text())


def save(path, value):
    temporary = path.with_suffix('.pending')
    temporary.write_text(json.dumps(value, indent=2) + '\n')
    temporary.replace(path)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


class Fixtures:
    """Deliberate review rejection and tactic outage, not semantic judgments."""
    def __init__(self, directory):
        self.directory = directory
        self.calls = []
        self.reviews = 0
        self.tactics = 0

    def answer(self, body):
        if len(self.calls) >= 24:
            raise ValueError('Fixture request budget exceeded')
        status = 200
        if 'messages' in body:
            context = json.loads(body['messages'][1]['content'])
            lesson = context['lessons'][0]
            conversation = context['evidence']['conversation']
            text = lesson['guidance']
            if conversation['intent'] != 'Teaching':
                text = context['facts'][0] + ' ' + text
            # Match the real transport's bounded prose contract.
            text = text[:240]
            answer = {'observation': context['facts'][0], 'lesson': lesson['id'], 'text': text}
            response = {'model': body['model'], 'usage': {'prompt_tokens': 1, 'completion_tokens': 1},
                        'choices': [{'finish_reason': 'stop', 'message': {'content': json.dumps(answer)}}]}
        elif 'tactic' in body['questions']:
            self.tactics += 1
            if self.tactics <= 2:
                status, response = 503, {'error': 'Synthetic first-turn outage'}
            else:
                criteria = body['questions']['tactic']['criteria']
                observed = body['state']['observed']
                choice = 'PressureBrace' if observed['visible_braces'] else 'ProbeWeakArc'
                response = {'model': body['model'], 'usage': {'input_tokens': 1, 'output_tokens': 0},
                            'answers': {'tactic': {'type': 'choice', 'choice': choice, 'confidence': 1,
                                                  'probabilities': {key: int(key == choice) for key in criteria}}}}
        else:
            self.reviews += 1
            score = .89 if self.reviews == 1 else .99
            response = {'model': body['model'], 'usage': {'input_tokens': 1, 'output_tokens': 0},
                        'answers': {key: {'type': 'noul', 'noul': score if key == 'roles' else .99}
                                    for key in ['facts', 'rules', 'roles', 'lesson']}}
        row = {'synthetic': True, 'index': len(self.calls) + 1, 'request': body, 'status': status,
               'response': response, 'monotonic_seconds': time.monotonic()}
        self.calls.append(row)
        save(self.directory / f'{len(self.calls):02}.json', row)
        return status, response


def handler(fixtures):
    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *_):
            pass

        def do_POST(self):
            try:
                size = int(self.headers.get('Content-Length', 0))
                if self.path != '/fixture' or not 0 < size <= 65536:
                    raise ValueError('Invalid fixture request')
                body = json.loads(self.rfile.read(size))
                status, response = fixtures.answer(body)
            except (ValueError, KeyError, TypeError) as error:
                status, response = 400, {'error': str(error)}
            data = json.dumps(response).encode()
            self.send_response(status)
            self.send_header('Content-Type', 'application/json')
            self.send_header('Content-Length', str(len(data)))
            self.end_headers()
            self.wfile.write(data)
    return Handler


def clean_env():
    # Allowlist process essentials; do not inherit credentials or proxy overrides.
    return {key: value for key, value in os.environ.items()
            if key in ['PATH', 'HOME', 'TMPDIR', 'LANG', 'LC_ALL', 'USER', 'LOGNAME',
                       'DISPLAY', 'WAYLAND_DISPLAY', 'XDG_RUNTIME_DIR', 'SYSTEMROOT']}


def check_process(process, log):
    if log.is_file() and ('SCRIPT ERROR' in log.read_text() or 'ERROR:' in log.read_text()):
        raise RuntimeError(f'Native error; inspect {log}')
    if process.poll() is not None:
        raise RuntimeError(f'Process exited early ({process.returncode}); inspect {log}')


def wait_for(path, process, log, seconds=150):
    deadline = time.monotonic() + seconds
    while not path.exists():
        check_process(process, log)
        if time.monotonic() >= deadline:
            raise RuntimeError(f'Timeout waiting for {path}; inspect {log}')
        time.sleep(.05)
    return read(path)


def stop(process):
    if process is not None and process.poll() is None:
        process.terminate()
        try:
            process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait(timeout=5)


def wait_clean(process, log, marker):
    code = process.wait(timeout=15)
    output = log.read_text()
    if code or marker not in output or 'SCRIPT ERROR' in output or 'ERROR:' in output:
        raise RuntimeError(f'Native validation failed; inspect {log}')


def validate(output, godot):
    output = output.absolute()
    output.mkdir(parents=True, exist_ok=False)
    (output / 'http').mkdir()
    worker_binary = ROOT / 'target/debug/ai_worker'
    extension = ROOT / 'godot/bin' / ('libengine_adapter.dylib' if os.uname().sysname == 'Darwin' else 'libengine_adapter.so')
    if not worker_binary.is_file():
        raise ValueError('Build first: cargo build -p ai_worker --locked')
    worker = client = None
    started = time.monotonic()
    report = {'kind': 'synthetic-native-http-session-v1', 'passed': False, 'hosted_calls': 0,
              'source_commit': subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True, timeout=10).strip(),
              'source_dirty': bool(subprocess.check_output(['git', 'status', '--porcelain'], cwd=ROOT, timeout=10)),
              'worker_sha256': sha(worker_binary), 'extension_sha256': sha(extension),
              'godot_version': subprocess.check_output([godot, '--version'], text=True, timeout=10).strip()}
    env = clean_env()
    fixtures = Fixtures(output / 'http')
    server = HTTPServer(('127.0.0.1', 0), handler(fixtures))
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    try:
        thread.start()
        def launch(phase):
            config = output / f'config{phase}.json'
            save(config, {'version': 1, 'phase': phase})
            log = output / f'client{phase}.log'
            with log.open('w') as stream:
                proc = subprocess.Popen([godot, '--headless', '--path', str(ROOT / 'godot'), '--xr-mode', 'off',
                                         '--', '--rival-conversation', '--provider-session=' + str(config)],
                                        cwd=ROOT, env=env, stdout=stream, stderr=subprocess.STDOUT)
            return proc, log

        client, log = launch(1)
        # Client must reserve its fresh save/spool before the worker creates it.
        wait_for(output / 'teaching-request.json', client, log)
        worker_env = env | {
            'RITHMATICS_LLM_URL': f'http://127.0.0.1:{server.server_port}/fixture',
            'RITHMATICS_LLM_MODEL': 'subq-savant-1.4', 'RITHMATICS_LLM_API_KEY': 'synthetic-only',
            'RITHMATICS_LLM_PROVIDER_ID': 'loopback-fixture', 'RITHMATICS_LLM_PROFILE': 'experimental-subq-v1',
            'TYPESAFE_ENDPOINT': f'http://127.0.0.1:{server.server_port}/fixture',
            'TYPESAFE_MODEL': 'subq-snap-1.3', 'TYPESAFE_API_KEY': 'synthetic-only',
            'TYPESAFE_PROVIDER_ID': 'loopback-fixture', 'RITHMATICS_TACTIC_PROVIDER': 'typesafe',
            'RITHMATICS_REVIEW_PROVIDER': 'typesafe'}
        with (output / 'worker.log').open('w') as stream:
            worker = subprocess.Popen([str(worker_binary), '--watch', str(output / 'history.ai')],
                                      env=worker_env, cwd=ROOT, stdout=stream, stderr=subprocess.STDOUT)
        phase1 = wait_for(output / 'phase1.json', client, log)
        wait_clean(client, log, 'RITHMATICS_PROVIDER_PHASE1_OK')
        history_hash = sha(output / 'history.json')
        client, log = launch(2)
        restored = wait_for(output / 'restored.json', client, log)
        if restored['snapshot'] != phase1['snapshot'] or sha(output / 'history.json') != history_hash:
            raise RuntimeError('Fresh-process restore changed the snapshot or save bytes')
        (output / 'restart.continue').touch()
        wait_for(output / 'paused-teaching.json', client, log)
        check_process(worker, output / 'worker.log')
        stop(worker)
        calls_before_outage = len(fixtures.calls)
        (output / 'worker.stopped').touch()
        wait_for(output / 'phase2.json', client, log)
        wait_clean(client, log, 'RITHMATICS_PROVIDER_PHASE2_OK')
        if len(fixtures.calls) != calls_before_outage:
            raise RuntimeError('Provider called after confirmed worker shutdown')
        audit_hash = sha(output / 'history.json')
        audit = subprocess.run(['cargo', 'run', '--locked', '-p', 'state_local', '--example', 'session_audit', '--',
                                str(output / 'history.json')], cwd=ROOT, capture_output=True, text=True, timeout=60)
        (output / 'audit.log').write_text(audit.stderr)
        if audit.returncode:
            raise RuntimeError('Full history audit failed')
        evidence = json.loads(audit.stdout)
        save(output / 'audit.json', evidence)
        if sha(output / 'history.json') != audit_hash:
            raise RuntimeError('Read-only full audit changed save bytes')
        verify_receipts(output, fixtures.calls)
        actions = verify_audit(evidence)
        budget = read(output / 'history.ai/budget.json')
        if budget['calls'] != len(fixtures.calls) or max(budget['attempts'].values()) != 2:
            raise ValueError('Worker reservations do not match physical fixture attempts')
        response_hashes = {hashlib.sha256(json.dumps(row['response'], sort_keys=True, ensure_ascii=False,
                                                   separators=(',', ':')).encode()).hexdigest()
                           for row in fixtures.calls if row['status'] == 200}
        for batch in evidence['batches']:
            for event in batch['events']:
                if 'AiCompleted' in event and event['AiCompleted']['result']['response_hash'] not in response_hashes:
                    raise ValueError('Accepted response hash has no HTTP fixture provenance')
        report.update(passed=True, http_calls=len(fixtures.calls), reviews=fixtures.reviews,
                      tactic_http_attempts=fixtures.tactics, exact_restore=True, full_audit=True,
                      actions=actions,
                      no_calls_after_worker_stop=True, elapsed_seconds=time.monotonic() - started)
    finally:
        stop(client)
        stop(worker)
        if thread.ident is not None:
            server.shutdown()
        server.server_close()
        if thread.ident is not None:
            thread.join(timeout=5)
        report['artifacts'] = {str(path.relative_to(output)): sha(path) for path in sorted(output.rglob('*'))
                               if path.is_file() and path.name != 'report.json'}
        save(output / 'report.json', report)
    return report


def verify_receipts(output, calls):
    for name, intent, paused in [('teaching', 'Teaching', False), ('reflection', 'Reflection', False),
                                 ('phase1', 'Rematch', False), ('paused-teaching', 'Teaching', True)]:
        receipt = read(output / f'{name}.json')
        source = receipt['snapshot'].get('dialogue_source')
        if not source or source['evidence']['conversation']['intent'] != intent or source['evidence']['conversation']['paused'] != paused:
            raise ValueError(f'Missing approved {name} dialogue')
        if not receipt['dialogue_display'] or not receipt['source_display']:
            raise ValueError(f'Missing displayed {name} dialogue/source')
    reflection = read(output / 'reflection.json')['snapshot']['dialogue_source']['evidence']['conversation']
    rematch = read(output / 'phase1.json')['snapshot']['dialogue_source']['evidence']['conversation']
    actual = read(output / 'breach.json')['snapshot']['apprenticeship']['available_breach']
    learning = rematch['anchor']['value']['Learning']
    if reflection['anchor']['value']['Outcome']['Breach'] != actual or learning['source'] != actual or learning['learner'] != 'Player':
        raise ValueError('Reflection/Study/rematch did not retain the actual accepted breach')
    if read(output / 'teaching-request.json')['ordinary_save_sha256'] != read(output / 'phase2.json')['ordinary_save_sha256']:
        raise ValueError('Ordinary save changed during isolated session')
    for number in [1, 2]:
        start = read(output / f'tactics{number}-start.json')
        end = read(output / f'tactics{number}-end.json')
        if end['elapsed_ms'] - start['elapsed_ms'] < 5000 or end['snapshot']['tick'] - start['snapshot']['tick'] < 360:
            raise ValueError('Tactical window did not run through ordinary wall-clock scheduling')
        if end['snapshot'].get('last_model_tactic') != ('ProbeWeakArc' if number == 1 else 'PressureBrace'):
            raise ValueError('Expected actual accepted fixture tactic missing')
    final = read(output / 'phase2.json')['snapshot']
    if final['pending_ai'] or not final['paused'] or final['phase'] != 'Dueling':
        raise ValueError('Outage cancellation left pending work or damaged play state')
    if not 10 <= len(calls) <= 24 or sum(row['status'] == 503 for row in calls) != 2:
        raise ValueError('Missing controlled HTTP outage or unexpected request count')


def verify_audit(audit):
    """Prove actions, costs, revision and outage from accepted events, not UI markers."""
    if not audit['full_replay_matches']:
        raise ValueError('Full re-decision did not match')
    jobs, completed, expired, actions = {}, [], [], []
    for batch in audit['batches']:
        events = batch['events']
        for event in events:
            if 'AiRequested' in event:
                job = event['AiRequested']['job']
                jobs[job['id']] = job
            if 'AiExpired' in event:
                expired.append(event['AiExpired']['job_id'])
            if 'AiCompleted' in event:
                result = event['AiCompleted']['result']
                if result.get('provider_id') != 'loopback-fixture':
                    raise ValueError('Unexpected accepted provider')
                completed.append(result)
            if 'ProjectileLaunched' not in event:
                continue
            projectile = event['ProjectileLaunched']['projectile']
            if projectile['owner'] != 'Rival':
                continue
            charges = [e['ChalkSpent']['amount'] for e in events if 'ChalkSpent' in e and e['ChalkSpent']['actor'] == 'Rival']
            if charges != [600]:
                raise ValueError('Rival action did not charge exactly once')
            command = batch['request']['command']
            result = command.get('CompleteAi', {}).get('result')
            if result:
                if not any(e.get('AiCompleted', {}).get('result') == result for e in events):
                    raise ValueError('Tactical completion command has no matching accepted event')
                job = jobs[result['job_id']]
            else:
                candidates = [j for j in jobs.values() if j['kind'] == 'Tactic' and j['id'] in expired]
                if len(candidates) != 1:
                    raise ValueError('Missing failed-turn fallback evidence')
                job = candidates[0]
            due = job['scheduled_tick']
            if not due <= projectile['launched_tick'] <= due + 120:
                raise ValueError('Tactic acted outside its due/grace window')
            actions.append({'encounter': job['observation']['encounter'], 'job_id': job['id'],
                            'source': 'model-fixture' if result else 'scripted-fallback',
                            'due_tick': due, 'acted_tick': projectile['launched_tick'], 'tool': projectile['tool']})
    if [a['source'] for a in actions] != ['scripted-fallback', 'model-fixture', 'model-fixture', 'model-fixture']:
        raise ValueError('Expected one fallback and three accepted model-fixture actions')
    if [a['tool'] for a in actions] != ['RoundWave', 'RoundWave', 'SawWave', 'SawWave']:
        raise ValueError('Missing actual round-to-saw effects across rematch')
    reviews = [r['output']['DialogueAssessment']['verdict'] for r in completed if 'DialogueAssessment' in r['output']]
    if reviews != ['Unclear', 'Supported', 'Supported', 'Supported', 'Supported']:
        raise ValueError('Missing bounded revision and four approved chains')
    final = audit['state']
    if final['pending_ai'] or final['encounter'] != 2 or final['braces'] != 2 or not final['apprenticeship']['diameter_bracing']:
        raise ValueError('Missing durable learning/rematch or cancellation')
    if not expired or expired[-1] != max(jobs):
        raise ValueError('Final stopped-worker request was not canceled')
    return actions


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True, help='fresh directory; never resumes')
    parser.add_argument('--godot', default=shutil.which('godot') or '/opt/homebrew/bin/godot')
    args = parser.parse_args()
    report = validate(args.output, args.godot)
    print(f"RITHMATICS_NATIVE_SESSION_OK ({report['http_calls']} synthetic HTTP calls; zero hosted calls)")


if __name__ == '__main__':
    main()
