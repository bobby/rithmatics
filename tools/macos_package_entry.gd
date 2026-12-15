extends Node
## Staged only in the local package; exported templates disable the editor's --script option.

var worker_probe: RefCounted
func _ready() -> void:
	var probes: Array[String] = []
	for argument in OS.get_cmdline_user_args():
		if argument.begins_with("--package-info") or argument.begins_with("--package-reopen") or argument.begins_with("--package-worker-probe"):
			probes.append(argument)
	if probes.size() > 1:
		_fail("Specify one package diagnostic")
		return
	if probes.is_empty():
		var demo: Variant = load("res://main.tscn").instantiate()
		add_child(demo)
		var helper := OS.get_executable_path().get_base_dir().get_base_dir().path_join("Helpers/rithmatics-ai-worker")
		demo.start_packaged_models(helper, OS.get_user_data_dir().path_join("models.json"))
		return
	var argument := probes[0]
	if argument.begins_with("--package-info="):
		var path := argument.trim_prefix("--package-info=")
		if not path.is_absolute_path() or FileAccess.file_exists(path):
			_fail("Package info requires a fresh absolute output file")
			return
		var info := {"project_name": ProjectSettings.get_setting("application/config/name"), "user_data_dir": OS.get_user_data_dir(),
			"debug_runtime": OS.is_debug_build(), "editor": OS.has_feature("editor"), "arm64": OS.has_feature("arm64"),
			"resources": _resources("res://"), "build_info": JSON.parse_string(FileAccess.get_file_as_string("res://build_info.json")), "godot_license": Engine.get_license_text(),
			"copyright_info": Engine.get_copyright_info(), "license_texts": Engine.get_license_info()}
		var output := FileAccess.open(path, FileAccess.WRITE)
		if output == null:
			_fail("Cannot write package diagnostic")
			return
		output.store_string(JSON.stringify(info))
		output.close()
		print("RITHMATICS_PACKAGE_INFO_OK")
		get_tree().quit()
	elif argument.begins_with("--package-worker-probe="):
		var path := argument.trim_prefix("--package-worker-probe=")
		if not path.is_absolute_path() or not FileAccess.file_exists(path):
			_fail("Worker probe requires an existing absolute manifest")
			return
		worker_probe = preload("res://scripts/app_worker_probe.gd").new()
		worker_probe.run(self,path,OS.get_executable_path().get_base_dir().get_base_dir().path_join("Helpers/rithmatics-ai-worker"))
	elif argument.begins_with("--package-reopen="):
		var path := argument.trim_prefix("--package-reopen=")
		if not path.is_absolute_path() or not FileAccess.file_exists(path):
			_fail("Package reopen requires an existing absolute save")
			return
		var game := RithmaticsGame.new()
		add_child(game)
		var error := game.open_journal(path)
		if not error.is_empty():
			game.free()
			_fail("Package reopen failed: " + error)
			return
		print("RITHMATICS_REOPEN_OK " + game.snapshot_json())
		game.free()
		get_tree().quit()
	else:
		_fail("Incomplete package diagnostic argument")

func _resources(path: String) -> Array[String]:
	var names: Array[String] = []
	var directory := DirAccess.open(path)
	if directory == null:
		return names
	directory.include_hidden = true
	for file in directory.get_files():
		names.append(path.path_join(file))
	for child in directory.get_directories():
		names.append_array(_resources(path.path_join(child)))
	names.sort()
	return names

func _fail(message: String) -> void:
	push_error(message)
	get_tree().quit(1)
