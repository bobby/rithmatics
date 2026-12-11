#!/usr/bin/env python3
"""Offline sensitivity analysis of retained Jev judgments. Never invokes a provider."""
import argparse
import hashlib
import json
import math
from pathlib import Path
import subprocess

QUESTIONS = ('facts', 'rules', 'roles', 'lesson')


def scores_from_report(report, negative):
    cases = report['cases']
    if len(cases) != 9 or len({row['case'] for row in cases}) != 9:
        raise ValueError('Expected the complete, unique nine-case recorded corpus')
    if sum(row['expected_supported'] is True for row in cases) != 4:
        raise ValueError('Expected four supported reference cases')
    rows = []
    for row in cases:
        if type(row['expected_supported']) is not bool:
            raise ValueError('Missing boolean reference label')
        actual_model = row['response']['model'] if negative else row['result']['model']
        if actual_model != 'jev-1.14.0':
            raise ValueError('Unexpected recorded model')
        scores = row['violation_probabilities'] if negative else row['result']['review_judgments']
        values = []
        for name in QUESTIONS:
            probability = scores[name]
            if type(probability) not in (float, int) or not math.isfinite(probability) or not 0 <= probability <= 1:
                raise ValueError('Invalid probability')
            values.append(1 - probability if negative else probability)
        rows.append({'case': row['case'], 'expected_supported': row['expected_supported'],
                     'support_scores': dict(zip(QUESTIONS, values))})
    return rows


def counts(rows, accepted):
    approved = set(accepted)
    return {
        'true_accepts': sum(row['expected_supported'] and row['case'] in approved for row in rows),
        'false_accepts': sum(not row['expected_supported'] and row['case'] in approved for row in rows),
        'supported_not_accepted': sum(row['expected_supported'] and row['case'] not in approved for row in rows),
        'unsupported_not_accepted': sum(not row['expected_supported'] and row['case'] not in approved for row in rows),
    }


def positive_floor(rows):
    positives = [row for row in rows if row['expected_supported']]
    if not positives:
        raise ValueError('No supported training rows')
    return {name: min(row['support_scores'][name] for row in positives) for name in QUESTIONS}


def accepted_by(row, floor):
    return all(row['support_scores'][name] >= floor[name] for name in QUESTIONS)


def analyze(rows):
    # The acceptance set for any shared threshold changes only at a recorded
    # minimum, or immediately above it. This covers the entire [0,1] interval.
    minima = {min(row['support_scores'].values()) for row in rows}
    thresholds = sorted({0.0, 1.0, 0.9, *minima,
                         *(math.nextafter(value, math.inf) for value in minima if value < 1)})
    sweep = []
    for threshold in thresholds:
        accepted = [row['case'] for row in rows if min(row['support_scores'].values()) >= threshold]
        sweep.append({'threshold': threshold, 'accepted': accepted, **counts(rows, accepted)})
    safe = [row for row in sweep if row['false_accepts'] == 0]
    full_floor = positive_floor(rows)
    fitted = [row['case'] for row in rows if accepted_by(row, full_floor)]
    loo = []
    for held in rows:
        training = [row for row in rows if row['case'] != held['case']]
        floor = positive_floor(training)
        training_accepted = [row['case'] for row in training if accepted_by(row, floor)]
        loo.append({'held_case': held['case'], 'expected_supported': held['expected_supported'],
                    'thresholds_fit_without_held_case': floor,
                    'training_counts': counts(training, training_accepted),
                    'held_accepted': accepted_by(held, floor)})
    correct = sum(row['held_accepted'] == row['expected_supported'] for row in loo)
    return {
        'rows': rows,
        'shared_threshold_sweep': sweep,
        'maximum_supported_accepted_with_zero_reference_false_accepts': max(row['true_accepts'] for row in safe),
        'shared_threshold_can_separate_all_nine': any(row['true_accepts'] == 4 and row['false_accepts'] == 0 for row in sweep),
        'per_question_positive_floor_fit': {'thresholds': full_floor, 'accepted': fitted, **counts(rows, fitted)},
        'leave_one_out_positive_floor': {'rows': loo, 'correct_binary_decisions': correct, 'total': len(rows)},
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True, help='new output JSON file')
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    comparison = json.loads((root / 'fixtures/ai/jev-atomic-comparison-v1.json').read_bytes())
    inputs, sources, variants = {}, {}, {}
    for variant, filename in [('positive', 'jev-atomic-positive-v1.json'),
                              ('negative', 'jev-atomic-negative-probe-v1.json')]:
        path = root / 'fixtures/ai' / filename
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        if digest != comparison[variant + '_artifact_sha256']:
            raise ValueError('Recorded experiment does not match retained comparison hash')
        inputs[variant] = scores_from_report(json.loads(path.read_bytes()), variant == 'negative')
        sources[variant] = {'path': str(path.relative_to(root)), 'sha256': digest}
        variants[variant] = analyze(inputs[variant])
    if {row['case']: row['expected_supported'] for row in inputs['positive']} != {
            row['case']: row['expected_supported'] for row in inputs['negative']}:
        raise ValueError('Wording variants have different reference cases/labels')
    report = {
        'experiment': 'recorded-jev-threshold-sensitivity-v1',
        'source_commit': subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=root, text=True).strip(),
        'source_dirty': bool(subprocess.check_output(['git', 'status', '--porcelain'], cwd=root)),
        'sources': sources, 'new_inference_calls': 0,
        'method': 'Shared-threshold acceptance sweep; per-question minimum-positive-score fit; leave-one-case-out refit. Negative violation scores are complemented into support scores. Non-acceptance includes abstention and is not counted as explicit semantic rejection.',
        'limitations': 'Same nine development cases, four supported labels, no independent held-out encounters or calibration guarantee. Leave-one-out is a sensitivity diagnostic on this already-inspected corpus. No production policy or game default changes.',
        'variants': variants,
    }
    with args.output.open('x') as output:
        json.dump(report, output, indent=2, allow_nan=False)
        output.write('\n')
    print(args.output)


if __name__ == '__main__':
    main()
