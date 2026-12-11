extends SceneTree
## Test-only native adapter probe. The runner supplies its own temporary save.

func _initialize() -> void:
	_run.call_deferred()

func _run() -> void:
	var arguments := OS.get_cmdline_user_args()
	if arguments.size() != 1 or not arguments[0].is_absolute_path() or not FileAccess.file_exists(arguments[0]):
		push_error("Reopen probe requires one existing absolute save path")
		quit(1)
		return
	var game := RithmaticsGame.new()
	root.add_child(game)
	var error := game.open_journal(arguments[0])
	if not error.is_empty():
		push_error("Reopen probe failed: " + error)
		game.free()
		quit(1)
		return
	print("RITHMATICS_REOPEN_OK " + game.snapshot_json())
	game.free()
	quit()
