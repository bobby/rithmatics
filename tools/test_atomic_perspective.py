#!/usr/bin/env python3
"""Frozen diagnostic preflight and real worker/loopback budget tests; no hosted calls."""
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import threading
import unittest
from unittest.mock import patch

import evaluate_atomic_perspective as evaluator


class MockProvider:
    def __init__(self, manifest, mode='valid'):
        self.manifest = manifest
        self.mode = mode
        self.requests = []
        self.errors = []
        outer = self

        class Handler(BaseHTTPRequestHandler):
            def do_POST(self):
                body = self.rfile.read(int(self.headers['Content-Length']))
                index = len(outer.requests)
                outer.requests.append(body)
                row = outer.manifest['cases'][index]
                if evaluator.sha(body) != row['request_sha256']:
                    outer.errors.append('Wire body differs from frozen request')
                if self.headers.get('Authorization') != 'Bearer test-only-key':
                    outer.errors.append('Unexpected test credential')
                self.send_response(503 if outer.mode == 'outage' else 200)
                self.send_header('Content-Type', 'application/json')
                supported = row['expected_supported']
                response = {'model': evaluator.MODEL if outer.mode != 'wrong_model' else 'unexpected-model',
                            'answers': {key: {'type': 'noul', 'noul': 1 if supported else 0} for key in evaluator.DIMENSIONS},
                            'usage': {'input_tokens': 100, 'output_tokens': 20}}
                data = json.dumps(response).encode()
                self.send_header('Content-Length', str(len(data)))
                self.end_headers()
                self.wfile.write(data)

            def log_message(self, *_args):
                pass

        self.server = ThreadingHTTPServer(('127.0.0.1', 0), Handler)
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)

    def __enter__(self):
        self.thread.start()
        return self

    def __exit__(self, *_args):
        self.server.shutdown()
        self.server.server_close()
        self.thread.join()

    def env(self):
        result = {key: value for key, value in os.environ.items() if not key.startswith(('RITHMATICS_', 'TYPESAFE_'))}
        result.update(TYPESAFE_API_KEY='test-only-key', TYPESAFE_PROVIDER_ID='typesafe-test', TYPESAFE_MODEL=evaluator.MODEL,
                      RITHMATICS_REVIEW_PROVIDER='typesafe', TYPESAFE_ENDPOINT=f'http://127.0.0.1:{self.server.server_port}/v1/systemone')
        return result


def report():
    return {'cases': [], 'request_reservations': 0, 'status': 'preflight_passed', 'mode': 'loopback_mock'}


class PerspectiveTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.temporary = tempfile.TemporaryDirectory(prefix='rithmatics-atomic-perspective-')
        cls.root = Path(cls.temporary.name)
        cls.prepared = cls.root / 'prepared'
        subprocess.run([sys.executable, str(evaluator.ROOT / 'tools/prepare_atomic_perspective.py'),
                        '--output', str(cls.prepared)], check=True, capture_output=True)
        cls.manifest = evaluator.load_manifest()
        cls.host, cls.tools = evaluator.build_tools()
        cls.plan = evaluator.preflight(cls.prepared, cls.manifest, cls.tools)

    @classmethod
    def tearDownClass(cls):
        cls.temporary.cleanup()

    def ledger(self, name):
        return self.root / name

    def test_offline_cli_ignores_credentials_and_never_calls_provider(self):
        with MockProvider(self.manifest) as provider:
            output = self.root / 'offline.json'
            result = subprocess.run([sys.executable, str(evaluator.ROOT / 'tools/evaluate_atomic_perspective.py'),
                                     '--prepared', str(self.prepared), '--output', str(output)],
                                    env=provider.env(), capture_output=True, text=True, timeout=90)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(provider.requests, [])
            value = json.loads(output.read_text())
            self.assertEqual(value['mode'], 'offline_preflight')
            self.assertEqual(value['request_reservations'], 0)

    def test_exact_25_calls_concurrent_and_repeated_invocations_cannot_relaunch(self):
        ledger = self.ledger('concurrent')
        outcomes = []
        barrier = threading.Barrier(2)
        with MockProvider(self.manifest) as provider:
            def attempt():
                barrier.wait()
                try:
                    outcomes.append(evaluator.execute(self.plan, self.manifest, self.tools, ledger, provider.env(), report()))
                except FileExistsError:
                    outcomes.append('refused')
            threads = [threading.Thread(target=attempt) for _ in range(2)]
            for thread in threads: thread.start()
            for thread in threads: thread.join(timeout=90)
            self.assertTrue(all(not thread.is_alive() for thread in threads))
            self.assertEqual(outcomes.count('refused'), 1)
            completed = next(value for value in outcomes if isinstance(value, dict))
            self.assertEqual(completed['status'], 'completed')
            self.assertEqual(completed['request_reservations'], 25)
            self.assertEqual(completed['policies']['primary']['gate'], 'passed')
            self.assertEqual(completed['policies']['shadow']['gate'], 'passed')
            with self.assertRaises(FileExistsError):
                evaluator.execute(self.plan, self.manifest, self.tools, ledger, provider.env(), report())
            self.assertEqual(len(provider.requests), 25)
            self.assertEqual(provider.errors, [])
            self.assertEqual(len(list(ledger.glob('*/reservation.json'))), 25)
            self.assertNotIn('test-only-key', (ledger / 'report.json').read_text())

    def test_26_case_plan_rejected_before_any_allowance_claim(self):
        ledger = self.ledger('oversized')
        with self.assertRaises(ValueError):
            evaluator.execute(self.plan + [self.plan[0]], self.manifest, self.tools, ledger, {}, report())
        self.assertFalse(ledger.exists())

    def test_tampered_last_case_rejected_before_live_work(self):
        case = self.manifest['cases'][-1]
        directory = self.prepared / case['group'] / case['case']
        for filename in [f'{case["job"]["id"]}.request.json', 'http-request.json']:
            path = directory / filename
            original = path.read_bytes()
            try:
                path.write_bytes(original + b' ')
                with self.assertRaises(ValueError):
                    evaluator.preflight(self.prepared, self.manifest, self.tools)
            finally:
                path.write_bytes(original)

    def test_interrupt_after_durable_reservation_never_retries(self):
        ledger = self.ledger('interrupted')
        with patch('evaluate_atomic_perspective.subprocess.run', side_effect=KeyboardInterrupt):
            with self.assertRaises(KeyboardInterrupt):
                evaluator.execute(self.plan, self.manifest, self.tools, ledger, {}, report())
        self.assertTrue((ledger / '00/reservation.json').exists())
        retained = json.loads((ledger / 'report.json').read_text())
        self.assertEqual(retained['request_reservations'], 1)
        self.assertEqual(retained['status'], 'interrupted_no_resume')
        with self.assertRaises(FileExistsError):
            evaluator.execute(self.plan, self.manifest, self.tools, ledger, {}, report())

    def test_worker_replacement_is_rejected_or_isolated_from_execution(self):
        tools = {name: dict(value) for name, value in self.tools.items()}
        source = self.root / 'mutable-worker'
        shutil.copyfile(tools['atomic_review_once']['path'], source)
        tools['atomic_review_once']['path'] = str(source)
        source.write_bytes(b'changed after preflight')
        with self.assertRaises(ValueError):
            evaluator.execute(self.plan, self.manifest, tools, self.ledger('changed-worker'), {}, report())
        shutil.copyfile(self.tools['atomic_review_once']['path'], source)
        captured = []
        original_run = subprocess.run

        def replaced_after_copy(command, **kwargs):
            # A concurrent build can replace the original Cargo artifact after the copy.
            source.write_bytes(b'new build bytes')
            captured.append(Path(command[0]))
            return original_run(command, **kwargs)

        with MockProvider(self.manifest, 'outage') as provider:
            ledger = self.ledger('pinned-worker')
            with patch('evaluate_atomic_perspective.subprocess.run', side_effect=replaced_after_copy):
                outcome = evaluator.execute(self.plan, self.manifest, tools, ledger, provider.env(), report())
            self.assertEqual(outcome['request_reservations'], 1)
            self.assertEqual(len(provider.requests), 1)
            self.assertEqual(captured, [ledger / 'atomic_review_once'])
            self.assertEqual(evaluator.sha(captured[0].read_bytes()), tools['atomic_review_once']['sha256'])

    def test_outage_and_model_mismatch_stop_after_one_attempt(self):
        for mode in ['outage', 'wrong_model']:
            with MockProvider(self.manifest, mode) as provider:
                ledger = self.ledger(mode)
                result = evaluator.execute(self.plan, self.manifest, self.tools, ledger, provider.env(), report())
                self.assertEqual(result['status'], 'stopped_unavailable')
                self.assertEqual(result['request_reservations'], 1)
                self.assertEqual(len(provider.requests), 1)
                self.assertEqual(result['policies']['primary']['unavailable'], 1)
                self.assertEqual(result['policies']['primary']['unattempted'], 24)
                self.assertEqual(result['policies']['primary']['gate'], 'failed')


if __name__ == '__main__':
    unittest.main()
