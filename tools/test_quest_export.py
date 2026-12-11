#!/usr/bin/env python3
"""Quest APK declaration/entry-point regressions; no SDK, device or network."""
from pathlib import Path
import tempfile
import unittest
import zipfile
import quest_export

TREE = '''E: manifest
  E: uses-feature
    A: android:name="oculus.software.handtracking"
    A: android:required(0x0101028e)=(type 0x12)0xffffffff
  E: application
    E: meta-data
      A: android:name="com.oculus.supportedDevices"
      A: android:value="quest3|quest3s"
    E: meta-data
      A: android:name="com.oculus.handtracking.frequency"
      A: android:value="HIGH"
    E: meta-data
      A: android:name="com.oculus.handtracking.version"
      A: android:value="V2.0"
    E: activity-alias
      A: android:name="org.rithmatics.questlab.GodotAppLauncher"
      A: android:exported(0x01010010)=(type 0x12)0xffffffff
      E: intent-filter
        E: action
          A: android:name="android.intent.action.MAIN"
        E: category
          A: android:name="android.intent.category.LAUNCHER"
        E: category
          A: android:name="com.oculus.intent.category.VR"
        E: category
          A: android:name="org.khronos.openxr.intent.category.IMMERSIVE_HMD"
'''


class Tests(unittest.TestCase):
    def test_required_hands_metadata_and_exported_launcher_are_checked(self):
        with tempfile.TemporaryDirectory() as directory:
            apk = Path(directory) / 'fixture.apk'
            with zipfile.ZipFile(apk, 'w') as archive:
                archive.writestr('AndroidManifest.xml', b'ELF/signature checked separately')
            self.assertTrue(quest_export.verify_package(apk, TREE)['exported_vr_launcher'])
            modern = TREE.replace('android:', 'http://schemas.android.com/apk/res/android:').replace('(type 0x12)0xffffffff', 'true')
            self.assertTrue(quest_export.verify_package(apk, modern)['exported_vr_launcher'])
            invalid = [TREE.replace('0xffffffff', '0x0', 1),
                       TREE.replace('quest3|quest3s', 'quest2'),
                       TREE.replace('com.oculus.intent.category.VR', 'wrong.category'),
                       TREE.replace('activity-alias', 'activity'),
                       TREE.replace('android:exported(0x01010010)=(type 0x12)0xffffffff', 'android:exported(0x01010010)=(type 0x12)0x0')]
            for tree in invalid:
                with self.subTest(tree=tree), self.assertRaises(ValueError):
                    quest_export.verify_package(apk, tree)

    def test_categories_on_a_different_activity_cannot_satisfy_launcher(self):
        tree = TREE.replace('      E: intent-filter', '    E: activity\n      A: android:name="HiddenActivity"\n      E: intent-filter')
        with self.assertRaises(ValueError):
            quest_export.verify_package(Path('not-opened.apk'), tree)

    def test_vendor_addon_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            apk = Path(directory) / 'fixture.apk'
            with zipfile.ZipFile(apk, 'w') as archive:
                archive.writestr('lib/arm64-v8a/libgodotopenxrvendors.so', b'not this target')
            with self.assertRaises(ValueError):
                quest_export.verify_package(apk, TREE)

    def test_misplaced_metadata_and_lookalike_categories_are_rejected(self):
        section = TREE[TREE.index('    E: meta-data'):TREE.index('    E: activity-alias')]
        hidden = '    E: activity\n      A: android:name="HiddenActivity"\n' + '\n'.join('  ' + line for line in section.splitlines()) + '\n'
        for tree in [TREE.replace(section, hidden), TREE.replace('com.oculus.intent.category.VR', 'com.oculus.intent.category.VR.debug'),
                     TREE.replace('android.intent.action.MAIN', 'android.intent.action.MAIN.debug')]:
            with self.subTest(tree=tree), self.assertRaises(ValueError):
                quest_export.verify_package(Path('not-opened.apk'), tree)


if __name__ == '__main__':
    unittest.main()
