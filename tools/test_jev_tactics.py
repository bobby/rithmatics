#!/usr/bin/env python3
import importlib.util
from pathlib import Path
import tempfile
import json
import os
import subprocess
import sys
import threading
from http.server import BaseHTTPRequestHandler, HTTPServer
import unittest
from unittest.mock import patch
import io

spec = importlib.util.spec_from_file_location(
    "evaluate_jev_tactics", Path(__file__).with_name("evaluate_jev_tactics.py")
)
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)


class JevTacticsTests(unittest.TestCase):
    def test_budget_is_reserved_before_a_sixth_call(self):
        with tempfile.TemporaryDirectory() as directory:
            report = {"requests_reserved": 0}
            for _ in range(5):
                m.reserve(report, Path(directory))
            with self.assertRaises(ValueError):
                m.reserve(report, Path(directory))
            self.assertEqual(report["requests_reserved"], 5)

    def test_batch_questions_reference_their_own_case_and_endpoints_do_not_redirect_keys(
        self,
    ):
        rows = [
            {
                "case": name,
                "request": {
                    "state": {"observed": name},
                    "questions": {
                        "tactic": {
                            "type": "choice",
                            "instructions": "Choose legal action.",
                            "criteria": {"ProbeWeakArc": "Probe"},
                        }
                    },
                },
            }
            for name in m.CASES
        ]
        batch = m.batch_request(rows, "test-only")
        for name in m.CASES:
            self.assertIn(f'cases["{name}"]', batch["questions"][name]["instructions"])
        m.validate_endpoint("https://api.typesafe.ai/v1/systemone")
        m.validate_endpoint("http://127.0.0.1:8000/v1/systemone")
        for endpoint in [
            "http://api.typesafe.ai/v1/systemone",
            "https://example.com/v1/systemone",
            "https://api.typesafe.ai/v1/systemone?key=test-only",
            "https://user:pass@api.typesafe.ai/v1/systemone",
        ]:
            with self.assertRaises(ValueError):
                m.validate_endpoint(endpoint)

    def test_json_escaped_credentials_are_not_retained(self):
        key = "mock-private-token"
        raw = (
            json.dumps({"model": key})
            .replace(key, "".join("\\u%04x" % ord(char) for char in key))
            .encode()
        )

        class Opener:
            def open(self, *args, **kwargs):
                return io.BytesIO(raw)

        with patch.object(m.urllib.request, "build_opener", return_value=Opener()):
            with self.assertRaisesRegex(ValueError, "echoes credential"):
                m.post(
                    {"questions": {"tactic": {}}},
                    "https://api.typesafe.ai/v1/systemone",
                    key,
                )

    def test_five_request_loopback_run_validates_choices_and_replays_accepted_results(
        self,
    ):
        bodies = []

        class Handler(BaseHTTPRequestHandler):
            def log_message(self, *args):
                pass

            def do_POST(self):
                self.assert_header = (
                    self.headers.get("Authorization") == "Bearer mock-key-for-tests"
                )
                body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
                bodies.append(body)
                answers = {}
                for name, question in body["questions"].items():
                    observed = (
                        body["state"]["observed"]
                        if name == "tactic"
                        else body["state"]["cases"][name]["observed"]
                    )
                    choice = (
                        "PressureBrace"
                        if observed["visible_braces"]
                        else "ProbeWeakArc"
                    )
                    answers[name] = {
                        "type": "choice",
                        "choice": choice,
                        "confidence": 1.0,
                        "probabilities": {
                            k: float(k == choice) for k in question["criteria"]
                        },
                    }
                raw = json.dumps(
                    {
                        "model": "loopback-not-Jev",
                        "answers": answers,
                        "usage": {"input_tokens": 100, "output_tokens": 20},
                    }
                ).encode()
                self.send_response(200 if self.assert_header else 401)
                self.send_header("Content-Type", "application/json")
                self.send_header("Content-Length", str(len(raw)))
                self.end_headers()
                self.wfile.write(raw)

        server = HTTPServer(("127.0.0.1", 0), Handler)
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            with tempfile.TemporaryDirectory() as directory:
                output = Path(directory) / "evaluation"
                env = os.environ.copy()
                env.update(
                    TYPESAFE_API_KEY="mock-key-for-tests", TYPESAFE_PROVIDER_ID="typesafe-test",
                    TYPESAFE_ENDPOINT=f"http://127.0.0.1:{server.server_port}/v1/systemone",
                )
                run = subprocess.run(
                    [
                        sys.executable,
                        str(Path(__file__).with_name("evaluate_jev_tactics.py")),
                        "--live",
                        "--model",
                        "mock-only",
                        "--output",
                        str(output),
                    ],
                    env=env,
                    text=True,
                    capture_output=True,
                    timeout=120,
                )
                self.assertEqual(run.returncode, 0, run.stdout + run.stderr)
                report = json.loads((output / "report.json").read_text())
                self.assertEqual(report["http_provider"], "loopback_mock")
                self.assertEqual(report["requests_reserved"], 5)
                self.assertEqual(
                    [len(body["questions"]) for body in bodies], [1, 1, 1, 1, 4]
                )
                self.assertTrue(all(call["valid"] for call in report["calls"]))
                self.assertTrue(
                    all(row["accepted"]["replay_matches"] for row in report["rows"])
                )
                self.assertNotIn(
                    "mock-key-for-tests", (output / "report.json").read_text()
                )
        finally:
            server.shutdown()
            server.server_close()
            thread.join(timeout=5)


if __name__ == "__main__":
    unittest.main()
