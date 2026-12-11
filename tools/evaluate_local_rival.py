#!/usr/bin/env python3
"""Opt-in evaluation using an existing local Ollama model; no downloads or hosted calls."""
import argparse
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import time
import urllib.request

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--model', default='command-r7b:latest')
parser.add_argument('--realtime', action='store_true', help='advance combat with wall time, then test a missing worker')
parser.add_argument('--counterplay', action='store_true', help='evaluate the encounter-pinned CounterplayV1 / sera-v5 profile')
parser.add_argument('--dialogue-only', action='store_true', help='evaluate nine frozen teaching contexts using grounded sera-v6 dialogue')
parser.add_argument('--output', type=Path, required=True, help='fresh evaluation directory')
args = parser.parse_args()
if args.realtime and os.name != 'posix':
    parser.error('The bounded realtime evaluation currently requires a POSIX host')
if args.dialogue_only and (args.realtime or args.counterplay):
    parser.error('--dialogue-only uses its own fixed teaching contexts; omit --realtime and --counterplay')
root = Path(__file__).resolve().parent.parent
origin = 'http://127.0.0.1:11434'


def api(path, body=None):
    request = urllib.request.Request(origin + path, headers={'Content-Type': 'application/json'},
                                    data=None if body is None else json.dumps(body).encode())
    with urllib.request.urlopen(request, timeout=45) as response:
        raw = response.read(1_048_577)
    if len(raw) > 1_048_576:
        raise RuntimeError('Oversized local model response')
    return json.loads(raw)


def run_realtime(command, env, timeout=70):
    """Own the entire process group through normal exit, failure, timeout and interruption."""
    with subprocess.Popen(command, env=env, start_new_session=True) as process:
        try:
            code = process.wait(timeout=timeout)
            if code:
                raise subprocess.CalledProcessError(code, process.args)
        finally:
            # This also catches a worker orphaned by an abnormal driver exit.
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            process.wait()


tags = api('/api/tags')['models']
tag = next((m for m in tags if m.get('name') == args.model), None)
if tag is None or tag.get('size', 0) <= 0 or ':cloud' in args.model:
    parser.error('Select an already downloaded local model; cloud models/downloads are not allowed')
details = api('/api/show', {'model': args.model})
if details.get('remote_host') or details.get('remote_model'):
    parser.error('Remote model proxies are not allowed in this local evaluation')
args.output = args.output.resolve()
args.output.mkdir(parents=True, exist_ok=False)
subprocess.run(['cargo', 'build', '--locked', '-p', 'ai_worker', '--bin', 'ai_worker', '--example', 'request_fixture'], cwd=root, check=True)
subprocess.run(['cargo', 'build', '--locked', '-p', 'state_local', '--example', 'rival_eval'], cwd=root, check=True)
suffix = '.exe' if os.name == 'nt' else ''
worker = root / 'target/debug' / ('ai_worker' + suffix)
driver = root / 'target/debug/examples' / ('rival_eval' + suffix)
if args.realtime:
    subprocess.run(['cargo', 'build', '--locked', '-p', 'state_local', '--example', 'realtime_rival_eval'], cwd=root, check=True)
    driver = root / 'target/debug/examples' / ('realtime_rival_eval' + suffix)
if args.dialogue_only:
    subprocess.run(['cargo', 'build', '--locked', '-p', 'state_local', '--example', 'dialogue_eval'], cwd=root, check=True)
    driver = root / 'target/debug/examples' / ('dialogue_eval' + suffix)
request_fixture = root / 'target/debug/examples' / ('request_fixture' + suffix)
env = {key: value for key, value in os.environ.items()
       if not key.startswith(('RITHMATICS_LLM_', 'RITHMATICS_TACTIC_', 'TYPESAFE_'))}
env.update(RITHMATICS_LLM_URL=origin + '/v1/chat/completions',
           RITHMATICS_LLM_MODEL=args.model, RITHMATICS_LLM_API_KEY='ignored-local',
           RITHMATICS_TACTIC_PROVIDER='chat')
report = {'model': args.model, 'model_digest': tag['digest'],
          'profile': 'sera-v6 teaching contexts' if args.dialogue_only else 'CounterplayV1' if args.counterplay else 'LegacyV2',
          'source_commit': subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=root, text=True).strip(),
          'source_dirty': bool(subprocess.check_output(['git', 'status', '--porcelain'], cwd=root)),
          'latency_scope': 'whole worker process per job, including startup, HTTP and durable output',
          'logical_clock': 'held at the decision tick during inference; this is not a realtime playtest',
          'cases': [], 'job_timings': []}
try:
    started = time.monotonic()
    api('/v1/chat/completions', {'model': args.model, 'max_tokens': 8, 'temperature': 0,
                               'messages': [{'role': 'user', 'content': 'Reply with the single word ready.'}]})
    report['warmup_seconds'] = round(time.monotonic() - started, 4)
    if args.dialogue_only:
        report['logical_clock'] = 'frozen while discussing; accepted gameplay creates each context'
        report['semantic_review'] = 'pending manual inspection; IDs/facts/replay validation alone do not prove prose correctness'
        for case in ['novice', 'learned', 'plain', 'braced', 'guarded', 'damaged', 'won', 'lost', 'conceded']:
            subprocess.run([str(driver), 'prepare', str(args.output), case], check=True)
            directory = args.output / case
            started = time.monotonic()
            subprocess.run([str(worker), '--once', str(directory / 'history.ai')], env=env, check=True, timeout=15)
            elapsed = round(time.monotonic() - started, 4)
            subprocess.run([str(driver), 'apply', str(args.output), case], check=True)
            evidence = json.loads((directory / 'report.json').read_text())
            evidence['worker_seconds'] = elapsed
            evidence['request'] = json.loads(subprocess.check_output([str(request_fixture), str(directory / 'job.json'), args.model], text=True))
            report['cases'].append(evidence)
    elif args.realtime:
        report['latency_scope'] = 'wall time to scheduled action, including worker polling and authority persistence'
        report['logical_clock'] = 'advances with monotonic wall time during tactical inference; pauses only for post-action dialogue'
        try:
            run_realtime([str(driver), str(args.output), str(worker), *(['counterplay'] if args.counterplay else [])], env)
        finally:
            evidence = args.output / 'realtime.json'
            if evidence.exists():
                report['cases'] = json.loads(evidence.read_text())['cases']
                for case in report['cases']:
                    for trace in case['accepted']:
                        job_file = args.output / f'context-{trace["job"]["id"]}.json'
                        job_file.write_text(json.dumps(trace['job']))
                        trace['request'] = json.loads(subprocess.check_output([str(request_fixture), str(job_file), args.model], text=True))
    else:
        for pattern in ['plain', 'braced']:
            subprocess.run([str(driver), 'prepare', str(args.output), pattern, *(['counterplay'] if args.counterplay else [])], check=True)
            spool = args.output / 'history.ai'
            requests = [(json.loads(p.read_text()), p) for p in spool.glob('*.request.json')]
            if len(requests) != 2:
                raise RuntimeError('Expected exactly one dialogue and one tactical job')
            requests.sort(key=lambda item: item[0]['kind'] != 'Tactic')
            for job, request in requests:
                call = args.output / f'call-{job["id"]}'
                call.mkdir()
                shutil.copy2(request, call / request.name)
                started = time.monotonic()
                subprocess.run([str(worker), '--once', str(call)], env=env, check=True, timeout=15)
                elapsed = round(time.monotonic() - started, 4)
                report['job_timings'].append({'id': job['id'], 'kind': job['kind'], 'seconds': elapsed,
                                              'request': json.loads(subprocess.check_output([str(request_fixture), str(request), args.model], text=True))})
                result = call / f'{job["id"]}.result.json'
                if not result.exists():
                    raise RuntimeError('Local inference failed; inspect the call directory. No retry was made.')
                shutil.copy2(result, spool / result.name)
            subprocess.run([str(driver), 'apply', str(args.output), pattern, *(['counterplay'] if args.counterplay else [])], check=True)
            report['cases'].append(json.loads((args.output / f'{pattern}.json').read_text()))
    if args.counterplay:
        effects = []
        for case in report['cases']:
            if case['pattern'] == 'unavailable':
                continue
            tactic = next(trace['result']['output']['Tactic']['tactic']
                          for trace in case['accepted'] if trace['job']['kind'] == 'Tactic')
            if args.realtime:
                projectiles = [event['ProjectileLaunched']['projectile'] for event in case['attacks']
                               if 'ProjectileLaunched' in event]
                scouts = [event['ScoutCreated']['scout'] for event in case['attacks'] if 'ScoutCreated' in event]
            else:
                projectiles, scouts = case['projectiles'], case['chalklings']
            if tactic == 'SendChalkling':
                if projectiles or len(scouts) != 1:
                    raise RuntimeError('Accepted scout tactic did not create a scout')
                effect = ('Scout', scouts[0]['health'])
            else:
                expected = ('RoundWave', 3, 30) if tactic == 'ProbeWeakArc' else ('SawWave', 4, 42)
                if len(projectiles) != 1 or scouts:
                    raise RuntimeError('Accepted wave tactic did not launch one wave')
                wave = projectiles[0]
                effect = (wave['tool'], wave['damage'], wave['impact_tick'] - wave['launched_tick'])
                if effect != expected:
                    raise RuntimeError(f'Accepted tactic has the wrong physical effect: {tactic} {effect}')
            effects.append(effect)
        report['tactical_effects'] = effects
        report['meaningful_tactical_variation'] = len(effects) == 2 and effects[0] != effects[1]
        if not report['meaningful_tactical_variation']:
            raise RuntimeError('Model responses did not produce different combat effects across the two patterns')
    report['status'] = 'accepted_and_replayed'
except KeyboardInterrupt:
    report['status'] = 'interrupted'
    raise
except Exception as error:
    report['status'] = 'failed'
    report['error_type'] = type(error).__name__
    raise
finally:
    (args.output / 'report.json').write_text(json.dumps(report, indent=2) + '\n')
print(args.output / 'report.json')
