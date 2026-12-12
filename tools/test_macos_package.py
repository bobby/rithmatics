#!/usr/bin/env python3
"""Portable packaging regressions. No Mac tools, credentials or provider calls."""
import os
from pathlib import Path
import struct
import tempfile
import unittest
from unittest.mock import patch
import export_macos as m

def macho(payload=b'CODE',linkedit=b'SIGN'):
    # One ARM64 64-bit segment containing one file-backed code section.
    command=bytearray(152);struct.pack_into('<II',command,0,0x19,152);command[8:14]=b'__TEXT'
    struct.pack_into('<I',command,64,1);command[72:78]=b'__text';command[88:94]=b'__TEXT'
    struct.pack_into('<Q',command,112,len(payload));struct.pack_into('<I',command,120,184)
    return struct.pack('<IIIIIIII',0xfeedfacf,0x100000c,0,2,1,152,0,0)+command+payload+linkedit

class Tests(unittest.TestCase):
    def test_section_identity_survives_signature_payload_but_detects_code_change(self):
        self.assertEqual(m.macho_sections(macho(linkedit=b'old')),m.macho_sections(macho(linkedit=b'new-signature')))
        self.assertNotEqual(m.macho_sections(macho()),m.macho_sections(macho(payload=b'EVIL')))
    def test_rejects_foreign_and_malformed_native_headers(self):
        wrong=bytearray(macho());struct.pack_into('<I',wrong,4,0x1000007)
        overflow=bytearray(macho());struct.pack_into('<Q',overflow,32+112,2**63)
        command=bytearray(macho());struct.pack_into('<I',command,36,4)
        for data in [b'not native',bytes(wrong),bytes(overflow),bytes(command)]:
            with self.assertRaises(ValueError):m.macho_sections(data)
    def test_stage_copies_only_declared_tracked_resources_and_isolates_profile(self):
        with tempfile.TemporaryDirectory()as directory:
            root=Path(directory);source=root/'godot';source.mkdir();(source/'scripts').mkdir()
            (root/'tools').mkdir();(root/'tools/macos_package_entry.gd').write_text((m.ROOT/'tools/macos_package_entry.gd').read_text())
            for name in m.FIXED:(source/name).write_text('source')
            (source/'project.godot').write_text('[application]\nconfig/name="Rithmatics — Chalk laboratory"\nrun/main_scene="res://main.tscn"\n[editor_plugins]\nenabled=PackedStringArray("private_plugin")\n')
            (source/'scripts/tracked.gd').write_text('extends Node')
            (source/'scripts/untracked.gd').write_text('private fixture, must not ship')
            (source/'.env').write_text('fake secret')
            (source/'export_credentials.cfg').write_text('fake credentials')
            library=root/'lib.dylib';library.write_bytes(b'fixture')
            with patch.object(m,'ROOT',root),patch.object(m,'tracked_scripts',return_value=[Path('scripts/tracked.gd')]):m.stage_project(root/'stage',library)
            stage=root/'stage';self.assertFalse((stage/'scripts/untracked.gd').exists());self.assertFalse((stage/'.env').exists());self.assertFalse((stage/'export_credentials.cfg').exists())
            self.assertIn('config/custom_user_dir_name="Rithmatics Local Demo"',(stage/'project.godot').read_text())
            self.assertIn('package_entry.tscn',(stage/'project.godot').read_text());self.assertNotIn('editor_plugins',(stage/'project.godot').read_text())
            # A separate fixed entry cannot follow a symlink outside the source project.
            (source/'main.tscn').unlink();(source/'main.tscn').symlink_to(source/'.env')
            with patch.object(m,'ROOT',root),patch.object(m,'tracked_scripts',return_value=[Path('scripts/tracked.gd')]):
                with self.assertRaises(ValueError):m.stage_project(root/'unsafe-stage',library)
    def test_build_environment_drops_provider_signing_and_dynamic_linker_overrides(self):
        values={'SUBQ_API_KEY':'fake','GODOT_MACOS_NOTARIZATION_APPLE_ID_PASSWORD':'fake','RITHMATICS_LLM_URL':'fake','DYLD_LIBRARY_PATH':'fake','OPENAI_API_KEY':'fake','GH_TOKEN':'fake','PATH':'/safe/bin'}
        with patch.dict(os.environ,values,clear=True):self.assertEqual(m.clean_environment(),{'PATH':'/safe/bin'})

if __name__=='__main__':unittest.main()
