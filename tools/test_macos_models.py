#!/usr/bin/env python3
"""Private app-settings tests; fake secrets, no provider/network activity."""
import json
import os
from pathlib import Path
import tempfile
import unittest
import configure_macos_models as settings

class Tests(unittest.TestCase):
    def test_copy_only_key_with_private_permissions_without_shell_evaluation(self):
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory);source=root/'input.env';target=root/'app/models.json';sentinel=root/'must-not-exist'
            value=f'$(touch {sentinel})'
            source.write_text(f'export SUBQ_API_KEY="{value}"\nAWS_PROFILE=never-copy\nOTHER_PASSWORD=secret\n')
            settings.configure(source,target)
            self.assertEqual(json.loads(target.read_text()),{'SUBQ_API_KEY':value})
            self.assertEqual(target.stat().st_mode & 0o777,0o600)
            self.assertFalse(sentinel.exists())
            with self.assertRaises(ValueError):settings.configure(source,target)
            self.assertEqual(json.loads(target.read_text()),{'SUBQ_API_KEY':value})
    def test_missing_empty_and_duplicate_key_never_publish_configuration(self):
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory);source=root/'input.env';target=root/'models.json'
            for value in ['AWS_PROFILE=other\n','SUBQ_API_KEY=\n','SUBQ_API_KEY=a\nSUBQ_API_KEY=b\n']:
                source.write_text(value)
                with self.assertRaises(ValueError):settings.configure(source,target)
                self.assertFalse(target.exists())

if __name__=='__main__':unittest.main()
