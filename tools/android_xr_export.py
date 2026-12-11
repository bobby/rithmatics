"""Pinned Gradle source staging and Android XR-only vendor staging; no downloads."""
import hashlib
import json
from pathlib import Path
import platform
import zipfile

ADDON_SHA256 = 'feeac18cae3274b007607ddd032bdf4aaf3f1f60cba13619b7d7e02019dee2f8'
SOURCE_SHA256 = 'a15416b528efb0a19a7d187e4d9f4e5336d0689144b111329fb4bd12c4447ad3'
GRADLE_SHA256 = 'f397b287023acdba1e9f6fc5ea72d22dd63669d59ed4a289a29b1a76eee151c6'
PREFIX = 'asset/addons/godotopenxrvendors/'


def verify(path, expected):
    if hashlib.sha256(path.read_bytes()).hexdigest() != expected:
        raise ValueError('Pinned Android export input hash mismatch: ' + path.name)


def stage(project, addon, source, notice, java):
    verify(addon, ADDON_SHA256)
    verify(source, SOURCE_SHA256)
    host = platform.system()
    architecture = 'arm64' if platform.machine() in ['arm64', 'aarch64'] else 'x86_64'
    host_prefix = {'Darwin': '.bin/macos/template_debug/',
                   'Linux': f'.bin/linux/template_debug/{architecture}/',
                   'Windows': '.bin/windows/template_debug/x86_64/'}[host]
    exact = {'plugin.gdextension', 'plugin.gdextension.uid', 'androidxr/LICENSE', 'khronos/LICENSE',
             '.bin/android/debug/godotopenxr-androidxr-debug.aar',
             '.bin/android/template_debug/arm64/libgodotopenxrvendors.so'}
    selected = {}
    destination = project / 'addons/godotopenxrvendors'
    with zipfile.ZipFile(addon) as archive:
        for member in archive.infolist():
            if member.is_dir() or not member.filename.startswith(PREFIX):
                continue
            relative = member.filename[len(PREFIX):]
            if relative not in exact and not relative.startswith(host_prefix):
                continue
            if '..' in Path(relative).parts or Path(relative).is_absolute():
                raise ValueError('Unsafe addon member')
            data = archive.read(member)
            target = destination / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data)
            selected[relative] = hashlib.sha256(data).hexdigest()
    if not exact.issubset(selected) or not any(name.startswith(host_prefix) for name in selected):
        raise ValueError('Pinned addon missing required files')
    (destination / 'LICENSE').write_bytes(notice.read_bytes())
    selected['LICENSE'] = hashlib.sha256(notice.read_bytes()).hexdigest()
    stage_source(project, source, java)
    aar = destination / '.bin/android/debug/godotopenxr-androidxr-debug.aar'
    with zipfile.ZipFile(aar) as archive:
        android_native_sha256 = hashlib.sha256(archive.read('jni/arm64-v8a/libgodotopenxrvendors.so')).hexdigest()
    return {'version': '5.2.1-stable', 'addon_sha256': ADDON_SHA256, 'android_source_sha256': SOURCE_SHA256,
            'gradle_distribution_sha256': GRADLE_SHA256, 'staged_files_sha256': selected, 'android_native_sha256': android_native_sha256,
            'scope': 'AndroidXR AAR plus host exporter/common ARM64 library; no Meta/Pico/MagicLeap/Lynx AAR or loader staged'}


def stage_source(project, source, java):
    """Shared pinned Godot Gradle template, without any vendor SDK/addon."""
    verify(source, SOURCE_SHA256)
    build = project / 'android/build'
    build.mkdir(parents=True)
    with zipfile.ZipFile(source) as archive:
        for member in archive.infolist():
            if member.is_dir():
                continue
            name = Path(member.filename)
            if name.is_absolute() or '..' in name.parts:
                raise ValueError('Unsafe Android source member')
            target = build / name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(archive.read(member))
    (build / 'gradlew').chmod(0o755)
    # Match Godot4.7.2's custom-template identifier, not a guessed engine string.
    (project / 'android/.build_version').write_text(str(source) + ' [' + hashlib.md5(source.read_bytes()).hexdigest() + ']\n')
    wrapper = build / 'gradle/wrapper/gradle-wrapper.properties'
    wrapper.write_text(wrapper.read_text() + '\ndistributionSha256Sum=' + GRADLE_SHA256 + '\n')
    properties = build / 'gradle.properties'
    java_path = java.as_posix()
    if '\n' in java_path or '\r' in java_path:
        raise ValueError('Invalid Java home path')
    properties.write_text(properties.read_text() + '\nandroid.builder.sdkDownload=false\norg.gradle.java.home=' + java_path + '\n')
    presets = project / 'export_presets.cfg'
    presets.write_text(presets.read_text().replace('gradle_build/android_source_template=""', 'gradle_build/android_source_template=' + json.dumps(str(source))))


def verify_package(apk, expected_native_hash, manifest, notices):
    """Reject a nominal Android XR export without its native plugin/entry metadata."""
    required = ['android.software.xr.api.openxr', 'android.hardware.xr.input.hand_tracking',
                'android.permission.HAND_TRACKING', 'org.godotengine.plugin.v2.GodotOpenXR',
                'org.godotengine.openxr.vendors.GodotOpenXR',
                'android.window.PROPERTY_XR_ACTIVITY_START_MODE', 'XR_ACTIVITY_START_MODE_FULL_SPACE_UNMANAGED']
    if any(name not in manifest for name in required):
        raise ValueError('Missing Android XR manifest feature, permission or plugin entry')
    with zipfile.ZipFile(apk) as archive:
        for relative in ['LICENSE', 'androidxr/LICENSE', 'khronos/LICENSE']:
            name = 'assets/addons/godotopenxrvendors/' + relative
            if name not in archive.namelist() or hashlib.sha256(archive.read(name)).hexdigest() != notices[relative]:
                raise ValueError('Missing or mismatched exported vendor license notice')
        data = archive.read('lib/arm64-v8a/libgodotopenxrvendors.so')
        if hashlib.sha256(data).hexdigest() != expected_native_hash:
            raise ValueError('Packaged Android XR native plugin mismatch')
        dex = [name for name in archive.namelist() if name.startswith('classes') and name.endswith('.dex')]
        if not any(b'Lorg/godotengine/openxr/vendors/GodotOpenXR;' in archive.read(name) for name in dex):
            raise ValueError('Missing Android XR Java plugin class')
    return {'native_plugin_matches': True, 'manifest_plugin_metadata': True, 'hand_tracking_declared': True, 'license_notices_match': True}
