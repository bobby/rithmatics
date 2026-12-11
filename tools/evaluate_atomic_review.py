#!/usr/bin/env python3
"""Prepare a nine-case atomic-review benchmark offline; --live explicitly permits paid API calls."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time

def validate_corpus(cases, labels):
    names = [case['case'] for case in cases]
    if len(names) != 9 or len(set(names)) != 9 or set(names) != set(labels):
        raise ValueError('Expected exactly nine unique labeled cases before any live work')
    if any(Path(name).name != name or name in ('.', '..') for name in names):
        raise ValueError('Invalid case directory')


def reserve_worker_pass(report):
    if report['worker_passes_reserved'] >= 18:
        raise ValueError('Global benchmark reservation limit exhausted before worker launch')
    report['worker_passes_reserved'] += 1


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True, help='fresh directory')
    parser.add_argument('--model', default='jev-latest')
    parser.add_argument('--live', action='store_true', help='send up to18 paid requests; requires owner-approved budget and TYPESAFE_API_KEY')
    args = parser.parse_args()
    if args.live and not os.environ.get('TYPESAFE_API_KEY', '').strip():
        parser.error('Live evaluation requires TYPESAFE_API_KEY')
    root = Path(__file__).resolve().parent.parent
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    subprocess.run(['cargo','build','-p','ai_worker','--bin','ai_worker','--example','review_fixture','--example','request_fixture','--locked','--offline'],cwd=root,check=True)
    source = root/'fixtures/ai/command-r7b-guided-v6.json'
    labels_path = root/'fixtures/ai/command-r7b-guided-v6-review.json'
    labels = {case['case']:case['finding']=='no_specific_error_found' for case in json.loads(labels_path.read_text())['cases']}
    cases = json.loads(source.read_text())['cases']
    validate_corpus(cases, labels)
    report = {'mode':'live' if args.live else 'prepared_only_no_network','model':args.model,'policy':'atomic-review-v1',
              'source_commit':subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip(),
              'source_dirty':bool(subprocess.check_output(['git','status','--porcelain'],cwd=root)),
              'corpus_sha256':hashlib.sha256(source.read_bytes()).hexdigest(),
              'max_planned_requests':18,'worker_passes_reserved':0,'questions_per_request':4,'physical_call_reservations':0,'cases':[]}
    fixture = root/'target/debug/examples/review_fixture'
    requester = root/'target/debug/examples/request_fixture'
    worker = root/'target/debug/ai_worker'
    # Explicit provider/model; do not inherit chat/other-provider secrets into this benchmark.
    env = None
    if args.live:
        env = {key:value for key,value in os.environ.items() if not key.startswith(('RITHMATICS_', 'TYPESAFE_'))}

        env.update(TYPESAFE_MODEL=args.model,TYPESAFE_API_KEY=os.environ['TYPESAFE_API_KEY'],RITHMATICS_REVIEW_PROVIDER='typesafe',TYPESAFE_PROVIDER_ID=os.environ.get('TYPESAFE_PROVIDER_ID','typesafe'))
        if os.environ.get('TYPESAFE_ENDPOINT'):env['TYPESAFE_ENDPOINT']=os.environ['TYPESAFE_ENDPOINT']
    for case in cases:
        directory=output/case['case'];directory.mkdir()
        original=directory/'original.json';original.write_text(json.dumps(case))
        job=json.loads(subprocess.check_output([str(fixture),str(original)],text=True))
        path=directory/f'{job["id"]}.request.json';path.write_text(json.dumps(job))
        request=json.loads(subprocess.check_output([str(requester),str(path),args.model,'--typesafe-review'],text=True))
        row={'case':case['case'],'job':job,'request':request,'expected_supported':labels[case['case']]}
        if args.live:
            started=time.monotonic();result_path=directory/f'{job["id"]}.result.json'
            for _ in range(2):
                reserve_worker_pass(report)
                subprocess.run([str(worker),'--once',str(directory)],env=env,check=True,timeout=20)
                if result_path.exists() or (directory/f'{job["id"]}.failure.json').exists():break
            row['worker_seconds']=time.monotonic()-started
            row['result']=json.loads(result_path.read_text()) if result_path.exists() else None
            row['supported']=(row['result']['output']['DialogueAssessment']['verdict']=='Supported') if row['result'] else None
            budget=json.loads((directory/'budget.json').read_text());row['worker_budget']=budget
            report['physical_call_reservations']+=budget['calls']
            if budget['calls']>2 or report['physical_call_reservations']>18:raise RuntimeError('Benchmark reservation limit exceeded')
        report['cases'].append(row)
        (output/'report.json').write_text(json.dumps(report,indent=2)+'\n')
    if args.live:
        report['unavailable_cases']=sum(case['supported'] is None for case in report['cases'])
        report['corpus_matches']=sum(case['supported'] is not None and case['supported']==case['expected_supported'] for case in report['cases'])
        report['corpus_gate']='passed' if report['corpus_matches']==9 else 'failed'
    (output/'report.json').write_text(json.dumps(report,indent=2)+'\n')
    print(output/'report.json')


if __name__ == '__main__':
    main()
