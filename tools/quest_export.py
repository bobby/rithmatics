"""Inspect actual APK declarations for the SDK-free Quest debug experiment."""
import re
import zipfile


def blocks(tree, tag):
    lines = tree.splitlines()
    for index, line in enumerate(lines):
        match = re.match(r'(\s*)E: ' + re.escape(tag) + r'\b', line)
        if match:
            depth = len(match[1])
            end = index + 1
            while end < len(lines):
                following = re.match(r'(\s*)E:', lines[end])
                if following and len(following[1]) <= depth:
                    break
                end += 1
            yield '\n'.join(lines[index:end])


def attribute(block, name):
    block = root_attributes(block)
    match = re.search(r'A: android:' + name + r'(?:\([^)]*\))?="([^"]+)"', block)
    return match[1] if match else None


def root_attributes(block):
    lines = block.splitlines()
    end = next((index for index in range(1, len(lines)) if re.match(r'\s*E:', lines[index])), len(lines))
    return '\n'.join(lines[:end]).replace('http://schemas.android.com/apk/res/android:', 'android:')


def true_attribute(block, name):
    return bool(re.search(r'A: android:' + name + r'(?:\([^)]*\))?=(?:true|\(type 0x12\)0xffffffff)(?:\s|$)', root_attributes(block)))


def children(block, tag):
    depths = [len(match[1]) for line in block.splitlines()[1:] if (match := re.match(r'(\s*)E:', line))]
    if not depths:
        return []
    depth = min(depths)
    return [node for node in blocks(block, tag) if len(re.match(r'\s*', node)[0]) == depth]


def verify_package(apk, tree):
    roots = list(blocks(tree, 'manifest'))
    if len(roots) != 1:
        raise ValueError('Expected one manifest root')
    hands = [block for block in children(roots[0], 'uses-feature') if attribute(block, 'name') == 'oculus.software.handtracking']
    if len(hands) != 1 or not true_attribute(hands[0], 'required'):
        raise ValueError('Missing required Quest hand feature')
    applications = children(roots[0], 'application')
    if len(applications) != 1:
        raise ValueError('Expected one manifest application')
    metadata = children(applications[0], 'meta-data')
    for name, value in {'com.oculus.supportedDevices': 'quest3|quest3s', 'com.oculus.handtracking.frequency': 'HIGH', 'com.oculus.handtracking.version': 'V2.0'}.items():
        matches = [block for block in metadata if attribute(block, 'name') == name]
        if len(matches) != 1 or attribute(matches[0], 'value') != value:
            raise ValueError('Missing or wrong Quest metadata: ' + name)
    launchers = [block for block in children(applications[0], 'activity-alias') if (attribute(block, 'name') or '').endswith('.GodotAppLauncher')]
    if len(launchers) != 1 or not true_attribute(launchers[0], 'exported'):
        raise ValueError('Missing exported Quest launcher')
    filters = children(launchers[0], 'intent-filter')
    categories = ['com.oculus.intent.category.VR', 'org.khronos.openxr.intent.category.IMMERSIVE_HMD', 'android.intent.category.LAUNCHER']
    if not any(set(categories).issubset({attribute(node, 'name') for node in children(block, 'category')})
               and 'android.intent.action.MAIN' in {attribute(node, 'name') for node in children(block, 'action')} for block in filters):
        raise ValueError('Quest VR categories are not on the exported launcher')
    with zipfile.ZipFile(apk) as archive:
        if any('quest_manifest/' in name for name in archive.namelist()):
            raise ValueError('Editor-only Quest hook unexpectedly exported')
        if any('godotopenxrvendors' in name for name in archive.namelist()):
            raise ValueError('Unexpected vendor addon/native plugin in SDK-free experiment')
    return {'required_hand_feature': True, 'quest_metadata': True, 'exported_vr_launcher': True, 'vendor_addon_absent': True, 'editor_hook_absent': True}
