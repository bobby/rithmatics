"""Offline boundary checks; no model or provider is used."""
import contextlib
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import evaluate_local_boolean_review as diagnostic


class DiagnosticTests(unittest.TestCase):
    def test_default_is_offline_and_labels_stay_outside_requests(self):
        with tempfile.TemporaryDirectory() as temporary:
            output = Path(temporary) / "prepared"
            with patch("sys.argv", ["diagnostic", "--output", str(output)]), patch(
                    "urllib.request.OpenerDirector.open", side_effect=AssertionError("network forbidden")), contextlib.redirect_stdout(io.StringIO()):
                diagnostic.main()
            report = json.loads((output / "report.json").read_text())
            self.assertEqual(report["generation_requests_reserved"], 0)
            self.assertEqual(report["status"], "offline_prepared")
            self.assertEqual(len(report["cases"]), 9)
            original = json.loads(diagnostic.CORPUS.read_text())
            for prepared, prior in zip(report["cases"], original["cases"]):
                body = prepared["request"]
                self.assertNotIn("expected_supported", diagnostic.compact(body).decode())
                self.assertEqual(body["messages"][1], prior["request"]["messages"][1])
            with patch("sys.argv", ["diagnostic", "--output", str(output)]):
                with self.assertRaises(FileExistsError):
                    diagnostic.main()

    def test_endpoint_cannot_be_remote_credentialed_or_redirected(self):
        self.assertEqual(diagnostic.local_origin("http://127.0.0.1:8087/"), "http://127.0.0.1:8087")
        for url in ("https://example.com", "http://localhost:8087", "http://127.0.0.1",
                    "http://127.0.0.1:8087/path", "http://key@127.0.0.1:8087", "http://127.0.0.1:8087?q=1"):
            with self.assertRaises(ValueError):
                diagnostic.local_origin(url)
        with self.assertRaises(ValueError):
            diagnostic.NoRedirect().redirect_request(None, None, 301, "redirect", {}, "https://example.com")

    def test_null_output_stops_with_terminal_report_after_one_call(self):
        self.check_invalid_output(None, "Invalid local message")
        self.check_invalid_output("null", "Invalid boolean review")

    def check_invalid_output(self, content, expected_error):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            model, receipt, output = root / "model.gguf", root / "receipt.json", root / "run"
            model.write_bytes(b"synthetic test weights, never loaded")
            receipt.write_text(json.dumps({"sha256":diagnostic.sha(model)}))
            models = {"data":[{"id":"rithmatics-bonsai25-27b"}]}
            invalid = {"model":"rithmatics-bonsai25-27b", "choices":[{
                "finish_reason":"stop", "message":{"content":content}}]}
            with patch("sys.argv", ["diagnostic", "--output", str(output), "--run-local", "--model-path", str(model)]), patch.object(
                    diagnostic, "MODEL_RECEIPT", receipt), patch("urllib.request.build_opener") as builder:
                opener = builder.return_value
                opener.open.side_effect = [io.BytesIO(json.dumps(value).encode()) for value in (models, invalid)]
                with self.assertRaisesRegex(ValueError, expected_error):
                    diagnostic.main()
                self.assertEqual(opener.open.call_count, 2)  # Model metadata plus one generation.
            report = json.loads((output / "report.json").read_text())
            self.assertEqual(report["status"], "stopped_unavailable")
            self.assertEqual(report["generation_requests_reserved"], 1)
            self.assertIn(expected_error, report["error"])
            self.assertTrue(all("supported" not in case for case in report["cases"]))


if __name__ == "__main__":
    unittest.main()
