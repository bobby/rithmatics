#!/usr/bin/env python3
"""Local research harness provenance and proxy isolation regressions."""
import http.server
import hashlib
import os
from pathlib import Path
import tempfile
import threading
import unittest
from unittest.mock import patch
import evaluate_local_tactics as subject


class Tests(unittest.TestCase):
    def test_private_tools_survive_shared_cargo_output_replacement(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            source = root / 'compiled'
            source.write_bytes(b'first executable')
            expected = hashlib.sha256(source.read_bytes()).hexdigest()
            tools = subject.pin_tools({'driver':{'path':str(source), 'sha256':expected}}, root)
            source.write_bytes(b'replaced executable')
            self.assertEqual(Path(tools['driver']['path']).read_bytes(), b'first executable')
            self.assertEqual(tools['driver']['sha256'],expected)

    def test_ambient_proxy_cannot_route_loopback_request(self):
        class Handler(http.server.BaseHTTPRequestHandler):
            def do_GET(self):
                self.send_response(200)
                self.end_headers()
                self.wfile.write(b'local')
            def log_message(self, *args):
                pass
        server = http.server.HTTPServer(('127.0.0.1', 0), Handler)
        thread = threading.Thread(target=server.serve_forever)
        thread.start()
        try:
            with patch.dict(os.environ, {'HTTP_PROXY': 'http://127.0.0.1:1', 'http_proxy': 'http://127.0.0.1:1', 'NO_PROXY': '', 'no_proxy': ''}):
                with subject.local_opener().open(f'http://127.0.0.1:{server.server_port}/', timeout=2) as response:
                    self.assertEqual(response.read(), b'local')
        finally:
            server.shutdown()
            thread.join()
            server.server_close()

    def test_preflight_builds_all_three_examples_locked_offline_before_hashing(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            binaries = root / 'target/test-host/debug/examples'
            binaries.mkdir(parents=True)
            for name in ['tactic_choice_eval', 'request_fixture', 'validate_choice']:
                (binaries / name).write_bytes(name.encode())
            with patch.object(subject, 'ROOT', root), patch.object(subject, 'run', side_effect=lambda *args: 'host: test-host\n' if args[0] == 'rustc' else '') as build:
                evidence = subject.prepare_tools()
                command = build.call_args.args
                self.assertEqual(command[:4], ('cargo', 'build', '--offline', '--locked'))
                for name in evidence:
                    self.assertIn(name, command)
                    self.assertEqual(len(evidence[name]['sha256']), 64)
                    self.assertEqual(Path(evidence[name]['path']).parent, binaries)
                self.assertIn(str(root / 'target'), command)
                self.assertIn('test-host', command)
            with patch.object(subject, 'ROOT', root), patch.object(subject, 'run', side_effect=RuntimeError('build failed')):
                with self.assertRaises(RuntimeError):
                    subject.prepare_tools()


if __name__ == '__main__':
    unittest.main()
