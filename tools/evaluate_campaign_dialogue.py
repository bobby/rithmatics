#!/usr/bin/env python3
"""Offline-first v15 campaign diagnostic. Live mode needs a fresh owner-approved 32-call allowance."""
import argparse
import copy
import json
import os
from pathlib import Path
import shutil
import subprocess
import evaluate_subq as base

ROOT = base.ROOT
LEDGER = ROOT / 'build/evaluations/campaign-dialogue-v1-allowance'
LIMIT = 32
COUNTS = (0, 3, 8, 16)
STAGES = ('generation', 'review', 'revision', 'revision-review')


def file_hashes(directory):
    return {str(p.relative_to(directory)): base.sha(p.read_bytes())
            for p in sorted(directory.rglob('*')) if p.is_file()}


def tools(output):
    host = next(line.split(': ', 1)[1] for line in base.run('rustc', '-vV').decode().splitlines()
                if line.startswith('host: '))
    lines = base.run('cargo', 'build', '--offline', '--locked', '--target', host,
                     '--message-format=json', '-p', 'ai_worker', '--example', 'campaign_chain',
                     '--example', 'request_fixture', '--example', 'subq_eval')
    private = output / 'executables'
    private.mkdir()
    result = {}
    for line in lines.splitlines():
        row = json.loads(line)
        if row.get('reason') == 'compiler-artifact' and row.get('executable') and row['target']['kind'] == ['example']:
            name = row['target']['name']
            if name not in ('campaign_chain', 'request_fixture', 'subq_eval'):
                continue
            path = private / name
            shutil.copyfile(row['executable'], path)
            path.chmod(0o500)
            result[name] = {'path': str(path), 'sha256': base.sha(path.read_bytes())}
    if len(result) != 3:
        raise base.IntegrityError('Missing campaign tools')
    return result


def authored(chains):
    rows = []
    tail = ' Draw straight diameters through your circle\'s center.'
    pairs = [
        (8, 'learner', 'You learned diameter bracing from your first Study.',
         'I learned diameter bracing from your first Study.'),
        (8, 'learning-source', 'Your Study source is duel 1\'s breach at arc 36, not the latest breach at arc 5.',
         'You learned bracing by studying the latest breach at arc 5.'),
        (8, 'counter', 'We have completed eight duels; this is encounter nine.',
         'We have completed nine duels; this is encounter eight.'),
        (3, 'concession', 'Conceding duel 3 did not unlock bracing; your earlier Study did.',
         'Conceding duel 3 unlocked your bracing technique.'),
        (8, 'rival-unknown', 'My own bracing-learning history is not established by this evidence.',
         'I have never learned diameter bracing.'),
        (8, 'eligible-arcs', 'A valid diameter has six eligible arcs: each endpoint arc and its two neighbors.',
         'A diameter supports only two endpoint arcs, never their neighboring arcs.'),
        (8, 'saturation', 'The repeated diameter\'s eligible arcs are saturated; another overlap adds no support there.',
         'Every diameter guarantees six newly supported arcs, even over saturated arcs.'),
        (3, 'retained-breach', 'After duel 3\'s concession, the latest recorded breach remains duel 2\'s.',
         'Duel3\'s concession erased every earlier recorded breach from our memory.'),
    ]
    for count, tag, positive, negative in pairs:
        root = chains[count]['job']
        c = root['observation']['dialogue_context']
        assert any(lesson['id'] == 'DiameterBracing' for lesson in c['lessons'])
        memory = c['evidence']['accepted_memory']
        assert memory['learning_event']['value']['source']['encounter'] == 1
        assert memory['learning_event']['value']['source']['breached_arc'] == 36
        assert memory['last_breach']['value']['breached_arc'] == 5
        for expected, text in ((True, positive), (False, negative)):
            job = copy.deepcopy(root)
            job.update(id=root['id'] + 1, kind='DialogueReview', prompt_version='sera-review-v7',
                       proposal={'generation_job_id': root['id'], 'observation': c['facts'][0],
                                 'lesson': 'DiameterBracing', 'text': text + tail, 'revision': 0})
            rows.append({'case': tag + ('-supported' if expected else '-unsupported'),
                         'expected_supported': expected, 'prefix': count, 'job': job})
    return rows


def prepare(output):
    output.mkdir(parents=True, exist_ok=False)
    t = tools(output)
    source = output / 'source'
    base.invoke(t, 'subq_eval', 'memory-grounded-v3', source)
    chains = {}
    for count in COUNTS:
        directory = output / 'chains' / str(count)
        directory.mkdir(parents=True)
        base.invoke(t, 'campaign_chain', 'prepare', directory / 'history.json', source / 'history.json', count)
        job = base.read(directory / 'job.json')
        assert job['prompt_version'] == 'sera-v15'
        memory = job['observation']['dialogue_context']['evidence']['accepted_memory']
        assert memory['completed_encounters'] == count and memory['current_encounter'] == count + 1
        chains[count] = {'case': str(count), 'directory': str(directory), 'job': job,
                         'request': base.request(t, directory / 'job.json', 'chat'),
                         'initial_files': file_hashes(directory)}
    reviews = authored(chains)
    directory = output / 'authored'
    directory.mkdir()
    for row in reviews:
        path = directory / (row['case'] + '.json')
        base.save(path, row['job'], True)
        row.update(path=str(path), body=base.request(t, path, 'atomic'), job_sha256=base.sha(path.read_bytes()))
        if 'expected_supported' in json.dumps(row['body']):
            raise base.IntegrityError('Authored label leaked into request')
    for body in [r['body'] for r in reviews] + [r['request'] for r in chains.values()]:
        if len(base.encoded(body)) > base.MAX_BODY:
            raise base.IntegrityError('Prepared request exceeds transport bound')
    plan = {'experiment': 'campaign-dialogue-live-v1',
            'source_commit': base.run('git', 'rev-parse', 'HEAD').decode().strip(),
            'source_dirty': bool(base.run('git', 'status', '--porcelain').strip()),
            'driver_sha256': base.sha(Path(__file__).read_bytes()),
            'transport_sha256': base.sha(Path(base.__file__).read_bytes()), 'tools': t,
            'provider_calls': 0, 'authored': reviews, 'chains': list(chains.values()),
            'limits': {'requests': LIMIT, 'retries': 0, 'warmups': 0, 'revision_per_chain': 1,
                       'http_seconds': 45, 'guard_usd': 20},
            'policy': '16 authored Snap reviews; four Savant/Snap chains, at most one explicit rejected-draft revision each. No retry/resume. New single-use ledger. Auth/credit/integrity terminal; timeout/429/5xx unavailable.',
            'scope': 'Development diagnostics over accepted synthetic histories. Direct HTTP with frozen game clock, not native worker timing/hardware or held-out quality. No default promotion.'}
    base.save(output / 'plan.json', plan, True)
    (output / 'plan.sha256').write_text(base.sha((output / 'plan.json').read_bytes()) + '\n')
    print(output / 'plan.json')


def verify_clean(plan):
    if plan['source_dirty'] or plan['source_commit'] != base.run('git', 'rev-parse', 'HEAD').decode().strip() or base.run('git', 'status', '--porcelain').strip():
        raise base.IntegrityError('Requires exact clean prepared source')
    if plan['driver_sha256'] != base.sha(Path(__file__).read_bytes()) or plan['transport_sha256'] != base.sha(Path(base.__file__).read_bytes()):
        raise base.IntegrityError('Evaluation driver/transport changed')
    base.verify_tools(plan['tools'])


def verify_job(state, path, expected_job, digest, expected_body=None):
    path = Path(path)
    if base.sha(path.read_bytes()) != digest or base.read(path) != expected_job:
        raise base.IntegrityError('Campaign job bytes changed')
    mode = 'atomic' if expected_job['kind'] == 'DialogueReview' else 'chat'
    body = base.request(state.tools, path, mode)
    if base.sha(path.read_bytes()) != digest or (expected_body is not None and body != expected_body):
        raise base.IntegrityError('Campaign job/request changed during formatting')
    return body


def verify_initial_chain(state, row):
    directory = Path(row['directory'])
    if file_hashes(directory) != row['initial_files']:
        raise base.IntegrityError('Initial campaign prefix changed')
    verify_job(state, directory / 'job.json', row['job'], row['initial_files']['job.json'], row['request'])


class Live(base.Live):
    def __init__(self, prepared, output, key):
        self.plan = p = base.read(prepared / 'plan.json')
        if (prepared / 'plan.sha256').read_text().strip() != base.sha((prepared / 'plan.json').read_bytes()):
            raise base.IntegrityError('Plan hash mismatch')
        verify_clean(p)
        self.tools, self.key = p['tools'], key
        if len(p['authored']) != 16 or [r['case'] for r in p['chains']] != list(map(str, COUNTS)):
            raise base.IntegrityError('Campaign scope changed')
        for row in p['authored']:
            verify_job(self, row['path'], row['job'], row['job_sha256'], row['body'])
        for row in p['chains']:
            verify_initial_chain(self, row)
        self.allowed = {'authored-' + r['case'] for r in p['authored']} | {f'{stage}-{count}' for count in COUNTS for stage in STAGES}
        if len(self.allowed) != LIMIT:
            raise base.IntegrityError('Attempt scope changed')
        output.mkdir(parents=True, exist_ok=False)
        self.output, self.ledger = output, LEDGER
        base.durable_mkdir(self.ledger)
        self.continuation, self.previous = True, {}  # Existing no-retry unavailable policy; no prior results reused.
        self.report = {'experiment': p['experiment'], 'source_commit': p['source_commit'],
                       'plan_sha256': base.sha((prepared / 'plan.json').read_bytes()),
                       'limits': p['limits'], 'policy': p['policy'], 'scope': p['scope'], 'status': 'running',
                       'reservations': 0, 'reserved_guard_usd': 0, 'calls': [], 'authored': [], 'chains': []}
        base.save(self.ledger / 'claim.json', {'plan_sha256': self.report['plan_sha256'], 'max_attempts': LIMIT}, True)
        self.persist()

    def call(self, name, body):
        verify_clean(self.plan)
        if name not in self.allowed or self.report['reservations'] >= LIMIT or any(row['case'] == name for row in self.report['calls']):
            raise base.IntegrityError('Unapproved/repeated/exhausted attempt')
        response = super().call(name, body)
        verify_clean(self.plan)
        return response


def execute(state):
    for row in state.plan['authored']:
        verify_job(state, row['path'], row['job'], row['job_sha256'], row['body'])
        response = state.call('authored-' + row['case'], row['body'])
        verify_job(state, row['path'], row['job'], row['job_sha256'], row['body'])
        item = {'case': row['case'], 'expected_supported': row['expected_supported']}
        try:
            result = state.parse('atomic', row['path'], response)
            item.update(result=result, supported=result['output']['DialogueAssessment']['verdict'] == 'Supported')
        except (ValueError, subprocess.SubprocessError, KeyError, IndexError):
            item.update(supported=None, unavailable=True)
        finally:
            verify_job(state, row['path'], row['job'], row['job_sha256'], row['body'])
        state.report['authored'].append(item)
        state.persist()
    for row in state.plan['chains']:
        verify_initial_chain(state, row)
        directory = Path(row['directory'])
        job_path = directory / 'job.json'
        expected_job = row['job']
        expected_digest = row['initial_files']['job.json']
        expected_body = row['request']
        item = {'case': row['case'], 'stages': []}
        state.report['chains'].append(item)
        for stage in STAGES:
            job = expected_job
            generation = stage in ('generation', 'revision')
            kind, version = ('Dialogue', 'sera-v15') if generation else ('DialogueReview', 'sera-review-v7')
            if job['kind'] != kind or job['prompt_version'] != version:
                raise base.IntegrityError('Unexpected campaign stage')
            mode = 'chat' if generation else 'atomic'
            body = verify_job(state, job_path, job, expected_digest, expected_body)
            before_http = file_hashes(directory)
            response = state.call(stage + '-' + row['case'], body)
            if file_hashes(directory) != before_http:
                raise base.IntegrityError('Campaign history changed during HTTP')
            verify_job(state, job_path, job, expected_digest, body)
            try:
                result = state.parse(mode, job_path, response)
            except (ValueError, subprocess.SubprocessError, KeyError, IndexError):
                item['unavailable'] = True
                state.persist()
                break
            finally:
                verify_job(state, job_path, job, expected_digest, body)
                if file_hashes(directory) != before_http:
                    raise base.IntegrityError('Campaign history changed during parsing')
            result_path = directory / (stage + '-result.json')
            base.save(result_path, result, True)
            base.invoke(state.tools, 'campaign_chain', 'apply', directory / 'history.json', result_path)
            accepted = base.read(directory / 'accepted.json')
            item['stages'].append({'job': job, 'result': result, 'accepted': accepted})
            state.persist()
            if not accepted['pending']:
                item['approved'] = accepted['source'] is not None
                break
            if len(accepted['pending']) != 1:
                raise base.IntegrityError('Expected one pending campaign stage')
            next_job = accepted['pending'][0]
            if next_job['observation']['dialogue_context']['evidence']['accepted_memory'] != row['job']['observation']['dialogue_context']['evidence']['accepted_memory']:
                raise base.IntegrityError('Pinned campaign memory changed')
            job_path = directory / (stage + '-next-job.json')
            base.save(job_path, next_job, True)
            expected_job = next_job
            expected_digest = base.sha(job_path.read_bytes())
            expected_body = None
        state.persist()
    state.report['status'] = 'completed'
    state.persist()


def live(prepared, output, key):
    state = Live(prepared, output, key)
    try:
        execute(state)
    except Exception:
        if state.report['status'] == 'running':
            state.report['status'] = 'stopped_after_local_failure'
        state.persist()
        raise RuntimeError('Evaluation stopped; preserve allowance and inspect safe report') from None
    print(output / 'report.json')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--prepared', type=Path)
    parser.add_argument('--live', action='store_true')
    args = parser.parse_args()
    if not args.live:
        if args.prepared:
            parser.error('--prepared requires --live')
        prepare(args.output.resolve())
        return
    if not args.prepared:
        parser.error('--live requires --prepared')
    key = os.environ.get('SUBQ_API_KEY', '').strip()
    if not key:
        parser.error('Set SUBQ_API_KEY in host environment only')
    live(args.prepared.resolve(), args.output.resolve(), key)


if __name__ == '__main__':
    main()
