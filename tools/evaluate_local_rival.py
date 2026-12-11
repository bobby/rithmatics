#!/usr/bin/env python3
"""Opt-in evaluation using an existing local model; no downloads or hosted calls."""
import argparse
import json
import hashlib
import os
from pathlib import Path
import shutil
import signal
import subprocess
import time
import urllib.request
from urllib.parse import urlsplit

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--model', default='command-r7b:latest')
parser.add_argument('--realtime', action='store_true', help='advance combat with wall time, then test a missing worker')
parser.add_argument('--counterplay', action='store_true', help='evaluate the encounter-pinned CounterplayV1 / sera-v5 profile')
parser.add_argument('--dialogue-only', action='store_true', help='evaluate nine frozen teaching contexts using grounded sera-v6 dialogue')
parser.add_argument('--reviewed-dialogue', action='store_true', help='evaluate the bounded sera-v8 generation/review/revision chain')
parser.add_argument('--review-corpus', action='store_true', help='classify the frozen nine-case v6 semantic regression corpus')
parser.add_argument('--perspective-corpus', action='store_true', help='use authored paired perspective diagnostics instead of the original nine cases')
parser.add_argument('--perspective-review', action='store_true', help='opt-in sera-review-v4 explicit speaker/addressee experiment')
parser.add_argument('--focused-review', action='store_true', help='opt-in sera-review-v3 focused-evidence corpus experiment')
parser.add_argument('--review-model', help='already downloaded local review model; defaults to the generation model')
parser.add_argument('--local-model-path', type=Path, help='existing GGUF file or MLX model directory; corpus benchmark only')
parser.add_argument('--json-prompt', action='store_true', help='explicit schema-in-prompt transport for local servers lacking constrained JSON decoding')
parser.add_argument('--server-url', default='http://127.0.0.1:8087', help='loopback-only OpenAI-compatible server for --local-model-path')
parser.add_argument('--output', type=Path, required=True, help='fresh evaluation directory')
args = parser.parse_args()
if args.json_prompt and not args.local_model_path:
    parser.error('--json-prompt requires --local-model-path')
if args.perspective_corpus and not args.review_corpus:
    parser.error('--perspective-corpus requires --review-corpus')
if args.perspective_review and (not args.review_corpus or args.focused_review):
    parser.error('--perspective-review requires --review-corpus and excludes --focused-review')
if args.focused_review and not args.review_corpus:
    parser.error('--focused-review currently requires --review-corpus')
if args.reviewed_dialogue:
    args.dialogue_only = True
if args.review_corpus and (args.dialogue_only or args.realtime or args.counterplay):
    parser.error('--review-corpus is a separate classification benchmark')
if args.realtime and os.name != 'posix':
    parser.error('The bounded realtime evaluation currently requires a POSIX host')
if args.dialogue_only and (args.realtime or args.counterplay):
    parser.error('--dialogue-only uses its own fixed teaching contexts; omit --realtime and --counterplay')
root = Path(__file__).resolve().parent.parent
origin = 'http://127.0.0.1:11434'
local_identity = None
if args.local_model_path:
    if not args.review_corpus:
        parser.error('--local-model-path currently requires --review-corpus')
    if args.review_model and args.review_model != args.model:
        parser.error('The local-file benchmark uses one explicit server model')
    parsed = urlsplit(args.server_url)
    if (parsed.scheme != 'http' or parsed.hostname != '127.0.0.1'
            or parsed.username or parsed.password or parsed.path not in ('', '/')
            or parsed.query or parsed.fragment):
        parser.error('--server-url must be an HTTP IPv4 loopback origin without credentials/path/query')
    origin = args.server_url.rstrip('/')
    model_path = args.local_model_path.resolve(strict=True)
    files = ([model_path] if model_path.is_file() else
             sorted(p for p in model_path.iterdir() if p.is_file()
                    and p.suffix in ('.json', '.safetensors', '.jinja')))
    if not files or not any(p.suffix in ('.safetensors', '.gguf') for p in files):
        parser.error('Expected existing local GGUF or MLX weights')
    manifest = []
    for path in files:
        digest = hashlib.sha256()
        with path.open('rb') as stream:
            for chunk in iter(lambda: stream.read(8 * 1024 * 1024), b''):
                digest.update(chunk)
        manifest.append({'file':path.name, 'bytes':path.stat().st_size, 'sha256':digest.hexdigest()})
    local_identity = {'path':str(model_path), 'files':manifest,
                      'digest':hashlib.sha256(json.dumps(manifest, sort_keys=True).encode()).hexdigest(),
                      'verification':'Local files hashed and server model ID checked; not remote attestation of loaded weights.'}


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


review_model = args.review_model or args.model
if local_identity:
    advertised = api('/v1/models')
    if not any(model.get('id') == args.model for model in advertised.get('data', [])):
        parser.error('--model must exactly match a model ID advertised by the local server')
    local_identity['server_models'] = advertised
    tag = review_tag = {'digest':local_identity['digest']}
else:
    tags = api('/api/tags')['models']
    tag = next((m for m in tags if m.get('name') == args.model), None)
    if tag is None or tag.get('size', 0) <= 0 or ':cloud' in args.model:
        parser.error('Select an already downloaded local model; cloud models/downloads are not allowed')
    details = api('/api/show', {'model': args.model})
    if details.get('remote_host') or details.get('remote_model'):
        parser.error('Remote model proxies are not allowed in this local evaluation')
    review_model = args.review_model or args.model
    review_tag = next((model for model in tags if model.get('name') == review_model), None)
    if review_tag is None or review_tag.get('size', 0) <= 0 or ':cloud' in review_model:
        parser.error('Select an already downloaded local review model; no cloud models/downloads')
    review_details = api('/api/show', {'model': review_model})
    if review_details.get('remote_host') or review_details.get('remote_model'):
        parser.error('Remote review proxies are not allowed')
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
if args.review_corpus:
    subprocess.run(['cargo', 'build', '--locked', '-p', 'ai_worker', '--example', 'review_fixture'], cwd=root, check=True)
review_fixture = root / 'target/debug/examples' / ('review_fixture' + suffix)
request_fixture = root / 'target/debug/examples' / ('request_fixture' + suffix)
env = {key: value for key, value in os.environ.items()
       if not key.startswith(('RITHMATICS_LLM_', 'RITHMATICS_TACTIC_', 'RITHMATICS_REVIEW_', 'TYPESAFE_'))}
env.update(RITHMATICS_LLM_URL=origin + '/v1/chat/completions',
           RITHMATICS_LLM_MODEL=args.model, RITHMATICS_LLM_API_KEY='ignored-local',
           RITHMATICS_LLM_PROVIDER_ID='local-file-server' if local_identity else 'ollama-local',
           RITHMATICS_TACTIC_PROVIDER='chat', RITHMATICS_REVIEW_MODEL=review_model)
if args.json_prompt:
    env['RITHMATICS_LLM_JSON_MODE'] = 'prompt'
request_options = ['--json-prompt'] if args.json_prompt else []
report = {'json_transport': 'schema-in-prompt, strict output validation' if args.json_prompt else 'response_format JSON schema', 'model': args.model, 'model_digest': tag['digest'],
          'review_model': review_model, 'review_model_digest': review_tag['digest'],
          'profile': 'sera-v8 reviewed dialogue' if args.reviewed_dialogue else 'sera-v6 teaching contexts' if args.dialogue_only else 'CounterplayV1' if args.counterplay else 'LegacyV2',
          'source_commit': subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=root, text=True).strip(),
          'source_dirty': bool(subprocess.check_output(['git', 'status', '--porcelain'], cwd=root)),
          'latency_scope': 'whole worker process per job, including startup, HTTP and durable output',
          'logical_clock': 'held at the decision tick during inference; this is not a realtime playtest',
          'cases': [], 'job_timings': []}
if local_identity:
    report['local_model_identity'] = local_identity
try:
    started = time.monotonic()
    api('/v1/chat/completions', {'model': review_model if args.review_corpus else args.model, 'max_tokens': 8, 'temperature': 0,
                               'messages': [{'role': 'user', 'content': 'Reply with the single word ready.'}]})
    report['warmup_seconds'] = round(time.monotonic() - started, 4)
    if args.reviewed_dialogue and review_model != args.model:
        started = time.monotonic()
        api('/v1/chat/completions', {'model': review_model, 'max_tokens': 8, 'temperature': 0,
                                   'messages': [{'role': 'user', 'content': 'Reply with ready.'}]})
        report['review_warmup_seconds'] = round(time.monotonic() - started, 4)
    if args.review_corpus:
        report['profile'] = ('sera-review-v4 perspective' if args.perspective_review else 'sera-review-v3 focused' if args.focused_review else 'sera-review-v2') + ' offline classifier benchmark, not a game replay'
        report['logical_clock'] = 'offline frozen proposals; no game clock or replay'
        original = json.loads((root / 'fixtures/ai/command-r7b-guided-v6.json').read_text())
        labels = json.loads((root / 'fixtures/ai/command-r7b-guided-v6-review.json').read_text())
        expected = {case['case']: case['finding'] == 'no_specific_error_found' for case in labels['cases']}
        corpus = original['cases']
        if args.perspective_corpus:
            import copy
            variant_path = root / 'fixtures/ai/dialogue-perspective-cases-v1.json'
            variants = json.loads(variant_path.read_text())
            report['authored_corpus'] = {'sha256':hashlib.sha256(variant_path.read_bytes()).hexdigest(),
                                         'classification':variants['classification']}
            by_name = {case['case']:case for case in corpus}
            corpus = []
            expected = {}
            for variant in variants['cases']:
                case = copy.deepcopy(by_name[variant['source_case']])
                case['case'] = variant['case']
                case['result']['output']['GuidedDialogue'].update(lesson=variant['lesson'], text=variant['text'])
                expected[variant['case']] = variant['expected_supported']
                corpus.append(case)
        for case in corpus:
            directory = args.output / case['case']
            directory.mkdir()
            source = directory / 'original.json'
            source.write_text(json.dumps(case))
            job = json.loads(subprocess.check_output([str(review_fixture), str(source), *(['perspective'] if args.perspective_review else ['focused'] if args.focused_review else [])], text=True))
            (directory / f'{job["id"]}.request.json').write_text(json.dumps(job))
            started = time.monotonic()
            result_path = directory / f'{job["id"]}.result.json'
            for _attempt in range(2):
                subprocess.run([str(worker), '--once', str(directory)], env=env, check=True, timeout=20)
                if result_path.exists() or (directory / f'{job["id"]}.failure.json').exists():
                    break
            elapsed = round(time.monotonic() - started, 4)
            result = json.loads(result_path.read_text()) if result_path.exists() else None
            job_path = directory / 'job.json'
            job_path.write_text(json.dumps(job))
            verdict = next(iter(result['output'].values()))['verdict'] if result else None
            report['cases'].append({'case':case['case'], 'job':job, 'result':result, 'worker_seconds':elapsed,
                                    'expected_supported':expected[case['case']], 'supported':(verdict == 'Supported') if verdict else None,
                                    'worker_budget':json.loads((directory / 'budget.json').read_text()),
                                    'request':json.loads(subprocess.check_output([str(request_fixture), str(job_path), review_model, *request_options], text=True))})
        report['unavailable_cases'] = sum(case['supported'] is None for case in report['cases'])
        report['corpus_matches'] = sum(case['supported'] is not None and case['expected_supported'] == case['supported'] for case in report['cases'])
        report['corpus_gate'] = 'passed' if report['corpus_matches'] == len(report['cases']) else 'failed'
    elif args.dialogue_only:
        report['logical_clock'] = 'frozen while discussing; accepted gameplay creates each context'
        report['latency_scope'] = 'whole case including worker process(es), authority application/audit/checkpoint'
        report['semantic_review'] = 'pending manual inspection; IDs/facts/replay validation alone do not prove prose correctness'
        for case in ['novice', 'learned', 'plain', 'braced', 'guarded', 'damaged', 'won', 'lost', 'conceded']:
            extra = ['reviewed'] if args.reviewed_dialogue else []
            subprocess.run([str(driver), 'prepare', str(args.output), case, *extra], check=True)
            directory = args.output / case
            started = time.monotonic()
            for _stage in range(8 if args.reviewed_dialogue else 1):
                subprocess.run([str(worker), '--once', str(directory / 'history.ai')], env=env, check=True, timeout=20)
                subprocess.run([str(driver), 'apply', str(args.output), case, *extra], check=True)
                evidence = json.loads((directory / 'report.json').read_text())
                if evidence['terminal']:
                    break
            if not evidence['terminal']:
                raise RuntimeError('Dialogue exceeded the bounded stage/attempt count')
            elapsed = round(time.monotonic() - started, 4)
            evidence['worker_seconds'] = elapsed
            evidence['request'] = json.loads(subprocess.check_output([str(request_fixture), str(directory / 'job.json'), args.model], text=True))
            for trace in evidence['trace']:
                job_path = directory / f'job-{trace["job"]["id"]}.json'
                job_path.write_text(json.dumps(trace['job']))
                model = review_model if trace['job']['kind'] == 'DialogueReview' else args.model
                trace['request'] = json.loads(subprocess.check_output([str(request_fixture), str(job_path), model], text=True))
            evidence['worker_budget'] = json.loads((directory / 'history.ai/budget.json').read_text())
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
    report['status'] = 'classified_corpus' if args.review_corpus else 'reviewed_and_replayed' if args.reviewed_dialogue else 'accepted_and_replayed'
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
