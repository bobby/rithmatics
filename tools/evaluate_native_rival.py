#!/usr/bin/env python3
"""Prepare offline; assess the native scene via a bounded, recording provider relay.

--mock uses synthetic responses only. --execute needs separate owner approval.
"""
import argparse
import hashlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import shutil
import subprocess
import threading
import time
import urllib.error
import urllib.request

import evaluate_subq as provider
import validate_native_session as native

ROOT = native.ROOT
LEDGER = ROOT / 'build/evaluations/native-rival-v1-allowance'
LIMIT = 24
APPROVAL = 'native-rival-v1-24-calls'
ENDPOINTS = {'chat': 'https://api.subq.ai/v1/chat/completions',
             'choice': 'https://api.subq.ai/v1/systemone', 'atomic': 'https://api.subq.ai/v1/systemone'}
CASES = {(1, 'Teaching', False), (1, 'Reflection', False), (2, 'Rematch', False), (2, 'Teaching', True)}
LIMITS = {'requests': LIMIT, 'retries': 0, 'warmups': 0, 'wall_seconds': 900,
          'chat_seconds': 40, 'choice_review_seconds': 6, 'guard_usd': 20,
          'savant_output_tokens': 4096, 'max_request_bytes': provider.MAX_BODY}


def run(*args, timeout=30):
    return subprocess.check_output(list(map(str, args)), cwd=ROOT, env=native.clean_env(),
                                   stderr=subprocess.DEVNULL, timeout=timeout)


def files(directory):
    return {str(p.relative_to(directory)): native.sha(p) for p in sorted(directory.rglob('*'))
            if p.is_file() and ('.godot' not in p.relative_to(directory).parts
                               or p.relative_to(directory) == Path('project/.godot/extension_list.cfg'))}


def durable_bytes(path, raw):
    with path.open('xb') as stream:
        stream.write(raw)
        stream.flush()
        os.fsync(stream.fileno())
    provider.sync_directory(path.parent)


def prepare(directory, godot):
    directory = directory.resolve()
    directory.mkdir(parents=True, exist_ok=False)
    godot = Path(shutil.which(godot) or godot).resolve()
    host = next(line.split(': ', 1)[1] for line in run('rustc', '-vV').decode().splitlines() if line.startswith('host: '))
    rows = run('cargo', 'build', '--offline', '--locked', '--target', host, '--message-format=json',
               '-p', 'ai_worker', '--bin', 'ai_worker', '--example', 'request_fixture', '--example', 'subq_eval',
               '-p', 'state_local', '--example', 'session_audit', timeout=180)
    executables = directory / 'executables'
    executables.mkdir()
    for line in rows.splitlines():
        row = json.loads(line)
        if row.get('reason') == 'compiler-artifact' and row.get('executable') and row['target']['name'] in (
                'ai_worker', 'request_fixture', 'subq_eval', 'session_audit'):
            path = executables / row['target']['name']
            shutil.copyfile(row['executable'], path)
            path.chmod(0o500)
    if {p.name for p in executables.iterdir()} != {'ai_worker', 'request_fixture', 'subq_eval', 'session_audit'}:
        raise ValueError('Missing pinned native tools')
    project = directory / 'project'
    shutil.copytree(ROOT / 'godot', project, ignore=shutil.ignore_patterns('.godot', 'bin', 'export_credentials.cfg'))
    extension = 'libengine_adapter.dylib' if os.uname().sysname == 'Darwin' else 'libengine_adapter.so'
    (project / 'bin').mkdir()
    shutil.copyfile(ROOT / 'godot/bin' / extension, project / 'bin' / extension)
    (project / '.godot').mkdir()
    (project / '.godot/extension_list.cfg').write_text('res://rithmatics.gdextension\n')
    imported = subprocess.run([str(godot), '--headless', '--path', str(project), '--editor', '--import', '--quit'],
                              env=native.clean_env(), capture_output=True, text=True, timeout=60)
    (directory / 'import.log').write_text(imported.stdout + imported.stderr)
    if imported.returncode or 'ERROR:' in imported.stdout + imported.stderr:
        raise ValueError('Staged native project import failed')
    plan = {'experiment': 'native-rival-v1', 'source_commit': run('git', 'rev-parse', 'HEAD').decode().strip(),
            'source_dirty': bool(run('git', 'status', '--porcelain').strip()), 'host': host,
            'godot': str(godot), 'godot_sha256': native.sha(godot),
            'godot_version': run(godot, '--version', timeout=10).decode().strip(),
            'files': files(directory), 'drivers': {name: native.sha(ROOT / 'tools' / name) for name in (
                'evaluate_native_rival.py', 'evaluate_subq.py', 'validate_native_session.py')},
            'limits': LIMITS,
            'endpoints': ENDPOINTS, 'models': [provider.SAVANT, provider.SNAP],
            'scope': 'Four native dialogue checkpoints; two scheduled turns in each of two duels; fixture finish; exact restart and cancellation. Relay latency included. No hardware or automatic semantic promotion.'}
    provider.save(directory / 'plan.json', plan, True)
    (directory / 'plan.sha256').write_text(native.sha(directory / 'plan.json') + '\n')
    return plan


def verify(prepared, plan, hosted, expected_digest=None):
    raw = (prepared / 'plan.json').read_bytes()
    digest = hashlib.sha256(raw).hexdigest()
    if (digest != (prepared / 'plan.sha256').read_text().strip() or json.loads(raw) != plan
            or (expected_digest is not None and digest != expected_digest)):
        raise ValueError('Plan hash changed')
    if (plan['experiment'] != 'native-rival-v1' or plan['endpoints'] != ENDPOINTS
            or plan['limits'] != LIMITS or plan['models'] != [provider.SAVANT, provider.SNAP]):
        raise ValueError('Plan scope changed')
    for name, digest in plan['files'].items():
        if native.sha(prepared / name) != digest:
            raise ValueError('Prepared artifact changed')
    for name, digest in plan['drivers'].items():
        if native.sha(ROOT / 'tools' / name) != digest:
            raise ValueError('Assessment driver changed')
    if native.sha(Path(plan['godot'])) != plan['godot_sha256']:
        raise ValueError('Godot executable changed')
    if hosted and (plan['source_dirty'] or run('git', 'rev-parse', 'HEAD').decode().strip() != plan['source_commit']
                   or run('git', 'status', '--porcelain').strip()):
        raise ValueError('Hosted execution requires the exact clean prepared source')


class Relay:
    def __init__(self, prepared, output, key, hosted):
        self.prepared, self.output, self.key, self.hosted = prepared, output, key, hosted
        raw = (prepared / 'plan.json').read_bytes()
        self.plan = json.loads(raw)
        self.plan_digest = hashlib.sha256(raw).hexdigest()
        verify(prepared, self.plan, hosted, self.plan_digest)
        output.mkdir(parents=True, exist_ok=False)
        (output / 'calls').mkdir()
        self.ledger = LEDGER if hosted else output / 'mock-allowance'
        provider.durable_mkdir(self.ledger)
        provider.save(self.ledger / 'claim.json', {'plan_sha256': self.plan_digest,
                                                  'max_attempts': LIMIT, 'hosted': hosted}, True)
        self.lock = threading.Lock()
        self.failure = threading.Event()
        self.busy = False
        self.closed = False
        self.attempts = {}
        self.case_counts = {}
        self.report = {'experiment': 'native-rival-v1', 'hosted': hosted, 'status': 'running',
                       'plan_sha256': self.plan_digest, 'source_commit': self.plan['source_commit'],
                       'reservations': 0, 'reserved_guard_usd': 0, 'calls': [], 'scope': self.plan['scope']}
        self.fixtures = native.Fixtures(output / 'calls') if not hosted else None
        self.persist()

    def persist(self):
        provider.save(self.output / 'report.json', self.report)

    def tool(self, name, *args):
        if native.sha(self.prepared / 'executables' / name) != self.plan['files']['executables/' + name]:
            raise ValueError('Pinned executable changed')
        return run(self.prepared / 'executables' / name, *args, timeout=5)

    def identify(self, body):
        budget = native.read(self.output / 'history.ai/budget.json')
        changed = [(int(key), value) for key, value in budget['attempts'].items() if value != self.attempts.get(key, 0)]
        if len(changed) != 1 or changed[0][1] != 1 or budget['calls'] != self.report['reservations'] + 1:
            raise ValueError('Repeated or unrecognized worker attempt')
        ident = changed[0][0]
        self.attempts = budget['attempts']
        job_path = self.output / 'history.ai' / f'{ident}.request.json'
        job = native.read(job_path)
        if job['id'] != ident or job['observation']['encounter'] not in (1, 2):
            raise ValueError('Unexpected native job')
        kind = job['kind']
        expected = {'Dialogue': 'sera-v16', 'DialogueReview': 'sera-review-v8', 'Tactic': 'sera-v5'}
        if expected.get(kind) != job['prompt_version']:
            raise ValueError('Unapproved prompt version')
        mode = {'Dialogue': 'chat', 'DialogueReview': 'atomic', 'Tactic': 'choice'}[kind]
        model = provider.SAVANT if mode == 'chat' else provider.SNAP
        arguments = [] if mode == 'chat' else ['--typesafe-review' if mode == 'atomic' else '--typesafe-tactic']
        expected_body = json.loads(self.tool('request_fixture', job_path, model, *arguments))
        if mode == 'chat': expected_body = provider.savant(expected_body)
        if body != expected_body:
            raise ValueError('Request does not match the pinned native job formatter')
        if kind == 'Tactic':
            case = 'tactic'
            cap = 8
        else:
            conversation = job['observation']['dialogue_context']['evidence']['conversation']
            case_key = (job['observation']['encounter'], conversation['intent'], conversation['paused'])
            if case_key not in CASES:
                raise ValueError('Unexpected native dialogue context')
            case = f'{case_key}-{kind}'
            cap = 2
        count = self.case_counts.get(case, 0)
        if count >= cap:
            raise ValueError('Native checkpoint allowance exhausted')
        self.case_counts[case] = count + 1
        return ident, job, mode

    def call(self, raw):
        with self.lock:
            if self.closed or self.failure.is_set() or self.busy or self.report['reservations'] >= LIMIT:
                raise ValueError('Assessment is stopped, busy or exhausted')
            self.busy = True
        row = None
        try:
            verify(self.prepared, self.plan, self.hosted, self.plan_digest)
            body = json.loads(raw)
            ident, job, mode = self.identify(body)
            provider.reserve(self.report, body) # $20 conservative accounting guard, not an invoice cap.
            number = self.report['reservations']
            row = {'index': number, 'job_id': ident, 'job': job, 'mode': mode,
                   'request': body, 'request_wire_sha256': hashlib.sha256(raw).hexdigest(), 'status': 'reserved'}
            provider.save(self.ledger / f'{number}.json', {'job_id': ident, 'request_sha256': row['request_wire_sha256']}, True)
            provider.save(self.output / 'calls' / f'{number}.request.json', body, True)
            durable_bytes(self.output / 'calls' / f'{number}.request-wire.json', raw)
            self.report['calls'].append(row)
            self.persist() # Both reservations are durable before any hosted I/O.
            started = time.monotonic()
            response_raw = self.forward(mode, raw, body)
            verify(self.prepared, self.plan, self.hosted, self.plan_digest)
            if len(response_raw) > 65536 or self.key.encode() in response_raw:
                raise ValueError('Unsafe or oversized provider reply')
            response = json.loads(response_raw)
            if provider.secret_in(response, self.key) or response.get('model') != body['model']:
                raise ValueError('Unsafe reply or model mismatch')
            provider.encoded(response) # Refuse non-finite values before writing evidence.
            if mode == 'chat':
                choice = response['choices'][0]
                if choice.get('finish_reason') != 'stop' or choice['message'].get('refusal'):
                    raise ValueError('Truncated/refused generation')
            with self.lock:
                if self.closed: raise ValueError('Assessment stopped during provider I/O')
                job_path = self.output / 'calls' / f'{number}.job.json'
                response_path = self.output / 'calls' / f'{number}.response.json'
                provider.save(job_path, job, True)
                provider.save(response_path, response, True)
                parsed = json.loads(self.tool('subq_eval', mode, job_path, response_path, 'subq-native-relay'))
                durable_bytes(self.output / 'calls' / f'{number}.response-wire.json', response_raw)
                row.update(status='completed', response=response, result=parsed,
                           response_wire_sha256=hashlib.sha256(response_raw).hexdigest(),
                           relay_seconds=time.monotonic() - started)
                self.persist()
            return response_raw
        except BaseException as error:
            with self.lock:
                self.failure.set()
                if not self.closed:
                    if row is not None:
                        row.update(status='failed_or_uncertain', failure_type=type(error).__name__)
                        if isinstance(error, urllib.error.HTTPError): row['http_status'] = error.code
                    self.report['status'] = 'stopped_after_failure'
                    self.report['failure_type'] = type(error).__name__
                    self.persist()
            raise RuntimeError('Native assessment stopped; preserve allowance and partial evidence') from None
        finally:
            with self.lock: self.busy = False

    def forward(self, mode, raw, body):
        if not self.hosted:
            # Exercise one revision; avoid the older fixture's intentional tactical outage.
            self.fixtures.tactics = max(self.fixtures.tactics, 2)
            _, response = self.fixtures.answer(body)
            return provider.encoded(response)
        request = urllib.request.Request(ENDPOINTS[mode], data=raw,
                                         headers={'Authorization': 'Bearer ' + self.key, 'Content-Type': 'application/json'})
        timeout = self.plan['limits']['chat_seconds' if mode == 'chat' else 'choice_review_seconds']
        with urllib.request.build_opener(urllib.request.ProxyHandler({}), provider.NoRedirect()).open(request, timeout=timeout) as response:
            return response.read(65537)


def handler(relay):
    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *_): pass

        def do_POST(self):
            try:
                size = int(self.headers.get('Content-Length', 0))
                if self.path != '/native-rival' or not 0 < size <= provider.MAX_BODY:
                    raise ValueError('Unrecognized relay request')
                result = relay.call(self.rfile.read(size))
                status = 200
            except Exception:
                status, result = 502, b'{"error":"Assessment stopped; inspect local report"}'
            try:
                self.send_response(status)
                self.send_header('Content-Type', 'application/json')
                self.send_header('Content-Length', str(len(result)))
                self.end_headers()
                self.wfile.write(result)
            except OSError:
                pass
    return Handler


def execute(prepared, output, hosted=False):
    prepared, output = prepared.resolve(), output.resolve()
    key = os.environ.get('SUBQ_API_KEY', '') if hosted else 'mock-native-secret'
    if not key:
        raise ValueError('Set SUBQ_API_KEY in this parent process only; no .env is loaded')
    relay = Relay(prepared, output, key, hosted)
    server = thread = None
    client = worker = None
    started = time.monotonic()
    env = native.clean_env()
    try:
        server = ThreadingHTTPServer(('127.0.0.1', 0), handler(relay))
        server.daemon_threads = True
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        def launch(phase):
            config = output / f'config{phase}.json'
            provider.save(config, {'version': 1, 'phase': phase, 'assessment': True}, True)
            log = output / f'client{phase}.log'
            with log.open('w') as stream:
                process = subprocess.Popen([relay.plan['godot'], '--headless', '--path', str(prepared / 'project'),
                                            '--xr-mode', 'off', '--', '--rival-conversation', '--provider-session=' + str(config)],
                                           env=env, stdout=stream, stderr=subprocess.STDOUT)
            return process, log

        def wait(name):
            path = output / f'{name}.json'
            while not path.exists():
                native.check_process(client, log)
                if relay.failure.is_set() or time.monotonic() - started > 900:
                    raise RuntimeError('Assessment failed or timed out')
                if worker is not None: native.check_process(worker, output / 'worker.log')
                time.sleep(.05)
            return native.read(path)

        client, log = launch(1)
        wait('teaching-request')
        worker_env = env | {'RITHMATICS_LLM_URL': f'http://127.0.0.1:{server.server_port}/native-rival',
                            'TYPESAFE_ENDPOINT': f'http://127.0.0.1:{server.server_port}/native-rival',
                            'RITHMATICS_LLM_MODEL': provider.SAVANT, 'TYPESAFE_MODEL': provider.SNAP,
                            'RITHMATICS_LLM_PROFILE': 'experimental-subq-v1',
                            'RITHMATICS_LLM_PROVIDER_ID': 'subq-native-relay', 'TYPESAFE_PROVIDER_ID': 'subq-native-relay',
                            'RITHMATICS_LLM_API_KEY': 'relay-only', 'TYPESAFE_API_KEY': 'relay-only',
                            'RITHMATICS_REVIEW_PROVIDER': 'typesafe', 'RITHMATICS_TACTIC_PROVIDER': 'typesafe'}
        with (output / 'worker.log').open('w') as stream:
            worker = subprocess.Popen([str(prepared / 'executables/ai_worker'), '--watch', str(output / 'history.ai')],
                                      env=worker_env, stdout=stream, stderr=subprocess.STDOUT)
        first = wait('phase1')
        native.wait_clean(client, log, 'RITHMATICS_PROVIDER_PHASE1_OK')
        digest = native.sha(output / 'history.json')
        client, log = launch(2)
        restored = wait('restored')
        if first['snapshot'] != restored['snapshot'] or native.sha(output / 'history.json') != digest:
            raise ValueError('Fresh native restore changed state or save bytes')
        (output / 'restart.continue').touch()
        wait('paused-teaching')
        native.stop(worker)
        worker = None
        count = relay.report['reservations']
        (output / 'worker.stopped').touch()
        wait('phase2')
        native.wait_clean(client, log, 'RITHMATICS_PROVIDER_PHASE2_OK')
        digest = native.sha(output / 'history.json')
        audit = json.loads(relay.tool('session_audit', output / 'history.json'))
        provider.save(output / 'audit.json', audit, True)
        if native.sha(output / 'history.json') != digest or relay.report['reservations'] != count or relay.failure.is_set():
            raise ValueError('Audit/outage integrity failed')
        verify(prepared, relay.plan, hosted, relay.plan_digest)
        relay.report.update(status='completed_requires_semantic_review', exact_restore=True, full_audit=True,
                            measured_seconds=time.monotonic() - started, assessment=summarize(output, audit, relay.report['calls']))
    finally:
        native.stop(client)
        native.stop(worker)
        with relay.lock:
            relay.closed = True
            if relay.report['status'] == 'running': relay.report['status'] = 'stopped_before_completion'
            relay.report['inflight_at_stop'] = relay.busy
        if thread is not None and thread.ident is not None: server.shutdown()
        if server is not None: server.server_close()
        if thread is not None and thread.ident is not None: thread.join(timeout=2)
        relay.report['artifacts'] = {str(p.relative_to(output)): native.sha(p) for p in sorted(output.rglob('*'))
                                     if p.is_file() and p.name != 'report.json'}
        relay.persist()
    return relay.report


def summarize(output, audit, calls):
    # Completion is not a quality pass: withheld dialogue, late results and fallback are outcomes.
    rows = []
    for terminal, request in [('teaching', 'teaching-request'), ('reflection', 'reflection-request'),
                              ('phase1', 'rematch-request'), ('paused-teaching', 'paused-teaching-request')]:
        end, start = native.read(output / f'{terminal}.json'), native.read(output / f'{request}.json')
        source = end['snapshot'].get('dialogue_source')
        job = start['snapshot']['pending_ai'][0]
        if source is not None and source['evidence']['conversation'] != job['observation']['dialogue_context']['evidence']['conversation']:
            raise ValueError('Displayed source does not belong to the checkpoint request')
        rows.append({'checkpoint': terminal, 'approved': source is not None,
                     'wait_ms': end['elapsed_ms'] - start['elapsed_ms'], 'source': source,
                     'display': end['dialogue_display'], 'source_display': end['source_display']})
    final = audit['state']
    if not audit['full_replay_matches'] or final['pending_ai'] or final['encounter'] != 2 or not final['paused']:
        raise ValueError('Final history state is incomplete')
    if native.read(output / 'teaching-request.json')['ordinary_save_sha256'] != native.read(output / 'phase2.json')['ordinary_save_sha256']:
        raise ValueError('Ordinary save changed')
    learned = final['apprenticeship']['diameter_bracing']
    breach = native.read(output / 'breach.json')['snapshot']['apprenticeship']['available_breach']
    if learned != breach or final['braces'] != 2:
        raise ValueError('Rematch did not retain original breach learning and paid braces')
    accepted = {e['AiCompleted']['result']['job_id'] for b in audit['batches'] for e in b['events'] if 'AiCompleted' in e}
    results = {r['job_id']: r['result'] for r in calls}
    for batch in audit['batches']:
        for event in batch['events']:
            if 'AiCompleted' in event:
                result = event['AiCompleted']['result']
                if results.get(result['job_id']) != result:
                    raise ValueError('Accepted completion differs from the recorded provider parse')
    expired = {e['AiExpired']['job_id'] for b in audit['batches'] for e in b['events'] if 'AiExpired' in e}
    jobs, actions, retired, acted_jobs = {}, [], set(), set()
    encounter = 1
    for batch in audit['batches']:
        for event in batch['events']:
            if 'AiRequested' in event:
                job = event['AiRequested']['job']
                jobs[job['id']] = job
                encounter = job['observation']['encounter']
            if 'AiExpired' in event: retired.add(event['AiExpired']['job_id'])
            if 'ProjectileLaunched' in event:
                effect = event['ProjectileLaunched']['projectile']
                acted_tick = effect['launched_tick']
                effect_kind = 'projectile'
            elif 'ScoutCreated' in event:
                effect = event['ScoutCreated']['scout']
                if effect['owner'] != 'Rival': continue
                acted_tick = effect['mode']['Attacking']['start_tick']
                effect_kind = 'scout'
            else: continue
            if effect['owner'] != 'Rival': continue
            start = native.read(output / f'tactics{encounter}-start.json')['snapshot']['tick']
            end = native.read(output / f'tactics{encounter}-end.json')['snapshot']['tick']
            if not start <= acted_tick <= end: continue
            charges = [e['ChalkSpent']['amount'] for e in batch['events'] if 'ChalkSpent' in e and e['ChalkSpent']['actor'] == 'Rival']
            if charges != [600]: raise ValueError('Rival action charge mismatch')
            result = batch['request']['command'].get('CompleteAi', {}).get('result')
            if result:
                job = jobs[result['job_id']]
            else:
                candidates = [j for j in jobs.values() if j['kind'] == 'Tactic' and j['id'] in retired - acted_jobs
                              and j['observation']['encounter'] == encounter and j['scheduled_tick'] <= acted_tick]
                job = max(candidates, key=lambda j: j['scheduled_tick']) if candidates else None
            if result and not job['scheduled_tick'] <= acted_tick <= job['scheduled_tick'] + 120:
                raise ValueError('Accepted tactic outside due/grace window')
            if job: acted_jobs.add(job['id'])
            actions.append({'encounter': encounter, 'source': 'model' if result else 'scripted-fallback',
                            'job_id': job['id'] if job else None, 'due_tick': job.get('scheduled_tick') if job else None,
                            'ticks_after_due': acted_tick - job['scheduled_tick'] if job else None,
                            'acted_tick': acted_tick, 'effect_kind': effect_kind, 'effect': effect, 'chalk_charge': 600})
    if [sum(a['encounter'] == number for a in actions) for number in (1, 2)] != [2, 2]:
        raise ValueError('Did not measure two actual scheduled turns in each duel')
    for number in (1, 2):
        end, start = (native.read(output / f'tactics{number}-{which}.json') for which in ('end', 'start'))
        if end['elapsed_ms'] - start['elapsed_ms'] < 5000:
            raise ValueError('Tactical window did not advance with ordinary wall time')
    return {'dialogue': rows, 'actions': actions,
            'calls': [{'job_id': r['job_id'], 'kind': r['job']['kind'], 'accepted_completion': r['job_id'] in accepted,
                       'expired_or_canceled': r['job_id'] in expired, 'relay_seconds': r.get('relay_seconds')}
                                      for r in calls], 'semantic_quality': 'unreviewed',
            'native_defaults_changed': False, 'hardware_tested': False}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--prepare', type=Path)
    mode.add_argument('--mock', type=Path, help='prepared directory; synthetic responses, no credentials')
    mode.add_argument('--execute', type=Path, help='requires fresh owner approval; irreversible one-use allowance')
    parser.add_argument('--output', type=Path)
    parser.add_argument('--godot', default=shutil.which('godot') or '/opt/homebrew/bin/godot')
    parser.add_argument('--approval', choices=[APPROVAL])
    args = parser.parse_args()
    if (args.prepare and (args.output or args.approval)) or (args.mock and args.approval):
        parser.error('Approval applies only to hosted execution; preparation takes no --output')
    if args.prepare:
        print(prepare(args.prepare, args.godot)['scope'])
    else:
        if not args.output or (args.execute and args.approval != APPROVAL):
            parser.error('Execution needs --output; hosted mode also requires the explicit approval token')
        result = execute(args.mock or args.execute, args.output, hosted=bool(args.execute))
        print(result['status'], result['reservations'], 'hosted' if args.execute else 'synthetic', 'attempts')


if __name__ == '__main__':
    main()
