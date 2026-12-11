#!/usr/bin/env python3
"""Vendor staging hashes and Android XR package regression checks; no SDK/network."""
import hashlib
import io
from unittest.mock import patch
from pathlib import Path
import tempfile
import unittest
import zipfile
import android_xr_export as xr


class Tests(unittest.TestCase):
    def test_wrong_input_hash_is_rejected_before_staging(self):
        with tempfile.TemporaryDirectory() as root:
            path = Path(root) / 'wrong.zip'
            path.write_bytes(b'not the pinned addon')
            with self.assertRaises(ValueError):
                xr.verify(path, xr.ADDON_SHA256)

    def test_stage_selects_androidxr_only_and_pins_gradle_without_global_settings(self):
        with tempfile.TemporaryDirectory() as root:
            root = Path(root)
            addon, source = root/'addon.zip', root/'source.zip'
            aar_data = io.BytesIO()
            with zipfile.ZipFile(aar_data, 'w') as aar:
                aar.writestr('jni/arm64-v8a/libgodotopenxrvendors.so', b'androidxr-specific')
            names = {'plugin.gdextension': b'config', 'plugin.gdextension.uid': b'uid',
                'androidxr/LICENSE': b'Apache2', 'khronos/LICENSE': b'Apache2',
                '.bin/android/debug/godotopenxr-androidxr-debug.aar': aar_data.getvalue(),
                '.bin/android/template_debug/arm64/libgodotopenxrvendors.so': b'generic-native',
                '.bin/linux/template_debug/arm64/libgodotopenxrvendors.so': b'host',
                '.bin/android/debug/godotopenxr-meta-debug.aar': b'never-stage',
                '.bin/android/debug/godotopenxr-pico-debug.aar': b'never-stage'}
            with zipfile.ZipFile(addon, 'w') as archive:
                for name, body in names.items(): archive.writestr(xr.PREFIX+name, body)
            with zipfile.ZipFile(source, 'w') as archive:
                archive.writestr('gradlew', b'wrapper')
                archive.writestr('gradle.properties', b'properties')
                archive.writestr('gradle/wrapper/gradle-wrapper.properties', b'distributionUrl=pinned')
            project = root/'project'
            project.mkdir()
            (project/'export_presets.cfg').write_text('gradle_build/android_source_template=""')
            notice = root/'LICENSE'
            notice.write_text('MIT')
            with patch.object(xr, 'ADDON_SHA256', hashlib.sha256(addon.read_bytes()).hexdigest()), patch.object(xr, 'SOURCE_SHA256', hashlib.sha256(source.read_bytes()).hexdigest()), patch.object(xr.platform, 'system', return_value='Linux'), patch.object(xr.platform, 'machine', return_value='aarch64'):
                evidence = xr.stage(project, addon, source, notice, root/'jdk')
            self.assertFalse(any('meta' in name or 'pico' in name for name in evidence['staged_files_sha256']))
            self.assertEqual(evidence['android_native_sha256'], hashlib.sha256(b'androidxr-specific').hexdigest())
            self.assertIn('org.gradle.java.home=', (project/'android/build/gradle.properties').read_text())
            self.assertIn(xr.GRADLE_SHA256, (project/'android/build/gradle/wrapper/gradle-wrapper.properties').read_text())

    def test_native_plugin_and_dex_entry_must_both_match(self):
        with tempfile.TemporaryDirectory() as root:
            apk = Path(root) / 'test.apk'
            native = b'synthetic native identity; ELF checked separately'
            digest = hashlib.sha256(native).hexdigest()
            manifest = '\n'.join(['android.software.xr.api.openxr', 'android.hardware.xr.input.hand_tracking',
                'android.permission.HAND_TRACKING', 'org.godotengine.plugin.v2.GodotOpenXR',
                'org.godotengine.openxr.vendors.GodotOpenXR', 'android.window.PROPERTY_XR_ACTIVITY_START_MODE',
                'XR_ACTIVITY_START_MODE_FULL_SPACE_UNMANAGED'])
            license_data = {'LICENSE':b'MIT', 'androidxr/LICENSE':b'Apache2', 'khronos/LICENSE':b'Apache2'}
            notices = {name:hashlib.sha256(body).hexdigest() for name,body in license_data.items()}
            for body, dex, licenses, valid in [(native, True, True, True), (b'wrong', True, True, False), (native, False, True, False), (native, True, False, False)]:
                with zipfile.ZipFile(apk, 'w') as archive:
                    archive.writestr('lib/arm64-v8a/libgodotopenxrvendors.so', body)
                    if licenses:
                        for name, data in license_data.items(): archive.writestr('assets/addons/godotopenxrvendors/'+name, data)
                    archive.writestr('classes.dex', b'Lorg/godotengine/openxr/vendors/GodotOpenXR;' if dex else b'absent')
                if valid:
                    self.assertTrue(xr.verify_package(apk, digest, manifest, notices)['native_plugin_matches'])
                    with self.assertRaises(ValueError):
                        xr.verify_package(apk, digest, manifest.replace('android.permission.HAND_TRACKING', ''), notices)
                else:
                    with self.assertRaises(ValueError):
                        xr.verify_package(apk, digest, manifest, notices)


if __name__ == '__main__':
    unittest.main()
