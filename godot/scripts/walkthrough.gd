extends RefCounted
## Offline 30 FPS presentation. Synthetic inputs; scripted rival; no save/provider access.

const TITLES := ["Prepare ordinary chalk", "Draw a freehand defense", "Inspect geometric weakness", "Drawing spends finite chalk", "Refill in safe preparation", "Begin the scripted duel", "Inspect the actual local hit", "Retrace the damaged arc", "Repair adds material, retains damage", "Trade attacks until a local breach", "Inspect before the decisive hit", "Inspect the resulting breach", "Study the accepted outcome", "Rematch with remembered progress", "Draw the unlocked diameter", "Desktop evidence; hardware and live AI remain open"]
const DURATIONS := [60, 100, 60, 60, 45, 120, 60, 30, 45, 360, 60, 60, 45, 100, 30, 75]
var stage := 0
var age := 0
var frames := 0
var input_time := 1
var points := PackedVector2Array()
var point_index := 0
var last_point := Vector2.ZERO
var damaged_arc := -1
var damage_before := 0.0
var material_before := 0.0
var output := ""
var failed := false
var finishing := false
var caption: Label
var checkpoints: Array = []

func start(host: Node3D, directory: String) -> void:
	output = directory
	if not output.is_empty() and (DisplayServer.get_name() == "headless" or not DirAccess.dir_exists_absolute(output) or not DirAccess.get_files_at(output).is_empty() or not DirAccess.get_directories_at(output).is_empty()):
		_fail(host, "Frame output requires an existing empty directory and a rendering display")
		return
	if not _check(host, host.game.action("enroll")): return
	if not _check(host, host.game.select_training_loadout(2)): return
	host._refresh()
	var overlay := CanvasLayer.new()
	overlay.layer = 20
	host.add_child(overlay)
	caption = Label.new()
	caption.position = Vector2(630, 24)
	caption.size = Vector2(780, 110)
	caption.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	caption.add_theme_font_size_override("font_size", 26)
	overlay.add_child(caption)
	var scope := Label.new()
	scope.position = Vector2(630, 818)
	scope.size = Vector2(780, 70)
	scope.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	scope.add_theme_font_size_override("font_size", 18)
	scope.text = "SYNTHETIC DESKTOP WALKTHROUGH · SCRIPTED RIVAL\nOffline 30 FPS presentation · no live AI or XR evidence"
	overlay.add_child(scope)
	_disable(host)

func advance(host: Node3D) -> void:
	if failed or finishing: return
	frames += 1
	if age == 0:
		_enter(host)
	if failed: return
	if stage in [1, 3, 7, 13, 14]:
		_draw_frame(host)
	elif stage == 9 and host.state.phase == "Dueling":
		if age % 60 == 0:
			_begin_stroke(host, 4, host._wave_fixture(true))
		_draw_frame(host)
	if stage in [5, 7, 9]:
		_advance_duel(host)
	if failed: return
	age += 1
	_disable(host)
	if age >= DURATIONS[stage]:
		_leave(host)
		if failed: return
		stage += 1
		age = 0
		if stage == TITLES.size():
			finishing = true
			_complete(host)

func _enter(host: Node3D) -> void:
	caption.text = "%02d / %02d\n%s" % [stage + 1, TITLES.size(), TITLES[stage]]
	if stage == 13:
		host._action("rematch")
		_expect(host, host.state.memory.encounters == 1 and host.game.tool_available(1), "Rematch must retain accepted progress")
		if failed: return
	match stage:
		1, 13:
			var circle := PackedVector2Array()
			for i in range(193):
				var angle := TAU * i / 192.0
				var radius := 0.32 * (1.0 - (0.16 if stage == 1 else 0.0) * pow(maxf(0, cos(angle)), 16))
				circle.append(Vector2(cos(angle), sin(angle)) * radius + Vector2(0, -0.75))
			_begin_stroke(host, 0, circle)
		2:
			var arcs: Array = host.state.player.defense.arcs
			var weak := 0
			for i in range(arcs.size()):
				if arcs[i].remaining < arcs[weak].remaining: weak = i
			_inspect(host, "player", weak)
		3:
			host._set_inspection(false)
			var scribble := PackedVector2Array()
			for i in range(100):
				var cycle := i % 12
				scribble.append(Vector2(-0.24 + (cycle if cycle <= 6 else 12 - cycle) * 0.08, -0.25))
			_begin_stroke(host, 0, scribble)
		4:
			_expect(host, host.state.player.chalk == 0, "Expected paid exhaustion")
			if failed: return
			_check(host, host.game.action("refill"))
			host._refresh()
		5:
			_check(host, host.game.action("begin"))
			host._refresh()
		6:
			_expect(host, host.state.phase == "Dueling", "Duel must survive the initial probe")
			if failed: return
			_check(host, host.game.action("pause"))
			host._refresh()
			for i in range(host.state.player.defense.arcs.size()):
				if host.state.player.defense.arcs[i].damage > 0:
					damaged_arc = i
					break
			_expect(host, damaged_arc >= 0, "Expected an actual rival hit")
			if failed: return
			_inspect(host, "player", damaged_arc)
		7:
			host._set_inspection(false)
			_check(host, host.game.action("resume"))
			host._refresh()
			var defense: Dictionary = host.state.player.defense
			damage_before = defense.arcs[damaged_arc].damage
			material_before = defense.arcs[damaged_arc].material
			var repair := PackedVector2Array()
			for i in range(21):
				var angle := (damaged_arc + 0.05 + i / 20.0 * 0.9) / 48.0 * TAU
				repair.append(Vector2(defense.center[0], defense.center[1]) + Vector2(cos(angle), sin(angle)) * defense.radius)
			_begin_stroke(host, 2, repair)
		8:
			_check(host, host.game.action("pause"))
			host._refresh()
			var arc: Dictionary = host.state.player.defense.arcs[damaged_arc]
			_expect(host, arc.damage == damage_before and arc.material > material_before, "Repair must add material without clearing damage")
			_inspect(host, "player", damaged_arc)
		9:
			host._set_inspection(false)
			_check(host, host.game.action("resume"))
			host._refresh()
		10, 11:
			var live: Dictionary = JSON.parse_string(host.game.snapshot_json())
			_expect(host, live.phase in ["Won", "Lost"], "Expected a completed breach duel")
			if failed: return
			host._action("review_before" if stage == 10 else "review_after")
			_expect(host, host.review_active, "Expected decisive-hit review")
			if host.review_active:
				_inspect(host, host.breach_review.actor.to_lower(), host.breach_review.arc)
		12:
			host._action("return_live")
			host._action("study_breach")
			_expect(host, host.game.tool_available(1), "Study must unlock bracing")
		14:
			host._set_inspection(false)
			var brace := PackedVector2Array()
			for i in range(17): brace.append(Vector2(0, -1.07 + i / 16.0 * 0.64))
			_begin_stroke(host, 1, brace)
		15:
			_expect(host, host.state.braces == 1 and host.state.memory.encounters == 1, "Expected learned construction on rematch")
			caption.text += "\nThe completed duel and learned technique carry into this in-memory rematch. Restart/hardware/model gates remain open."

func _begin_stroke(host: Node3D, selected_tool: int, sketch: PackedVector2Array) -> void:
	if not host._finish_stroke(true, true):
		_fail(host, "Could not prepare synthetic contact")
		return
	host._set_inspection(false)
	host.tool = selected_tool
	host.tool_picker.select(selected_tool)
	points = sketch
	point_index = 0
	input_time = maxi(input_time + 16667, frames * 33333)
	if not points.is_empty():
		last_point = points[0]
		_check_input(host, last_point, false, false)

func _draw_frame(host: Node3D) -> void:
	for _i in range(2):
		if point_index >= points.size(): return
		last_point = points[point_index]
		_check_input(host, last_point, true, true)
		if failed: return
		point_index += 1
		if point_index % 4 == 0 and not host._flush_stroke(false):
			_fail(host, "Deposition rejected")
			return
		if point_index == points.size():
			_check_input(host, last_point, true, false)

func _check_input(host: Node3D, point: Vector2, tracked: bool, engaged: bool) -> void:
	input_time += 16667
	if not host._consume_hand_update(host.game.finger_sample(Vector3(point.x, 0, -point.y), input_time, host.frame_id, tracked, engaged)):
		_fail(host, "Synthetic fingertip input rejected")

func _advance_duel(host: Node3D) -> void:
	if host.state.phase != "Dueling" or host.state.paused: return
	if not _check(host, host.game.advance(2)): return
	host._refresh()
	if host.state.phase == "Dueling":
		_check(host, host.game.rival_turn())
		host._refresh()

func _inspect(host: Node3D, actor: String, arc: int) -> void:
	host._set_inspection(true)
	host.inspected_actor = actor
	host.inspected_arc = arc
	host._render_inspection()

func _leave(host: Node3D) -> void:
	if stage in [1, 3, 7, 13, 14]:
		if not host._finish_stroke(false, true): _fail(host, "Could not finish stroke")
	host._refresh()
	var live: Dictionary = JSON.parse_string(host.game.snapshot_json())
	var checkpoint := {"stage": stage, "title": TITLES[stage], "tick": host.state.tick, "phase": host.state.phase, "live_tick": live.tick, "live_phase": live.phase, "chalk": live.player.chalk, "encounters": live.memory.encounters, "braces": live.braces,
		"player_arcs": live.player.defense.arcs.duplicate(true) if live.player.defense != null else [],
		"rival_arcs": live.rival.defense.arcs.duplicate(true) if live.rival.defense != null else [],
		"next_projectile_id": live.next_projectile_id, "message": live.message, "diameter_unlocked": host.game.tool_available(1), "pending_ai": live.pending_ai.size()}
	checkpoints.append(checkpoint)
	print("RITHMATICS_WALKTHROUGH_STAGE " + JSON.stringify({"stage": stage, "tick": live.tick, "phase": live.phase, "chalk": live.player.chalk, "projectile": live.next_projectile_id, "message": live.message}))
	if not output.is_empty(): _capture(host, stage)

func _capture(host: Node3D, index: int) -> void:
	await RenderingServer.frame_post_draw
	var path := output.path_join("%02d.png" % index)
	if FileAccess.file_exists(path) or host.get_viewport().get_texture().get_image().save_png(path) != OK:
		_fail(host, "Could not save a fresh walkthrough frame")

func _complete(host: Node3D) -> void:
	if DisplayServer.get_name() != "headless": await RenderingServer.frame_post_draw
	if failed: return
	print("RITHMATICS_WALKTHROUGH_OK " + JSON.stringify({"version": 1, "frames": frames, "presentation_fps": 30, "scope": "synthetic desktop; scripted rival; no live model/XR/restart evidence", "checkpoints": checkpoints}))
	host.get_tree().quit()

func _disable(node: Node) -> void:
	if node is BaseButton: node.disabled = true
	for child in node.get_children(): _disable(child)

func _check(host: Node3D, error: String) -> bool:
	if not error.is_empty(): _fail(host, error)
	return not failed

func _expect(host: Node3D, condition: bool, error: String) -> void:
	if not condition: _fail(host, error)

func _fail(host: Node3D, error: String) -> void:
	failed = true
	push_error("Walkthrough failed: " + error)
	host.get_tree().quit(1)
