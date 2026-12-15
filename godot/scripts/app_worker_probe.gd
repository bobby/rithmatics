extends RefCounted
## Isolated process/HTTP integration, invoked only by explicit diagnostic entry points.
func snapshot(game: RithmaticsGame) -> Dictionary:
	return JSON.parse_string(game.snapshot_json())

func wait_status(host: Node, game: RithmaticsGame, expected: String) -> Dictionary:
	for _i in range(400):
		var value: Dictionary = JSON.parse_string(game.model_worker_status_json())
		if value.get("state") == expected: return value
		await host.get_tree().create_timer(0.025).timeout
	assert(false, "Managed worker did not reach " + expected)
	return {}

func run(host: Node, manifest_path: String, helper: String) -> void:
	var config: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(manifest_path))
	assert(config.version == 1 and str(config.directory).is_absolute_path())
	assert(DirAccess.dir_exists_absolute(config.directory) and DirAccess.get_files_at(config.directory).is_empty())
	var demo: Variant = load("res://main.tscn").instantiate()
	demo.journal_override = str(config.directory).path_join("history.json")
	host.add_child(demo)
	assert(demo.persistence_ok and demo.training_mode)
	demo.start_packaged_models(helper,config.settings)
	var game: RithmaticsGame = demo.game
	if config.mode in ["configuration_required", "budget_exhausted", "busy"]:
		var status: Dictionary = await wait_status(host, game, config.mode)
		assert(status.state != "ready")
		demo._poll_managed_models()
		assert(demo.models_status.visible and demo.models_reconnect.visible)
		demo.free()
		print("RITHMATICS_APP_WORKER_EXPECTED " + str(config.mode))
		host.get_tree().quit()
		return
	var ready: Dictionary = await wait_status(host, game, "ready")
	var pid: int = ready.pid
	assert(not game.start_model_worker(helper, config.settings).is_empty())
	if config.mode == "orphan":
		print("RITHMATICS_APP_WORKER_OWNED " + str(pid))
		# The runner terminates this owner and verifies worker exit without new calls.
		await host.get_tree().create_timer(30).timeout
		assert(false, "Orphan runner did not terminate owner")
		return
	assert(config.mode == "full")
	demo._poll_managed_models()
	assert(demo.models_toggle.button_pressed and demo.rival_conversation)
	assert(game.prepare_training(5).is_empty())
	var points := PackedVector2Array()
	for i in range(193): points.append(Vector2(0,-0.75) + Vector2.from_angle(TAU*i/192.0)*0.32)
	assert(game.draw_stroke(0,points).is_empty())
	for ticks in [120,120,60]: assert(game.advance(ticks).is_empty())
	assert(game.action("end_turn").is_empty())
	assert(game.advance(120).is_empty())
	assert(game.rival_turn().is_empty())
	assert(game.advance(90).is_empty())
	for _i in range(400):
		assert(game.poll_ai().is_empty())
		if snapshot(game).training.stage == "Resolution": break
		await host.get_tree().create_timer(0.025).timeout
	assert(snapshot(game).training.stage == "Resolution")
	assert(snapshot(game).rival.chalk == 19400)
	assert(game.advance(120).is_empty())
	assert(game.action("concede").is_empty())
	assert(game.action("ask_sera").is_empty())
	for _i in range(400):
		assert(game.poll_ai().is_empty())
		if snapshot(game).pending_ai.is_empty(): break
		await host.get_tree().create_timer(0.025).timeout
	var state := snapshot(game)
	assert(state.pending_ai.is_empty() and state.dialogue_source != null)
	assert(state.dialogue_source.evidence.conversation.intent == "Reflection")
	# A stopped child cannot leave its stale ready file looking connected.
	assert(OS.kill(pid) == OK)
	await wait_status(host,game,"stopped")
	demo._poll_managed_models()
	assert(not demo.models_toggle.button_pressed)
	demo._reconnect_models()
	ready = await wait_status(host,game,"ready")
	pid = ready.pid
	demo.free()
	print("RITHMATICS_APP_WORKER_STOPPED " + str(pid))
	print("RITHMATICS_APP_WORKER_OK")
	host.get_tree().quit()
