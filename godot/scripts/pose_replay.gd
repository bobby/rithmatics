extends RefCounted
## Developer-only normalized fingertip trace. Never reads a player save or invokes models.

const MAX_BYTES := 8 * 1024 * 1024
const MAX_SAMPLES := 100000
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
	if not value is Dictionary or value.get("version") != 1 or value.get("space") != "arena-local-meters":
		return "Expected version 1 arena-local-meters pose trace"
	if not value.get("samples") is Array or value.samples.is_empty() or value.samples.size() > MAX_SAMPLES:
		return "Expected 1–100000 pose samples"
	var previous := -1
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
		if sample.has("expect"):
			if not sample.expect is Dictionary:
				return "Pose expectations must be an object"
			for key in sample.expect:
				if key in ["defense", "pending"]:
					if not sample.expect[key] is bool:
						return "Invalid boolean expectation: " + key
				elif key in ["chalk_min", "chalk_max", "last_stroke_points"]:
					if not _integer(sample.expect[key]):
						return "Invalid integer expectation: " + key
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
	if cursor == samples.size() or not failure.is_empty():
		completed = true
		# Do not invent a lift: an unterminated recording is an interrupted contact.
		if host.drawing or host.state.get("pending_stroke") != null:
			if not host._finish_stroke(true, true):
				failure = "Pose EOF cancellation rejected: " + host.message.text
		if failure.is_empty():
			print("RITHMATICS_POSE_REPLAY_OK " + JSON.stringify({"samples": cursor, "snapshot": host.state}))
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

func _check(state: Dictionary, expected: Dictionary) -> bool:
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
	return true
