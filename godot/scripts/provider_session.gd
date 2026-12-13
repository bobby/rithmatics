extends RefCounted
## Synthetic desktop integration driver. The host keeps its normal wall-clock loop.
var save := ""
var root := ""
var phase := 0
var stage := 0
var started := 0
var stage_started := 0
var finish_strokes := 0
var previous_due := 0
var completed_turns := 0
var assessment := false

func configure(arguments: PackedStringArray) -> String:
	if arguments.size() != 2 or arguments.count("--rival-conversation") != 1:
		return "Provider session requires only --rival-conversation and --provider-session=ABSOLUTE_CONFIG."
	var path := ""
	for argument in arguments:
		if argument.begins_with("--provider-session="): path = argument.trim_prefix("--provider-session=")
	if not path.is_absolute_path() or not FileAccess.file_exists(path): return "Missing absolute provider-session config."
	var config = JSON.parse_string(FileAccess.get_file_as_string(path))
	if not config is Dictionary or config.get("version") != 1: return "Invalid provider-session config."
	if config.has("assessment") and not config.assessment is bool: return "Invalid assessment selection."
	assessment = config.get("assessment", false)
	phase = int(config.get("phase", 0))
	root = path.get_base_dir()
	save = root.path_join("history.json")
	if phase == 1:
		if FileAccess.file_exists(save) or DirAccess.dir_exists_absolute(root.path_join("history.ai")):
			return "Initial provider session refuses existing history or spool."
	elif phase == 2:
		if not FileAccess.file_exists(save) or not FileAccess.file_exists(root.path_join("phase1.json")):
			return "Restart requires the completed first phase."
	else: return "Provider session phase must be 1 or 2."
	return ""

func start(host) -> void:
	# Ignore desktop input/focus changes for this explicitly synthetic session.
	_disable_controls(host.ui_panel)
	started = Time.get_ticks_msec()
	stage_started = started
	if phase == 2:
		_record(host, "restored")
		stage = 7

func _disable_controls(node: Node) -> void:
	if node is Control:
		node.mouse_filter = Control.MOUSE_FILTER_IGNORE
		node.focus_mode = Control.FOCUS_NONE
	for child in node.get_children(): _disable_controls(child)

func _record(host, name: String) -> void:
	var ordinary := ProjectSettings.globalize_path("user://demo-history-v2.json")
	var receipt := {"snapshot": JSON.parse_string(host.game.snapshot_json()), "elapsed_ms": Time.get_ticks_msec() - started,
		"stage": name, "dialogue_display": host.dialogue.text, "source_display": host.dialogue_rule.text,
		"ordinary_save_sha256": FileAccess.get_sha256(ordinary) if FileAccess.file_exists(ordinary) else null}
	var file := FileAccess.open(root.path_join(name + ".pending"), FileAccess.WRITE)
	assert(file != null)
	file.store_string(JSON.stringify(receipt))
	file.close()
	assert(DirAccess.rename_absolute(root.path_join(name + ".pending"), root.path_join(name + ".json")) == OK)
	print("RITHMATICS_PROVIDER_STAGE " + name)

func _move(next: int) -> void:
	stage = next
	stage_started = Time.get_ticks_msec()

func _draw(host, tool: int, points: PackedVector2Array) -> void:
	assert(host.game.draw_stroke(tool, points).is_empty())
	host._refresh()

func _circle(host) -> void:
	var points := PackedVector2Array()
	for i in range(193):
		var angle := TAU * i / 192.0
		points.append(Vector2(cos(angle), sin(angle)) * 0.32 + Vector2(0, -0.75))
	_draw(host, 0, points)

func _ask(host, intent: String, paused: bool) -> void:
	host.talk.pressed.emit()
	assert(host.dialogue_pending and host.state.pending_ai.size() == 1)
	var job: Dictionary = host.state.pending_ai[0]
	assert(job.prompt_version == "sera-v16")
	var conversation: Dictionary = job.observation.dialogue_context.evidence.conversation
	assert(conversation.intent == intent and conversation.paused == paused)

func _settled(host) -> bool:
	return host.state.pending_ai.is_empty()

func advance(host) -> void:
	assert(host.persistence_ok)
	assert(Time.get_ticks_msec() - started < (480000 if assessment else 180000), "Provider session timed out")
	match stage:
		0:
			_ask(host, "Teaching", false)
			_record(host, "teaching-request")
			_move(1)
		1:
			if not _settled(host): return
			_record(host, "teaching")
			_circle(host)
			host._action("begin")
			assert(host.state.phase == "Dueling")
			assert(host.game.set_ai_enabled(true).is_empty())
			previous_due = int(host.state.next_rival_tick)
			completed_turns = 0
			_record(host, "tactics1-start")
			_move(2)
		2, 8:
			assert(host.state.phase == "Dueling")
			# Two actual scheduled turns. No fixture clock advances in this window.
			if int(host.state.next_rival_tick) != previous_due:
				previous_due = int(host.state.next_rival_tick)
				completed_turns += 1
			if completed_turns < 2: return
			assert(host.game.set_ai_enabled(false).is_empty())
			host._refresh()
			_record(host, "tactics1-end" if stage == 2 else "tactics2-end")
			if stage == 2: _move(3)
			else:
				host._action("pause")
				assert(host.state.paused)
				_ask(host, "Teaching", true)
				_record(host, "paused-teaching-request")
				_move(9)
		3:
			# Fixture-driven finish is separate from the real-time tactical windows.
			if host.state.phase == "Dueling":
				assert(finish_strokes < 12)
				_draw(host, 4, host._wave_fixture(true))
				assert(host.game.advance(42).is_empty())
				host._refresh()
				finish_strokes += 1
				return
			assert(host.state.phase == "Won" or host.state.phase == "Lost")
			assert(not JSON.parse_string(host.game.breach_review_json()).is_empty())
			_record(host, "breach")
			_ask(host, "Reflection", false)
			_record(host, "reflection-request")
			_move(4)
		4:
			if not _settled(host): return
			_record(host, "reflection")
			host.study_button.pressed.emit()
			assert(host.state.apprenticeship.diameter_bracing != null)
			host._action("rematch")
			assert(host.state.encounter == 2)
			_ask(host, "Rematch", false)
			_record(host, "rematch-request")
			_move(5)
		5:
			if not _settled(host): return
			_record(host, "phase1")
			print("RITHMATICS_PROVIDER_PHASE1_OK")
			host.get_tree().quit()
			_move(6)
		7:
			if not FileAccess.file_exists(root.path_join("restart.continue")): return
			_circle(host)
			var diameter := PackedVector2Array([Vector2(0, -1.07), Vector2(0, -0.43)])
			_draw(host, 1, diameter)
			_draw(host, 1, diameter)
			assert(host.state.braces == 2)
			host._action("begin")
			assert(host.game.set_ai_enabled(true).is_empty())
			previous_due = int(host.state.next_rival_tick)
			completed_turns = 0
			_record(host, "tactics2-start")
			_move(8)
		9:
			if not _settled(host): return
			_record(host, "paused-teaching")
			_move(10)
		10:
			# Parent terminates and waits for its own worker before this marker.
			if not FileAccess.file_exists(root.path_join("worker.stopped")): return
			_ask(host, "Teaching", true)
			_record(host, "outage-request")
			_move(11)
		11:
			if Time.get_ticks_msec() - stage_started < 1000: return
			assert(host.dialogue_pending)
			host.talk.pressed.emit() # Actual pending button cancels, no synthetic result.
			assert(not host.dialogue_pending and host.state.pending_ai.is_empty())
			_record(host, "phase2")
			print("RITHMATICS_PROVIDER_PHASE2_OK")
			host.get_tree().quit()
			_move(12)
