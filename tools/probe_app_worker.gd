extends SceneTree
var probe: RefCounted
func _initialize() -> void:
	_run.call_deferred()
func _run() -> void:
	var arguments := OS.get_cmdline_user_args()
	assert(arguments.size() == 2)
	probe = preload("res://scripts/app_worker_probe.gd").new()
	probe.run(root,arguments[0],arguments[1])
