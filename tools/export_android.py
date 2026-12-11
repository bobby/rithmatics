#!/usr/bin/env python3
"""Build a local debug APK using existing SDK/templates; does not acquire templates/plugins or deploy. Gradle exports may fetch pinned build dependencies."""
import argparse
import hashlib
import json
import os
import re
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import zipfile

ROOT = Path(__file__).resolve().parent.parent
DEBUG_TEMPLATE_SHA256 = '59e0073f0fa59f552684a861d8f4266b0b34b488a140d6657eac7dd70d1a0a0d'
PRESETS = ['Android ARM64 laboratory', 'Generic OpenXR ARM64 experimental', 'Android XR ARM64 experimental', 'Quest OpenXR ARM64 experimental']


def elf_load_alignment(header):
    """Require AArch64 ELF64 with 16 KiB-compatible PT_LOAD segments."""
    if len(header) < 64 or header[:6] != b'\x7fELF\x02\x01' or struct.unpack_from('<H', header, 18)[0] != 183:
        raise ValueError('Expected little-endian AArch64 ELF64')
    offset = struct.unpack_from('<Q', header, 32)[0]
    size, count = struct.unpack_from('<HH', header, 54)
    if size < 56 or count == 0 or offset + size * count > len(header):
        raise ValueError('Missing or oversized ELF program headers')
    loads = []
    for index in range(count):
        entry = offset + size * index
        if struct.unpack_from('<I', header, entry)[0] != 1:
            continue
        file_offset, address = struct.unpack_from('<QQ', header, entry + 8)
        alignment = struct.unpack_from('<Q', header, entry + 48)[0]
        if alignment < 16384 or alignment & (alignment - 1) or file_offset % 16384 != address % 16384:
            raise ValueError('ELF LOAD segment is not 16 KiB-compatible')
        loads.append(alignment)
    if not loads:
        raise ValueError('ELF has no loadable segments')
    return loads


def inspect_apk(path, extension):
    with zipfile.ZipFile(path) as archive:
        names = archive.namelist()
        if len(names) != len(set(names)):
            raise ValueError('Duplicate APK entries')
        libraries = [name for name in names if name.startswith('lib/') and name.endswith('.so')]
        expected = 'lib/arm64-v8a/libengine_adapter.so'
        if expected not in libraries or 'AndroidManifest.xml' not in names or 'classes.dex' not in names:
            raise ValueError('Missing extension, manifest or Android entry point')
        native = []
        for name in libraries:
            if not name.startswith('lib/arm64-v8a/'):
                raise ValueError('Unexpected ABI in ARM64-only APK')
            with archive.open(name) as stream:
                alignment = elf_load_alignment(stream.read(1_048_576))
            native.append({'file': name, 'load_alignment': alignment})
        with archive.open(expected) as stream:
            digest = hashlib.sha256()
            for chunk in iter(lambda: stream.read(1_048_576), b''):
                digest.update(chunk)
        if digest.hexdigest() != hashlib.sha256(extension.read_bytes()).hexdigest():
            raise ValueError('Packaged extension differs from the just-built library')
        if any(any(part.startswith('.env') for part in name.split('/')) or name.endswith(('.keystore', '.key', '.dylib', '.dll')) for name in names):
            raise ValueError('Private or foreign native build artifact in APK')
    return native


def execute(command, log, env=None, timeout=300):
    result = subprocess.run(command, cwd=ROOT, env=env, text=True, stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT, timeout=timeout)
    log.write_text(result.stdout)
    if result.returncode or re.search(r'(?:SCRIPT ERROR|ERROR):', result.stdout):
        raise RuntimeError(f'Command failed; inspect {log}')
    return result.stdout


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--godot', default='godot')
    parser.add_argument('--template', type=Path, required=True, help='existing matching android_debug.apk')
    parser.add_argument('--output', type=Path, required=True, help='fresh directory; partial output retained on error')
    parser.add_argument('--xr', action='store_true', help='generic OpenXR experiment, not verified Quest/Android XR support')
    parser.add_argument('--androidxr', action='store_true', help='vendor-specific Android XR Gradle package; not hardware verified')
    parser.add_argument('--quest', action='store_true', help='Quest manifest experiment with Godot OpenXR; no Meta SDK; not hardware verified')
    parser.add_argument('--vendors-addon', type=Path, help='existing pinned OpenXR Vendors5.2.1 addon zip')
    parser.add_argument('--android-source', type=Path, help='existing matching pinned Godot Android source zip')
    parser.add_argument('--gradle-cache', type=Path, help='optional existing dedicated Gradle cache; default is isolated in output')
    parser.add_argument('--debug-keystore', type=Path, help='existing Android debug keystore outside the source project; standard android alias/password')
    args = parser.parse_args()
    if sum([args.xr, args.androidxr, args.quest]) > 1:
        parser.error('Choose one of --xr, --androidxr or --quest')
    if args.androidxr and (not args.vendors_addon or not args.android_source):
        parser.error('--androidxr needs --vendors-addon and --android-source')
    gradle = args.androidxr or args.quest
    if args.quest and not args.android_source:
        parser.error('--quest needs --android-source')
    preset_index = 3 if args.quest else 2 if args.androidxr else int(args.xr)
    template = args.template.resolve(strict=True)
    if hashlib.sha256(template.read_bytes()).hexdigest() != DEBUG_TEMPLATE_SHA256:
        parser.error('Expected the pinned official Godot4.7.2 android_debug.apk')
    sdk_value = os.environ.get('ANDROID_HOME')
    ndk_value = os.environ.get('ANDROID_NDK_HOME')
    java_value = os.environ.get('JAVA_HOME')
    if not all([sdk_value, ndk_value, java_value]):
        parser.error('Set ANDROID_HOME, ANDROID_NDK_HOME and JAVA_HOME to existing tools; also configure Godot SDK/Java editor settings')
    sdk, ndk, java = (Path(value).resolve(strict=True) for value in [sdk_value, ndk_value, java_value])
    build_tools = sdk / 'build-tools' / '35.0.0'
    for path in [build_tools/'aapt2', build_tools/'apksigner', build_tools/'zipalign', java/'bin/keytool', ndk/'source.properties']:
        if not path.is_file():
            parser.error(f'Missing pinned tool: {path}')
    if gradle and not (sdk/'build-tools/36.1.0/aapt2').is_file():
        parser.error('Gradle export requires installed build-tools36.1.0')
    version = subprocess.check_output([args.godot, '--version'], text=True).strip()
    if not version.startswith('4.7.2.stable.'):
        parser.error('This export path pins Godot4.7.2 stable')
    output = args.output.resolve()
    if ROOT in output.parents and ROOT/'build' not in output.parents:
        parser.error('Inside the repository, output must be a fresh directory under build/')
    output.mkdir(parents=True, exist_ok=False)
    environment = {key:value for key,value in os.environ.items()
                   if not key.startswith(('TYPESAFE_', 'RITHMATICS_LLM_', 'RITHMATICS_REVIEW_')) and key != 'JEV_API_KEY'}
    execute([sys.executable, str(ROOT/'tools/build.py')], output/'native-build.log', environment)
    execute([sys.executable, str(ROOT/'tools/build.py'), '--android', '--release'], output/'android-build.log', environment)
    project = output/'project'
    shutil.copytree(ROOT/'godot', project, ignore=shutil.ignore_patterns('.godot', 'bin', 'android', 'export_credentials.cfg', '.env*', '*.keystore', '*.key'))
    host_name = {'darwin':'libengine_adapter.dylib', 'linux':'libengine_adapter.so', 'win32':'engine_adapter.dll'}[sys.platform]
    (project/'bin').mkdir()
    shutil.copy2(ROOT/'godot/bin'/host_name, project/'bin'/host_name)
    extension = ROOT/'godot/bin/android/arm64-v8a/libengine_adapter.so'
    target = project/'bin/android/arm64-v8a'
    target.mkdir(parents=True)
    shutil.copy2(extension, target/extension.name)
    vendor = None
    if args.androidxr:
        import android_xr_export
        vendor = android_xr_export.stage(project, args.vendors_addon.resolve(strict=True), args.android_source.resolve(strict=True), ROOT/'docs/third_party/godot-openxr-vendors-LICENSE', java)
    if args.quest:
        import android_xr_export
        android_xr_export.stage_source(project, args.android_source.resolve(strict=True), java)
    if gradle:
        environment['GRADLE_USER_HOME'] = str(args.gradle_cache.resolve() if args.gradle_cache else output/'gradle-home')
    # Register before first import, as in tools/build.py; avoid gdext discovery-order crash.
    (project/'.godot').mkdir()
    (project/'.godot/extension_list.cfg').write_text('res://rithmatics.gdextension\n' + ('res://addons/godotopenxrvendors/plugin.gdextension\n' if args.androidxr else ''))
    presets = project/'export_presets.cfg'
    text = presets.read_text()
    if text.count('custom_template/debug=""') != len(PRESETS):
        raise RuntimeError('Unexpected export template configuration')
    presets.write_text(text.replace('custom_template/debug=""', 'custom_template/debug='+json.dumps(str(template))))
    if args.debug_keystore:
        key = args.debug_keystore.resolve(strict=True)
        if not key.is_file() or ROOT/'godot' in key.parents:
            raise ValueError('Existing debug key must be a file outside the Godot source project')
    else:
        key = output/'local-debug.keystore'
        execute([str(java/'bin/keytool'), '-genkeypair', '-keystore', str(key), '-storepass', 'android',
                 '-alias', 'androiddebugkey', '-keypass', 'android', '-dname', 'CN=Rithmatics local debug,O=Development,C=US',
                 '-keyalg', 'RSA', '-validity', '3650'], output/'debug-key.log', environment)
        key.chmod(0o600)
    environment.update(GODOT_ANDROID_KEYSTORE_DEBUG_PATH=str(key), GODOT_ANDROID_KEYSTORE_DEBUG_USER='androiddebugkey',
                       GODOT_ANDROID_KEYSTORE_DEBUG_PASSWORD='android')
    execute([args.godot, '--headless', '--path', str(project), '--editor', '--import', '--quit'], output/'import.log', environment)
    apk = output/'rithmatics.apk'
    execute([args.godot, '--headless', '--path', str(project), '--export-debug', PRESETS[preset_index], str(apk)], output/'export.log', environment, timeout=900 if gradle else 300)
    native = inspect_apk(apk, extension)
    execute([str(build_tools/'apksigner'), 'verify', '--verbose', str(apk)], output/'signature.log', environment)
    execute([str(build_tools/'zipalign'), '-c', '-P', '16', '-v', '4', str(apk)], output/'alignment.log', environment)
    badging = execute([str(build_tools/'aapt2'), 'dump', 'badging', str(apk)], output/'manifest.log', environment)
    expected_package = ['org.rithmatics.laboratory','org.rithmatics.openxrlab','org.rithmatics.androidxrlab','org.rithmatics.questlab'][preset_index]
    if f"package: name='{expected_package}'" not in badging:
        raise RuntimeError('Unexpected APK package identity')
    sdk_versions = {}
    for field in ['minSdkVersion', 'targetSdkVersion']:
        match = re.search(field+r":'(\d+)'", badging)
        if not match:
            raise RuntimeError('Missing APK SDK version')
        sdk_versions[field] = int(match.group(1))
    if args.androidxr and sdk_versions != {'minSdkVersion':34,'targetSdkVersion':36}:
        raise RuntimeError('Android XR requires minSDK34/targetSDK36')
    permissions = re.findall(r"uses-permission[^:]*: name='([^']+)'", badging)
    if args.androidxr and set(permissions) != {'android.permission.HAND_TRACKING','org.khronos.openxr.permission.OPENXR','org.khronos.openxr.permission.OPENXR_SYSTEM'}:
        raise RuntimeError('Unexpected Android XR permissions; only hands and OpenXR broker access are allowed')
    forbidden = ['android.permission.'+name for name in ['INTERNET', 'CAMERA', 'ACCESS_FINE_LOCATION', 'ACCESS_COARSE_LOCATION', 'READ_EXTERNAL_STORAGE', 'WRITE_EXTERNAL_STORAGE']]
    if any(name in badging for name in forbidden):
        raise RuntimeError('Unexpected sensitive permission; inspect manifest.log')
    quest_checks = None
    if args.quest:
        if sdk_versions != {'minSdkVersion':32,'targetSdkVersion':34}:
            raise RuntimeError('Quest experiment requires minSDK32/targetSDK34')
        if set(permissions) != {'com.oculus.permission.HAND_TRACKING','org.khronos.openxr.permission.OPENXR','org.khronos.openxr.permission.OPENXR_SYSTEM'}:
            raise RuntimeError('Unexpected Quest permissions')
        import quest_export
        manifest = execute([str(build_tools/'aapt2'),'dump','xmltree',str(apk),'--file','AndroidManifest.xml'], output/'manifest-tree.log', environment)
        quest_checks = quest_export.verify_package(apk, manifest)
    vendor_checks = None
    if args.androidxr:
        manifest = execute([str(build_tools/'aapt2'),'dump','xmltree',str(apk),'--file','AndroidManifest.xml'], output/'manifest-tree.log', environment)
        vendor_checks = android_xr_export.verify_package(apk, vendor['android_native_sha256'], manifest, vendor['staged_files_sha256'])
    report = {'godot':version, 'source_commit':subprocess.check_output(['git','rev-parse','HEAD'], cwd=ROOT, text=True).strip(),
              'source_dirty':bool(subprocess.check_output(['git','status','--porcelain'],cwd=ROOT)),
              'preset':PRESETS[preset_index], 'gradle_template':({'android_source_sha256':android_xr_export.SOURCE_SHA256, 'gradle_distribution_sha256':android_xr_export.GRADLE_SHA256} if gradle else None), 'vendor_plugin':vendor, 'androidxr_checks':vendor_checks, 'quest_checks':quest_checks, 'apk_bytes':apk.stat().st_size, 'apk_sha256':hashlib.sha256(apk.read_bytes()).hexdigest(),
              'template_sha256':hashlib.sha256(template.read_bytes()).hexdigest(), 'native_profile':'release in debug APK', 'debug_key_reused':bool(args.debug_keystore),
              'package':expected_package, 'sdk_versions':sdk_versions, 'permissions':permissions,
              'java_version':subprocess.run([str(java/'bin/java'),'-version'],text=True,capture_output=True,check=True).stderr.strip(),
              'ndk':(ndk/'source.properties').read_text().strip(),
              'cargo_ndk':subprocess.check_output(['cargo','ndk','--version'],text=True).strip(),
              'verification_build_tools':'35.0.0',
              'native_libraries':native, 'signature_verified':True, 'zipalign_16k_verified':True,
              'device_tests':'unrun; packaging checks do not prove Android or XR runtime support'}
    (output/'report.json').write_text(json.dumps(report,indent=2)+'\n')
    print('RITHMATICS_ANDROID_EXPORT_OK '+str(apk))


if __name__ == '__main__':
    main()
