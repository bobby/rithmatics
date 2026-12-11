"""Regression checks for executable replacement during a long database probe."""
from pathlib import Path
import shutil
import tempfile
import unittest
from unittest.mock import patch

from run import digest, pin_artifact, run


class PinningTests(unittest.TestCase):
    def test_cargo_output_replacement_cannot_change_pinned_executable(self):
        with tempfile.TemporaryDirectory() as temporary:
            source, destination = [Path(temporary) / p for p in ("cargo-output", "private-probe")]
            source.write_text("#!/bin/sh\nprintf original")
            source.chmod(0o700)
            executable, expected = pin_artifact(source, destination, 0o500)
            source.write_text("#!/bin/sh\nprintf replaced")
            self.assertNotEqual(digest(source), expected)
            self.assertEqual(digest(executable), expected)
            self.assertEqual(run([executable]).stdout, "original")

    def test_replacement_during_copy_is_rejected(self):
        with tempfile.TemporaryDirectory() as temporary:
            source, destination = [Path(temporary) / p for p in ("cargo-output", "private-probe")]
            source.write_bytes(b"original")
            copy = shutil.copyfile

            def replace_after_copy(src, dst):
                copy(src, dst)
                src.write_bytes(b"replaced")

            with patch("run.shutil.copyfile", side_effect=replace_after_copy):
                with self.assertRaisesRegex(AssertionError, "artifact changed"):
                    pin_artifact(source, destination, 0o400)


if __name__ == "__main__":
    unittest.main()
