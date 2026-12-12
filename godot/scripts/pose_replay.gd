extends RefCounted
## Developer-only normalized fingertip trace. Never reads a player save or invokes models.

const MAX_BYTES := 8 * 1024 * 1024
const MAX_SAMPLES := 100000
const TOOLS := ["circle", "brace", "repair", "round", "saw", "scout"]
const ACTIONS := ["begin", "pause", "resume", "refill", "scouts_attack", "scouts_hold"]
var version := 1
var checkpoints: Array = []
var samples: Array = []
var cursor := 0
var elapsed_us := 0.0
var previous_us := 0
var failure := ""
var completed := false
var tip: MeshInstance3D

func load_trace(path: String) -> String:
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return "Cannot open pose trace: " + path
	if file.get_length() > MAX_BYTES:
		return "Pose trace exceeds 8 MiB"
	var value = JSON.parse_string(file.get_as_text())
	if not value is Dictionary or (value.get("version") != 1 and value.get("version") != 2) or value.get("space") != "arena-local-meters":
		return "Expected version 1 or 2 arena-local-meters pose trace"
	if not value.get("samples") is Array or value.samples.is_empty() or value.samples.size() > MAX_SAMPLES:
		return "Expected 1–100000 pose samples"
	version = int(value.version)
	var previous := -1
	var control_count := 0
	var tick_count := 0
	for sample in value.samples:
		if not sample is Dictionary:
			return "Each pose sample must be an object"
		for key in ["at_us", "time_us", "frame_id"]:
			if not _integer(sample.get(key)):
				return "Invalid pose integer: " + key
		if sample.at_us <= previous:
			return "Playback at_us must be strictly increasing"
		previous = int(sample.at_us)
		if not sample.get("tracked") is bool or not sample.get("engaged") is bool:
			return "Pose validity/contact flags must be booleans"
		if not sample.get("position") is Array or sample.position.size() != 3:
			return "Pose position must have three coordinates"
		for coordinate in sample.position:
			if not _number(coordinate) or absf(coordinate) > 10:
				return "Pose coordinates must be finite and within 10 m"
		if version == 2:
			for key in sample:
				if key not in ["at_us", "time_us", "frame_id", "position", "tracked", "engaged", "expect", "tool", "action", "ticks", "rival_turn"]:
					return "Unknown combat pose field: " + key
		for key in ["tool", "action", "ticks", "rival_turn"]:
			if not sample.has(key): continue
			control_count += 1
			if control_count > 1024: return "Combat replay exceeds 1024 controls"
			if version != 2 or sample.engaged:
				return "Replay controls require a disengaged version 2 sample"
			match key:
				"tool":
					if sample[key] not in TOOLS: return "Unknown replay tool"
				"action":
					if sample[key] not in ACTIONS: return "Unknown replay action"
				"ticks":
					if not _integer(sample[key]) or sample[key] < 1 or sample[key] > 120: return "Replay ticks must be 1–120"
					tick_count += int(sample[key])
					if tick_count > 36000: return "Combat replay exceeds 36000 ticks"
				"rival_turn":
					if not sample[key] is bool: return "Replay rival_turn must be boolean"
		if sample.has("expect"):
			if not sample.expect is Dictionary:
				return "Pose expectations must be an object"
			for key in sample.expect:
				if key in ["defense", "pending"] or (version == 2 and key == "paused"):
					if not sample.expect[key] is bool:
						return "Invalid boolean expectation: " + key
				elif key in ["chalk_min", "chalk_max", "last_stroke_points"]:
					if not _integer(sample.expect[key]):
						return "Invalid integer expectation: " + key
				elif version == 2 and key in ["tick", "scouts", "projectiles", "next_projectile_id"]:
					if not _integer(sample.expect[key]): return "Invalid integer expectation: " + key
				elif version == 2 and key in ["player_damage_min", "player_damage_max", "rival_damage_min", "rival_damage_max", "player_material_min", "player_material_max"]:
					if not _number(sample.expect[key]) or sample.expect[key] < 0 or sample.expect[key] > 1000000: return "Invalid numeric expectation: " + key
				elif version == 2 and key == "phase":
					if sample.expect[key] not in ["Preparing", "Dueling", "Won", "Lost"]: return "Invalid replay phase"
				else:
					return "Unknown pose expectation: " + key
	samples = value.samples
	return ""

func _number(value: Variant) -> bool:
	return (value is float or value is int) and is_finite(float(value))

func _integer(value: Variant) -> bool:
	return _number(value) and value >= 0 and value <= 3600000000 and floorf(value) == value

func start(host: Node3D) -> void:
	tip = MeshInstance3D.new()
	var sphere := SphereMesh.new()
	sphere.radius = 0.012
	sphere.height = 0.024
	tip.mesh = sphere
	tip.material_override = host._material(Color("70e8ed"))
	host.arena.add_child(tip)
	host.help.text = "POSE REPLAY · synthetic/recorded fingertip · cyan marker\nIsolated training state; controls and model worker disabled."
	# Controls cannot alter the reproducible trace while it runs.
	_disable_controls(host)

func _disable_controls(node: Node) -> void:
	if node is BaseButton:
		node.disabled = true
	for child in node.get_children():
		_disable_controls(child)

func advance(host: Node3D, delta: float, fast: bool) -> void:
	if completed:
		return
	elapsed_us += delta * 1000000.0
	while cursor < samples.size() and (fast or samples[cursor].at_us <= elapsed_us):
		var sample: Dictionary = samples[cursor]
		if version == 2 and not _controls(host, sample):
			failure = "Replay control rejected at sample %d: %s" % [cursor + 1, host.message.text]
			break
		# Flush at deterministic input-time boundaries, not the host's rendering cadence.
		if host.drawing and host.tool != 6:
			host.chunk_elapsed += (int(sample.at_us) - previous_us) / 1000000.0
			if host.chunk_elapsed >= 0.05 and not host.stroke.is_empty():
				if not host._flush_stroke(false):
					failure = "Pose replay could not deposit a chunk"
					break
		previous_us = int(sample.at_us)
		var position := Vector3(sample.position[0], sample.position[1], sample.position[2])
		tip.position = position
		tip.visible = sample.tracked
		if not host._consume_hand_update(host.game.finger_sample(position, int(sample.time_us), int(sample.frame_id), sample.tracked, sample.engaged)):
			failure = "Pose input rejected at sample %d: %s" % [cursor + 1, host.message.text]
			break
		cursor += 1
		if sample.has("expect") and not _check(host.state, sample.expect):
			failure = "Pose expectation failed at sample %d: %s" % [cursor, JSON.stringify(sample.expect)]
			break
		if version == 2 and sample.has("expect"):
			checkpoints.append(_metrics(host.state))
	if cursor == samples.size() or not failure.is_empty():
		completed = true
		# Do not invent a lift: an unterminated recording is an interrupted contact.
		if host.drawing or host.state.get("pending_stroke") != null:
			if not host._finish_stroke(true, true):
				failure = "Pose EOF cancellation rejected: " + host.message.text
		if failure.is_empty():
			var report := {"samples": cursor, "snapshot": host.state}
			if version == 2: report["checkpoints"] = checkpoints
			print("RITHMATICS_POSE_REPLAY_OK " + JSON.stringify(report))
			host.message.text = "Pose replay complete · %d samples · chalk %d" % [cursor, host.state.player.chalk]
		else:
			push_error(failure)
			host.message.text = failure
		if not failure.is_empty():
			host.get_tree().quit(1)
		elif host._capture_requested():
			host._capture()
		elif fast or "--pose-replay-exit" in OS.get_cmdline_user_args():
			host.get_tree().quit(0 if failure.is_empty() else 1)

func _controls(host: Node3D, sample: Dictionary) -> bool:
	var has_controls := sample.has("tool") or sample.has("action") or sample.has("ticks") or sample.has("rival_turn")
	if not has_controls: return true
	# A control never invents a successful lift or completes interrupted magic.
	if host.drawing or host.state.pending_stroke != null or not host.stroke.is_empty():
		host.message.text = "Lift/cancel contact before replay controls"
		return false
	if sample.has("tool"):
		var selected := TOOLS.find(sample.tool)
		if not host.game.tool_available(selected):
			host.message.text = "Replay tool unavailable"
			return false
		host.tool = selected
		host.tool_picker.select(selected)
	var error := ""
	if sample.has("action"): error = host.game.action(sample.action)
	if error.is_empty() and sample.has("ticks"): error = host.game.advance(int(sample.ticks))
	if error.is_empty() and sample.get("rival_turn", false): error = host.game.rival_turn()
	host._refresh()
	if not error.is_empty(): host.message.text = error
	return error.is_empty()

func _metrics(state: Dictionary) -> Dictionary:
	var values := {"tick": state.tick, "phase": state.phase, "paused": state.paused, "chalk": state.player.chalk,
		"scouts": state.chalklings.size(), "projectiles": state.projectiles.size(), "next_projectile_id": state.next_projectile_id,
		"player_damage": 0.0, "rival_damage": 0.0, "player_material": 0.0, "scout_positions": [], "damaged_player_arcs": []}
	for scout in state.chalklings: values.scout_positions.append(scout.position.duplicate())
	for actor in ["player", "rival"]:
		if state[actor].defense == null: continue
		for index in range(state[actor].defense.arcs.size()):
			var arc: Dictionary = state[actor].defense.arcs[index]
			if actor == "player" and arc.damage > 0:
				values.damaged_player_arcs.append({"arc": index, "damage": arc.damage, "material": arc.material})
			values[actor + "_damage"] += arc.damage
			if actor == "player": values.player_material += arc.material
	return values

func _check(state: Dictionary, expected: Dictionary) -> bool:
	var metrics := _metrics(state) if version == 2 else {}
	for key in expected:
		var value = expected[key]
		match key:
			"defense":
				if (state.player.defense != null) != value: return false
			"pending":
				if (state.pending_stroke != null) != value: return false
			"chalk_min":
				if state.player.chalk < value: return false
			"chalk_max":
				if state.player.chalk > value: return false
			"last_stroke_points":
				if state.last_stroke.size() != value: return false
			_:
				if key.ends_with("_min"):
					if metrics[key.trim_suffix("_min")] < value: return false
				elif key.ends_with("_max"):
					if metrics[key.trim_suffix("_max")] > value: return false
				elif metrics[key] != value: return false
	return true
