@tool
extends EditorExportPlugin
## Manifest-only experiment. Uses Godot's existing OpenXR loader and hand API.

func _get_name() -> String:
	return "RithmaticsQuestManifest"

func _supports_platform(platform: EditorExportPlatform) -> bool:
	return platform is EditorExportPlatformAndroid

func _quest(platform: EditorExportPlatform, debug: bool) -> bool:
	var preset := get_export_preset()
	return debug and _supports_platform(platform) and preset != null and preset.get("package/unique_name") == "org.rithmatics.questlab"

func _get_android_manifest_element_contents(platform: EditorExportPlatform, debug: bool) -> String:
	if not _quest(platform, debug):
		return ""
	return '<uses-feature android:name="oculus.software.handtracking" android:required="true" />'

func _get_android_manifest_application_element_contents(platform: EditorExportPlatform, debug: bool) -> String:
	if not _quest(platform, debug):
		return ""
	return '''<meta-data android:name="com.oculus.supportedDevices" android:value="quest3|quest3s" />
<meta-data android:name="com.oculus.handtracking.frequency" android:value="HIGH" />
<meta-data android:name="com.oculus.handtracking.version" android:value="V2.0" />'''

func _get_android_manifest_activity_element_contents(platform: EditorExportPlatform, debug: bool) -> String:
	if not _quest(platform, debug):
		return ""
	return '''<intent-filter>
<action android:name="android.intent.action.MAIN" />
<category android:name="android.intent.category.DEFAULT" />
<category android:name="android.intent.category.LAUNCHER" />
<category android:name="com.oculus.intent.category.VR" />
<category android:name="org.khronos.openxr.intent.category.IMMERSIVE_HMD" />
</intent-filter>'''
