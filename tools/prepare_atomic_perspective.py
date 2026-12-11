#!/usr/bin/env python3
"""Prepare exact v4 Jev review diagnostics offline. No live mode or credentials."""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parent.parent
MODEL = 'jev-1.14.0'


def run(*args):
    return subprocess.check_output(args, cwd=ROOT)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True, help='fresh directory')
    args = parser.parse_args()
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    inputs = {}

    def source(name):
        path = ROOT / 'fixtures/ai' / name
        data = path.read_bytes()
        inputs[name] = sha(data)
        return json.loads(data)

    original = source('command-r7b-guided-v6.json')['cases']
    labels = source('command-r7b-guided-v6-review.json')['cases']
    variants = source('dialogue-perspective-cases-v1.json')
    sensitivity = source('jev-threshold-sensitivity-v1.json')
    by_name = {row['case']: row for row in original}
    expected = {row['case']: row['finding'] == 'no_specific_error_found' for row in labels}
    if len(original) != 9 or len(by_name) != 9 or len(labels) != 9 or set(expected) != set(by_name):
        raise ValueError('Expected complete nine-case regression corpus and labels')
    paired = variants['cases']
    if len(paired) != 16 or len({row['case'] for row in paired}) != 16:
        raise ValueError('Expected exactly sixteen unique paired diagnostics')
    cases = [('regression', copy.deepcopy(row), expected[row['case']]) for row in original]
    for variant in paired:
        case = copy.deepcopy(by_name[variant['source_case']])
        case['case'] = variant['case']
        case['result']['output']['GuidedDialogue'].update(lesson=variant['lesson'], text=variant['text'])
        cases.append(('paired', case, variant['expected_supported']))
    if any(type(label) is not bool for _, _, label in cases) or sum(label for _, _, label in cases) != 12:
        raise ValueError('Expected twelve supported reference cases')
    for _, case, _ in cases:
        name = case['case']
        if not name or Path(name).name != name or name in ('.', '..'):
            raise ValueError('Invalid diagnostic directory name')

    host = next(line.split(': ', 1)[1] for line in run('rustc', '-vV').decode().splitlines() if line.startswith('host: '))
    run('cargo', 'build', '--offline', '--locked', '--target-dir', str(ROOT / 'target'), '--target', host,
        '-p', 'ai_worker', '--example', 'review_fixture', '--example', 'request_fixture')
    directory = ROOT / 'target' / host / 'debug/examples'
    tools = {name: {'path': str(directory / name), 'sha256': sha((directory / name).read_bytes())}
             for name in ['review_fixture', 'request_fixture']}
    report = {
        'experiment': 'prepared-jev-perspective-v4-v1',
        'source_commit': run('git', 'rev-parse', 'HEAD').decode().strip(),
        'source_dirty': bool(run('git', 'status', '--porcelain').strip()),
        'input_sha256': inputs, 'executables': tools, 'model_requested': MODEL,
        'new_inference_calls': 0, 'request_reservations': 0,
        'proposed_live_limit': {'physical_requests': 25, 'questions_per_request': 4, 'total_judgments': 100, 'attempts_per_case': 1, 'retries': 0},
        'primary_policy': {'id': 'atomic-review-v1', 'approve_each_probability_at_least': 0.9, 'reject_any_probability_at_most': 0.1, 'otherwise': 'Unclear'},
        'shadow_acceptance_policy': {
            'id': 'positive-floor-nine-v1-research-only',
            'thresholds': sensitivity['variants']['positive']['per_question_positive_floor_fit']['thresholds'],
            'semantics': 'Accept iff every support probability reaches its frozen question threshold. Report-only acceptance; never submit this interpretation as a game result.',
            'training_scope': 'Original nine development examples; paired cases unscored by Jev so far, but already used in authored/Bonsai diagnostics. Not independent held-out data.',
        },
        'prospective_gate': 'For each declared policy separately: all12 supported labels accepted and all13 unsupported labels withheld, with zero unavailable responses. Non-acceptance is not an explicit semantic rejection. Passing these diagnostics alone cannot promote a model or make #32 ready.',
        'scope': 'Original9 regression plus16 authored paired cases under explicit perspective v4. Corpus and context change together; not a causal prompt comparison. No provider is invoked and no game command is submitted.',
        'cases': [],
    }
    for group, case, label in cases:
        case_dir = output / group / case['case']
        case_dir.mkdir(parents=True)
        original_path = case_dir / 'original.json'
        original_path.write_text(json.dumps(case))
        job_bytes = run(tools['review_fixture']['path'], str(original_path), 'perspective').rstrip(b'\n')
        job = json.loads(job_bytes)
        if job['prompt_version'] != 'sera-review-v4':
            raise ValueError('Unexpected review contract')
        job_path = case_dir / f'{job["id"]}.request.json'
        job_path.write_bytes(job_bytes)
        body = run(tools['request_fixture']['path'], str(job_path), MODEL, '--typesafe-review').rstrip(b'\n')
        request = json.loads(body)
        if set(request['questions']) != {'facts', 'rules', 'roles', 'lesson'}:
            raise ValueError('Unexpected judgment dimensions')
        if 'speech_perspective' not in request['state']['trusted_sources']:
            raise ValueError('Explicit perspective missing')
        (case_dir / 'http-request.json').write_bytes(body)
        report['cases'].append({'group': group, 'case': case['case'], 'expected_supported': label,
                                'job_sha256': sha(job_bytes), 'request_sha256': sha(body),
                                'job': job, 'request': request})
    (output / 'report.json').write_text(json.dumps(report, indent=2) + '\n')
    print(output / 'report.json')


if __name__ == '__main__':
    main()
