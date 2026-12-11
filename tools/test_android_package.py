#!/usr/bin/env python3
"""Package regressions: reject wrong ABI, mismatched binaries and unsafe load alignment."""
import importlib.util
from pathlib import Path
import struct
import sys
import tempfile
import unittest
import zipfile

spec = importlib.util.spec_from_file_location('export_android', Path(__file__).with_name('export_android.py'))
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


def elf(machine=183, alignment=16384, address=16384):
    header = bytearray(120)
    header[:6] = b'\x7fELF\x02\x01'
    struct.pack_into('<H', header, 18, machine)
    struct.pack_into('<Q', header, 32, 64)
    struct.pack_into('<HH', header, 54, 56, 1)
    struct.pack_into('<I', header, 64, 1)
    struct.pack_into('<QQ', header, 72, 16384, address)
    struct.pack_into('<Q', header, 112, alignment)
    return bytes(header)


class AndroidPackageTests(unittest.TestCase):
    def test_load_alignment_checks_architecture_page_size_and_congruence(self):
        self.assertEqual(module.elf_load_alignment(elf()), [16384])
        for raw in [elf(machine=62), elf(alignment=4096), elf(alignment=20000), elf(address=16385), elf()[:80], b'not ELF']:
            with self.assertRaises(ValueError):
                module.elf_load_alignment(raw)

    def test_zero_exit_with_export_errors_is_not_a_success(self):
        with tempfile.TemporaryDirectory() as directory:
            log = Path(directory)/'export.log'
            with self.assertRaises(RuntimeError):
                module.execute([sys.executable, '-c', 'print("ERROR: synthetic export failure")'], log)
            self.assertIn('synthetic export failure', log.read_text())

    def test_packaged_extension_must_match_and_exclude_foreign_or_private_files(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            extension = root/'libengine_adapter.so'
            extension.write_bytes(elf())
            required = {'AndroidManifest.xml': b'manifest', 'classes.dex': b'dex',
                        'lib/arm64-v8a/libengine_adapter.so': elf()}
            for name, changes, success in [
                ('valid', {}, True),
                ('wrong-binary', {'lib/arm64-v8a/libengine_adapter.so': elf()+b'changed'}, False),
                ('wrong-abi', {'lib/x86_64/libforeign.so': elf()}, False),
                ('private-env', {'assets/.env.local': b'test-only'}, False),
                ('private-key', {'assets/debug.keystore': b'test-only'}, False),
                ('foreign-native', {'assets/host.dylib': b'test-only'}, False),
            ]:
                apk = root/(name+'.apk')
                with zipfile.ZipFile(apk, 'w') as archive:
                    for entry, value in {**required, **changes}.items():
                        archive.writestr(entry, value)
                if success:
                    self.assertEqual(len(module.inspect_apk(apk, extension)), 1)
                else:
                    with self.assertRaises(ValueError):
                        module.inspect_apk(apk, extension)
            missing = root/'missing.apk'
            with zipfile.ZipFile(missing, 'w') as archive:
                archive.writestr('AndroidManifest.xml', b'manifest')
            with self.assertRaises(ValueError):
                module.inspect_apk(missing, extension)


if __name__ == '__main__':
    unittest.main()
