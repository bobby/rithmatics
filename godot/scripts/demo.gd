extends Node3D
## Input/presentation only. Geometry, resources and combat resolve in the Rust authority.

const TOOL_LABELS = ["1 · Circle (simple boundary)", "2 · Diameter brace", "3 · Repair", "4 · Round wave", "5 · Saw wave", "6 · Chalkling", "7 · Erase (preparation)", "8 · Binding tether (point guides)"]
const SpatialMenu = preload("res://scripts/spatial_menu.gd")
const SessionDiagnostics = preload("res://scripts/session_diagnostics.gd")
var session_diagnostics := SessionDiagnostics.new()

const PinchGate = preload("res://scripts/pinch_gate.gd")
var pinch_gate := PinchGate.new()
var journal_override := "" # Explicit isolated native test profile; ordinary launch leaves this empty.
var managed_models := false
var managed_state := ""
var managed_helper := ""
var managed_config := ""
var managed_poll := 0.0
var models_toggle: CheckButton
var models_status: Label
var models_reconnect: Button
var lifecycle: RefCounted
var lifecycle_buttons: Dictionary = {}
var training_mode := false
var training_smoke := false
var training_driver: RefCounted
var campaign_dialogue := false
var rival_conversation := false
var provider_session: RefCounted
var provider_session_requested := false
var offhand_pinch := false
var offhand_available := false
var engagement_picker: OptionButton
var engagement_hint: Label
var spatial_menu: SpatialMenu
var ui_panel: PanelContainer
var spatial_preview_requested := false
var preview_mouse_down := false

var game: RithmaticsGame
var camera: Camera3D
var arena := Node3D.new()
var marks := Node3D.new()
var preview := Node3D.new()
var inspection_marks := Node3D.new()
var inspect_mode := false
var inspect_toggle: CheckButton
var inspect_label: Label
var inspected_actor := ""
var inspected_arc := -1
var stroke := PackedVector2Array()
var drawing := false
var stroke_blocked := false
var last_input_valid := false
var last_input_point := Vector2.ZERO
var chunk_elapsed := 0.0
var tool := 0
var state: Dictionary = {}
var tick_accumulator := 0.0
var status: Label
var message: Label
var help: Label
var loadout_picker: OptionButton
var tool_picker: OptionButton
var placement_panel: VBoxContainer
var placement_label: Label
var placement_buttons: Array[Button] = []
var placement_initialized := false
var placement_origin := Vector3.ZERO
var placement_forward := Vector3.FORWARD
var placement_distance := 1.1
var placement_drop := 0.75
var placement_yaw := 0.0
var xr_camera: XRCamera3D
var xr_origin: XROrigin3D
var xr_active := false
var xr_interface: OpenXRInterface
var xr_input_available := false
var application_focused := true
var frame_id := 1
var persistence_ok := true
var board_height := 0.0
var talk: Button
var dialogue_pending := false
var dialogue: Label
var dialogue_rule: Label
var ai_poll_accumulator := 0.0
var review_active := false
var review_after := false
var breach_review: Dictionary = {}
var walkthrough: RefCounted
var walkthrough_requested := false
var pose_replay: RefCounted
var pose_replay_fast := false
var pose_replay_requested := false
var study_button: Button
var binding_picker: OptionButton
var desktop_scroll: ScrollContainer
var enroll_button: Button

func _ready() -> void:
	for argument in OS.get_cmdline_user_args():
		provider_session_requested = provider_session_requested or argument.begins_with("--provider-session")
	if provider_session_requested:
		provider_session = preload("res://scripts/provider_session.gd").new()
		var error: String = provider_session.configure(OS.get_cmdline_user_args())
		if not error.is_empty():
			push_error(error)
			get_tree().quit(1)
			return
	for argument in OS.get_cmdline_user_args():
		walkthrough_requested = walkthrough_requested or argument.begins_with("--walkthrough")
	spatial_preview_requested = "--spatial-menu-preview" in OS.get_cmdline_user_args()
	game = RithmaticsGame.new()
	add_child(game)
	campaign_dialogue = "--campaign-dialogue" in OS.get_cmdline_user_args()
	rival_conversation = "--rival-conversation" in OS.get_cmdline_user_args()
	if rival_conversation and campaign_dialogue:
		push_error("Choose --rival-conversation or the older --campaign-dialogue, not both.")
		get_tree().quit(1)
		return
	training_smoke = "--training-smoke" in OS.get_cmdline_user_args()
	training_mode = training_smoke or not ("--legacy-realtime" in OS.get_cmdline_user_args() or "--smoke" in OS.get_cmdline_user_args() or _capture_requested() or spatial_preview_requested or walkthrough_requested or provider_session_requested or campaign_dialogue or rival_conversation or Array(OS.get_cmdline_user_args()).any(func(a: String): return a.begins_with("--pose-replay")))
	game.set_campaign_dialogue(campaign_dialogue)
	game.set_rival_conversation(rival_conversation)
	var replay_path := ""
	for argument in OS.get_cmdline_user_args():
		if argument.begins_with("--pose-replay="):
			pose_replay_requested = true
			replay_path = argument.trim_prefix("--pose-replay=")
	pose_replay_fast = "--pose-replay-fast" in OS.get_cmdline_user_args()
	# Incomplete replay arguments must also stay isolated from the player's journal.
	pose_replay_requested = pose_replay_requested or pose_replay_fast or "--pose-replay-exit" in OS.get_cmdline_user_args()
	var diagnostics_mode := "pose_replay" if pose_replay_requested else "walkthrough" if walkthrough_requested else "smoke" if "--smoke" in OS.get_cmdline_user_args() else "spatial_preview" if spatial_preview_requested else "interactive"
	var diagnostics_error := session_diagnostics.configure(OS.get_cmdline_user_args(), Time.get_ticks_usec(), diagnostics_mode)
	if not diagnostics_error.is_empty():
		push_error(diagnostics_error)
		get_tree().quit(1)
		return
	# Smoke tests deliberately use an isolated in-memory authority.
	if provider_session_requested:
		var error: String = game.open_journal(provider_session.save)
		if not error.is_empty():
			push_error("Isolated provider session could not open: " + error)
			get_tree().quit(1)
			return
	elif training_smoke:
		assert(game.action("enroll").is_empty())
		assert(game.enable_training().is_empty())
	elif training_mode:
		var error := game.open_training_journal(journal_override if not journal_override.is_empty() else ProjectSettings.globalize_path("user://training-history-v1.json"))
		if not error.is_empty():
			persistence_ok = false
			push_error("Training journal could not open: " + error)
	elif not "--smoke" in OS.get_cmdline_user_args() and not _capture_requested() and not pose_replay_requested and not spatial_preview_requested and not walkthrough_requested:
		# v2 introduces persistent scouts and changed combat timing. Preserve v1 journals.
		var error := game.open_journal(ProjectSettings.globalize_path("user://demo-history-v2.json"))
		if not error.is_empty():
			persistence_ok = false
			push_error("Journal could not open; refusing to overwrite it: " + error)
	add_child(arena)
	arena.add_child(marks)
	arena.add_child(preview)
	arena.add_child(inspection_marks)
	_build_room()
	_build_ui()
	_refresh()
	if training_smoke:
		training_driver = preload("res://scripts/training_smoke.gd").new()
		training_driver.run(self)
		return
	if provider_session_requested:
		provider_session.start(self)
		return
	if walkthrough_requested:
		var arguments := OS.get_cmdline_user_args()
		if arguments.count("--walkthrough") != 1 or pose_replay_requested or spatial_preview_requested or _capture_requested() or "--smoke" in arguments:
			push_error("Walkthrough requires --walkthrough alone, optionally --walkthrough-output=EXISTING_EMPTY_DIRECTORY.")
			get_tree().quit(1)
			return
		var output := ""
		for argument in arguments:
			if argument.begins_with("--walkthrough-output="):
				if not output.is_empty():
					push_error("Duplicate walkthrough output")
					get_tree().quit(1)
					return
				output = argument.trim_prefix("--walkthrough-output=")
				if output.is_empty():
					push_error("Empty walkthrough output")
					get_tree().quit(1)
					return
			elif argument != "--walkthrough" and not argument.begins_with("--diagnostics=") and not argument.begins_with("--diagnostics-seconds="):
				push_error("Unknown walkthrough argument: " + argument)
				get_tree().quit(1)
				return
		walkthrough = preload("res://scripts/walkthrough.gd").new()
		walkthrough.start(self, output)
		return
	if OS.has_feature("rithmatics_openxr") and not pose_replay_requested:
		_enable_xr()
	if spatial_preview_requested:
		_enable_spatial_menu()
	if pose_replay_requested:
		pose_replay = preload("res://scripts/pose_replay.gd").new()
		var error: String = pose_replay.load_trace(replay_path)
		if not error.is_empty():
			push_error(error)
			pose_replay = null
			get_tree().quit(1)
			return
		pose_replay.start(self)
	elif "--smoke" in OS.get_cmdline_user_args():
		_smoke()
	elif _capture_requested():
		_capture()

func _build_room() -> void:
	arena.position.x = 0.9
	var environment := WorldEnvironment.new()
	environment.environment = Environment.new()
	environment.environment.background_mode = Environment.BG_COLOR
	environment.environment.background_color = Color("101d25")
	environment.environment.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	environment.environment.ambient_light_color = Color("c7d5d3")
	environment.environment.ambient_light_energy = 0.8
	add_child(environment)
	var light := DirectionalLight3D.new()
	light.rotation_degrees = Vector3(-70, -20, 0)
	add_child(light)
	var board := MeshInstance3D.new()
	var board_mesh := BoxMesh.new()
	board_mesh.size = Vector3(2.8, 0.06, 3.0)
	board.mesh = board_mesh
	board.position.y = -0.04
	board.material_override = _material(Color("263b40"))
	arena.add_child(board)
	camera = Camera3D.new()
	camera.position = Vector3(0, 2.3, 2.25)
	add_child(camera)
	camera.look_at(Vector3(0, 0, 0))
	camera.current = true
	for y in [-0.75, 0.75]:
		_add_line(arena, [Vector2(-0.06, y), Vector2(0.06, y)], Color("617d7f"))
		_add_line(arena, [Vector2(0, y - 0.06), Vector2(0, y + 0.06)], Color("617d7f"))

func _build_ui() -> void:
	var layer := CanvasLayer.new()
	add_child(layer)
	var panel := PanelContainer.new()
	ui_panel = panel
	desktop_scroll = ScrollContainer.new()
	layer.add_child(desktop_scroll)
	desktop_scroll.set_anchors_and_offsets_preset(Control.PRESET_LEFT_WIDE)
	desktop_scroll.offset_left = 24
	desktop_scroll.offset_right = 624
	desktop_scroll.offset_top = 20
	desktop_scroll.offset_bottom = -20
	desktop_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	panel.custom_minimum_size = Vector2(580, 0)
	panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	desktop_scroll.add_child(panel)
	var column := VBoxContainer.new()
	column.add_theme_constant_override("separation", 10)
	panel.add_child(column)
	var title := Label.new()
	title.text = "RITHMATICS  /  CHALK LABORATORY"
	title.add_theme_font_size_override("font_size", 24)
	column.add_child(title)
	models_status = Label.new()
	models_status.custom_minimum_size.x = 560
	models_status.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	models_status.visible = false
	column.add_child(models_status)
	models_reconnect = Button.new()
	models_reconnect.text = "Reconnect AI"
	models_reconnect.visible = false
	models_reconnect.pressed.connect(_reconnect_models)
	column.add_child(models_reconnect)
	if training_mode:
		lifecycle = preload("res://scripts/training_ui.gd").new()
		lifecycle.build(column, layer)
	status = Label.new()
	column.add_child(status)
	message = Label.new()
	message.custom_minimum_size.x = 560
	message.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	column.add_child(message)
	loadout_picker = OptionButton.new()
	var supplies: Dictionary = JSON.parse_string(game.snapshot_json()).loadout_menu
	for label in supplies.labels:
		loadout_picker.add_item(label)
	loadout_picker.tooltip_text = "Choose before drawing. All supplies use ordinary chalk with the same geometry and cost. Rematch clears preparation; refills restore your selected amount."
	loadout_picker.item_selected.connect(_select_loadout)
	column.add_child(loadout_picker)
	binding_picker = OptionButton.new()
	for label in ["Circle rules: diameter-brace training", "Circle rules: 2-point bindings", "Circle rules: 4-point bindings", "Circle rules: 6-point bindings"]:
		binding_picker.add_item(label)
	binding_picker.tooltip_text = "Choose in empty preparation. Bindings use implicit points, not drawn guide diameters. First tether fixes rotation; off-point tether junctions halve local capacity."
	binding_picker.item_selected.connect(_select_binding_pattern)
	column.add_child(binding_picker)
	tool_picker = OptionButton.new()
	for index in range(TOOL_LABELS.size()):
		tool_picker.add_item(TOOL_LABELS[index], index)
	tool_picker.item_selected.connect(_select_tool_index)
	column.add_child(tool_picker)
	inspect_toggle = CheckButton.new()
	inspect_toggle.text = "Inspect circle arcs (no chalk)"
	inspect_toggle.disabled = pose_replay_requested
	inspect_toggle.toggled.connect(_set_inspection)
	column.add_child(inspect_toggle)
	engagement_picker = OptionButton.new()
	engagement_picker.add_item("XR chalk: near surface (provisional)")
	engagement_picker.add_item("XR chalk: surface + left-hand pinch (experiment)")
	engagement_picker.item_selected.connect(_set_engagement)
	column.add_child(engagement_picker)
	engagement_hint = Label.new()
	engagement_hint.custom_minimum_size.x = 560
	engagement_hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	column.add_child(engagement_hint)
	inspect_label = Label.new()
	inspect_label.custom_minimum_size.x = 560
	inspect_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	column.add_child(inspect_label)
	var row := HBoxContainer.new()
	column.add_child(row)
	for entry in [["Begin duel", "begin"], ["Rematch", "rematch"], ["Refill chalk", "refill"], ["Pause", "pause"], ["Resume", "resume"]] + ([["End turn", "end_turn"], ["Practice", "practice"]] if training_mode else []):
		var button := Button.new()
		button.text = entry[0]
		lifecycle_buttons[entry[1]] = button
		button.pressed.connect(_action.bind(entry[1]))
		row.add_child(button)
	var scouts := HBoxContainer.new()
	column.add_child(scouts)
	for entry in [["Scouts: attack / release [A]", "scouts_attack"], ["Scouts: hold [H]", "scouts_hold"]]:
		var button := Button.new()
		button.text = entry[0]
		lifecycle_buttons[entry[1]] = button
		button.pressed.connect(_action.bind(entry[1]))
		scouts.add_child(button)
	var review_row := HBoxContainer.new()
	column.add_child(review_row)
	for entry in [["Review: before hit", "review_before"], ["After breach", "review_after"], ["Return", "return_live"], ["Concede", "concede"]]:
		var button := Button.new()
		button.text = entry[0]
		lifecycle_buttons[entry[1]] = button
		button.pressed.connect(_action.bind(entry[1]))
		review_row.add_child(button)
	study_button = Button.new()
	study_button.pressed.connect(_action.bind("study_breach"))
	column.add_child(study_button)
	enroll_button = Button.new()
	enroll_button.text = "Start apprenticeship · learn bracing after a breach"
	enroll_button.pressed.connect(_action.bind("enroll"))
	column.add_child(enroll_button)
	var xr_button := Button.new()
	xr_button.text = "Enable XR (runtime required)"
	xr_button.pressed.connect(_enable_xr)
	column.add_child(xr_button)
	placement_panel = VBoxContainer.new()
	placement_panel.visible = false
	column.add_child(placement_panel)
	var place := Button.new()
	place.text = "Place virtual slate in front of me"
	place.pressed.connect(_recenter_slate)
	placement_panel.add_child(place)
	placement_label = Label.new()
	placement_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	placement_label.custom_minimum_size.x = 560
	placement_panel.add_child(placement_label)
	for entries in [[["Raise", "raise"], ["Lower", "lower"], ["Nearer", "near"], ["Farther", "far"]], [["Turn left", "left"], ["Turn right", "right"]]]:
		var placement_row := HBoxContainer.new()
		placement_panel.add_child(placement_row)
		for entry in entries:
			var button := Button.new()
			button.text = entry[0]
			button.pressed.connect(_nudge_slate.bind(entry[1]))
			placement_buttons.append(button)
			placement_row.add_child(button)
	var models := CheckButton.new()
	models_toggle = models
	models.text = "Use model rival (worker required)"
	models.toggled.connect(func(enabled: bool):
		if managed_models and managed_state != "ready":
			models.set_pressed_no_signal(false)
			return
		if not persistence_ok:
			models.set_pressed_no_signal(not enabled)
			return
		var error := game.set_ai_enabled(enabled)
		_refresh()
		if not error.is_empty():
			models.set_pressed_no_signal(not enabled)
			message.text = error
	)
	column.add_child(models)
	talk = Button.new()
	talk.text = _conversation_button_text()
	talk.pressed.connect(func(): _action("cancel_sera" if dialogue_pending else "ask_sera"))
	column.add_child(talk)
	dialogue = Label.new()
	dialogue.custom_minimum_size.x = 560
	dialogue.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	column.add_child(dialogue)
	dialogue_rule = Label.new()
	dialogue_rule.custom_minimum_size.x = 560
	dialogue_rule.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	dialogue_rule.add_theme_font_size_override("font_size", 16)
	column.add_child(dialogue_rule)
	help = Label.new()
	help.custom_minimum_size.x = 560
	help.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	column.add_child(help)

func _material(color: Color) -> StandardMaterial3D:
	var material := StandardMaterial3D.new()
	material.albedo_color = color
	material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	material.cull_mode = BaseMaterial3D.CULL_DISABLED
	return material

func _add_line(parent: Node3D, points: Array, color: Color, height: float = 0.006) -> void:
	if points.size() < 2:
		return
	var mesh := ImmediateMesh.new()
	mesh.surface_begin(Mesh.PRIMITIVE_TRIANGLES, _material(color))
	for index in range(points.size() - 1):
		var a: Vector2 = points[index]
		var b: Vector2 = points[index + 1]
		if a.distance_to(b) < 0.00001:
			continue
		var normal := (b - a).normalized().orthogonal() * 0.006
		for point in [a + normal, b + normal, a - normal, a - normal, b + normal, b - normal]:
			mesh.surface_add_vertex(Vector3(point.x, height, -point.y))
	mesh.surface_end()
	var instance := MeshInstance3D.new()
	instance.mesh = mesh
	parent.add_child(instance)

func _clear(parent: Node3D) -> void:
	for child in parent.get_children():
		parent.remove_child(child)
		child.queue_free()

func _refresh() -> void:
	# Requests belong to live state even while an older breach is being reviewed.
	var live: Dictionary = JSON.parse_string(game.snapshot_json())
	persistence_ok = persistence_ok and not game.ai_sync_failed()
	dialogue_pending = false
	for job in live.pending_ai:
		if job.kind in ["Dialogue", "DialogueReview"]:
			dialogue_pending = true
	talk.text = "Cancel Sera request" if dialogue_pending else _conversation_button_text(live)
	talk.disabled = not persistence_ok or pose_replay_requested or (managed_models and managed_state != "ready" and not dialogue_pending)
	engagement_picker.disabled = not persistence_ok or pose_replay_requested
	engagement_picker.select(1 if offhand_pinch else 0)
	_update_engagement_hint()
	if review_active:
		state = breach_review.after if review_after else breach_review.before
	else:
		state = live
	_clear(marks)
	for actor in ["player", "rival"]:
		var defense = state[actor]["defense"]
		if defense == null:
			continue
		var center := Vector2(defense.center[0], defense.center[1])
		for brace in defense.braces:
			_add_line(marks, [Vector2(brace[0][0], brace[0][1]), Vector2(brace[1][0], brace[1][1])], Color("87c4b3"))
		var binding = defense.get("binding")
		if binding != null:
			for link in binding.links:
				var tether: Array = []
				for p in link.stroke: tether.append(Vector2(p[0], p[1]))
				_add_line(marks, tether, Color("87c4b3"))
			if binding.axis != null and (tool == 7 or inspect_mode):
				for p in binding.guide_points:
					var point := Vector2(p[0], p[1])
					_add_line(marks, [point - Vector2(0.012, 0), point + Vector2(0.012, 0)], Color("54d9e5"), 0.012)
					_add_line(marks, [point - Vector2(0, 0.012), point + Vector2(0, 0.012)], Color("54d9e5"), 0.012)
		for index in range(defense.stroke.size() - 1):
			var a := Vector2(defense.stroke[index][0], defense.stroke[index][1])
			var b := Vector2(defense.stroke[index + 1][0], defense.stroke[index + 1][1])
			var angle := fposmod((((a + b) * 0.5) - center).angle(), TAU)
			var index_arc: int = defense.stroke_arcs[index] if binding != null else mini(int(angle / TAU * 48), 47)
			var arc = defense.arcs[index_arc]
			var capacity: float = arc.capacity
			var remaining: float = arc.remaining
			var color := Color("e9e6d6") if actor == "player" else Color("b0cfe2")
			if arc.damage > 0:
				color = Color("e8a35b").lerp(Color("dc4c59"), 1.0 - remaining / capacity)
			elif arc.get("weak_junction", false):
				color = Color("d293d6")
			elif arc.quality < 0.8:
				color = Color("d5af71")
			if remaining > 0:
				_add_line(marks, [a, b], color)
	if not state.last_stroke.is_empty():
		var points: Array = []
		for point in state.last_stroke:
			points.append(Vector2(point[0], point[1]))
		var deposited_color := Color("87c4b3") if state.last_tool in ["Brace", "Repair"] else Color("7b9695")
		# The last deposited mark remains visible even when recognition failed or
		# chalk ran out. Active geometry renders above it without z-fighting.
		_add_line(marks, points, deposited_color, 0.004)
	for projectile in state.projectiles:
		var t := clampf(float(state.tick - projectile.launched_tick) / maxf(1, projectile.impact_tick - projectile.launched_tick), 0, 1)
		var from := Vector2(projectile.from[0], projectile.from[1])
		var to := Vector2(projectile.to[0], projectile.to[1])
		var point := from.lerp(to, t)
		var size := 0.025 if projectile.tool != "Chalkling" else 0.045
		var direction := (to - from).normalized()
		var normal := direction.orthogonal()
		var glyph: Array = []
		for i in range(25):
			var t_wave := i / 24.0
			var value := sin(t_wave * TAU * 2.0)
			if projectile.tool == "SawWave":
				value = 1.0 - 4.0 * absf(fposmod(t_wave * 2.0, 1.0) - 0.5)
			glyph.append(point + direction * ((t_wave - 0.5) * 0.12) + normal * (value * size))
		_add_line(marks, glyph, Color("f2cb7b"))
		if projectile.owner == "Rival":
			_add_line(marks, [to + Vector2(-0.025, -0.025), to + Vector2(0.025, 0.025)], Color("ff8176"))
			_add_line(marks, [to + Vector2(-0.025, 0.025), to + Vector2(0.025, -0.025)], Color("ff8176"))
	for scout in state.chalklings:
		var position := Vector2(scout.position[0], scout.position[1])
		var outline: Array = []
		for point in scout.outline:
			outline.append(position + Vector2(point[0], point[1]))
		var color := Color("8de0b9") if scout.owner == "Player" else Color("f1848d")
		_add_line(marks, outline, color)
		if scout.has("anchor") and not scout.get("source_tether", false):
			_add_line(marks, [Vector2(scout.anchor[0], scout.anchor[1]), position], Color("719f94"))
	loadout_picker.select(state.loadout_menu.selected)
	loadout_picker.disabled = not persistence_ok or pose_replay_requested or review_active or drawing or not state.loadout_menu.can_select
	binding_picker.select(state.binding_menu.selected)
	binding_picker.disabled = not persistence_ok or pose_replay_requested or review_active or drawing or not state.binding_menu.can_select
	status.text = "%s  ·  Chalk %.2f m  ·  HP %d  ·  Duel %d  ·  Sera remembers %d" % [state.phase, state.player.chalk / 1000.0, state.player.vitality, state.encounter, state.memory.encounters]
	_update_help()
	_refresh_progression()
	message.text = state.message if persistence_ok else "SAVE UNAVAILABLE. Close other sessions / inspect the journal error before playing."
	dialogue.text = "Sera: " + state.dialogue
	var source = state.get("dialogue_source")
	dialogue_rule.visible = source != null
	if source != null:
		dialogue_rule.text = _dialogue_source_text(source)
	if review_active:
		var impact := Vector2(breach_review.impact_point[0], breach_review.impact_point[1])
		_add_line(marks, [impact + Vector2(-0.035, 0), impact + Vector2(0.035, 0)], Color("f6c274"))
		_add_line(marks, [impact + Vector2(0, -0.035), impact + Vector2(0, 0.035)], Color("f6c274"))
		status.text = "REPLAY · " + status.text
		var junction: bool = breach_review.get("cause", "impact") == "junction"
		message.text = "%s decisive %s · Tick %d · %s arc %d\nQuality %.0f%% · Remaining strength %.2f · %s %.2f" % ["After" if review_after else "Before", "junction" if junction else "impact", breach_review.tick, breach_review.actor, breach_review.arc, breach_review.geometric_quality * 100, breach_review.before_resistance, "Capacity lost" if junction else "Incoming damage", breach_review.damage]
	_render_inspection()
	_update_placement_ui()
	if lifecycle != null: lifecycle.refresh(self, live)

func _conversation_button_text(live: Dictionary = {}) -> String:
	var current: Dictionary = state if live.is_empty() else live
	if rival_conversation:
		if current.get("phase") in ["Won", "Lost"]: return "Reflect with Sera · experimental"
		if current.get("phase") == "Preparing" and current.get("memory", {}).get("encounters", 0) > 0: return "Plan rematch with Sera · experimental"
		return "Ask Sera · experimental conversation"
	return "Ask Sera · experimental campaign memory" if campaign_dialogue else "Ask Sera · separate model worker required"

# Evidence is the approved snapshot, not the ward's later state.
func _dialogue_source_text(source: Dictionary) -> String:
	var text := "Referenced training rule: " + str(source.lesson.guidance)
	var evidence = source.get("evidence")
	if evidence == null:
		return text
	var conversation = evidence.get("conversation")
	if conversation != null:
		text = "Conversation: %s · Training at request: %s" % [conversation.intent, "paused" if conversation.paused else "not paused"]
		if conversation.anchor != null:
			text += "\nRemembered event: " + str(source.observation)
		text += "\nSuggested step at request: " + str(source.lesson.guidance if conversation.next_action == null else conversation.next_action.guidance)
	var circle = evidence.get("player_circle")
	var support := "no ward"
	if circle != null:
		support = str(circle.supported_arc_ids)
	var access = evidence.player_progression.diameter_bracing
	var learning := "Learned by Player"
	if access is String:
		learning = "legacy access; no Study recorded" if access == "UnrestrictedLegacy" else str(access)
	text += "\nAt approval · Player supported arcs: " + support + " · Player bracing: " + learning
	var memory = evidence.get("accepted_memory")
	if memory != null:
		text += "\nMemory at request · You: %d wins, %d breached losses, %d concessions · Duel %d" % [memory.player_wins, memory.player_breached_losses, memory.player_concessions, memory.current_encounter]
		if memory.learning_event != null:
			var learning_source: Dictionary = memory.learning_event.value.source
			text += " · Learned in duel %d, arc %d" % [learning_source.encounter, learning_source.breached_arc]
	return text

func _select_loadout(index: int) -> void:
	if not persistence_ok or pose_replay_requested or review_active or drawing:
		_refresh()
		return
	var error := game.select_training_loadout(index)
	_refresh()
	if not error.is_empty():
		message.text = error

func _select_binding_pattern(index: int) -> void:
	if not persistence_ok or pose_replay_requested or review_active or drawing:
		_refresh()
		return
	var error := game.select_binding_pattern(index)
	_refresh()
	if not error.is_empty(): message.text = error

func _select_tool_index(index: int) -> void:
	var selected := tool_picker.get_item_id(index)
	if not _finish_stroke(): return
	if game.tool_available(selected): tool = selected
	_refresh()

func _unhandled_input(event: InputEvent) -> void:
	if not persistence_ok: return
	if pose_replay_requested or walkthrough_requested or provider_session_requested:
		return
	if event is InputEventKey and event.pressed and not event.echo:
		if event.keycode >= KEY_1 and event.keycode <= KEY_8:
			if not game.tool_available(event.keycode - KEY_1):
				if training_mode:
					message.text = "That tool is unavailable in this phase. Use the highlighted controls."
					return
				message.text = "Choose a binding profile in empty preparation to use tethers." if event.keycode == KEY_8 else ("Diameter bracing belongs to the separate training profile." if state.get("binding_pattern") != null else "Diameter bracing is locked. Complete a breach duel, then study its outcome.")
				return
			if not _finish_stroke() or not game.tool_available(event.keycode - KEY_1): return
			tool = event.keycode - KEY_1
			tool_picker.select(tool_picker.get_item_index(tool))
		elif event.keycode == KEY_SPACE:
			if training_mode:
				if state.paused: _action("resume")
				elif state.training.stage == "PlayerTurn": _action("end_turn")
				elif state.training.stage in ["Practice", "PreparationFailed", "Outcome"]: _action("begin")
			else: _action("begin")
		elif event.keycode == KEY_A:
			_action("scouts_attack")
		elif event.keycode == KEY_H:
			_action("scouts_hold")
		elif event.keycode == KEY_ESCAPE:
			_finish_stroke(true)
	if xr_active:
		return
	if spatial_menu != null and not xr_active and _route_menu_mouse(event):
		get_viewport().set_input_as_handled()
		return
	if inspect_mode and (event is InputEventMouseMotion or event is InputEventMouseButton):
		_inspect_pointer(event.position)
		return
	if review_active:
		return
	if event is InputEventMouseButton and event.button_index == MOUSE_BUTTON_LEFT:
		if event.pressed:
			_begin_contact()
			_pointer(event.position)
		else:
			_finish_stroke(false, true)
	elif event is InputEventMouseMotion and drawing:
		_pointer(event.position)

func _update_help() -> void:
	if pose_replay_requested:
		return
	var controls := "Hold mouse to draw · 1–7 tools · Space begin · Esc cancel\n6: closed scout outline · brace endpoint binds a guard\nA releases scouts to attack · H holds their position"
	if state.get("binding_pattern") != null:
		controls = "Hold mouse to draw · 1, 3–8 tools · Space begin · Esc cancel\n6: scout · 8: tether circle point to scout outline (Hold can stop it)\nA/H release bindings · blue crosses are guides, not chalk"
	if spatial_preview_requested:
		controls = "SPATIAL PREVIEW · mouse picks sidebar; draw on slate.\nIsolated training; no player save or model worker."
	if xr_active:
		controls = "XR: right index touches slate to draw; touch the sidebar for controls.\nTracking/focus loss pauses training; recover, then Resume.\nManual table at 0.75 m; automatic planes/anchors pending."
	if inspect_mode:
		controls = "INSPECT: hover/touch an edge; switch off to draw.\nCombat continues unless paused."
		if xr_active:
			controls += "\nTracking loss pauses training; recover, then Resume."
		elif spatial_preview_requested:
			controls += "\nIsolated preview; no player save or model worker."
	var profile: String = "Next duel: CounterplayV1" if state.phase == "Preparing" else "Pinned profile: " + state.get("rival_profile", "LegacyV2")
	var moves := "Probe: round 3 damage / 0.5 s · pressure: saw 4 / 0.7 s"
	if state.phase != "Preparing" and state.get("rival_profile", "LegacyV2") == "LegacyV2":
		moves = "Legacy probe/pressure: round 3 damage / 0.5 s"
	help.text = controls + "\nNew circles: one simple boundary; crossings are invalid.\n" + profile + "\n" + moves + "; guards intercept both\nScripted baseline unless model sidecar enabled; see README"

func _refresh_progression() -> void:
	var progress = state.get("apprenticeship")
	if not training_mode:
		var unlocked := game.tool_available(1)
		tool_picker.set_item_disabled(1, not unlocked)
		tool_picker.set_item_disabled(7, not game.tool_available(7))
		if not game.tool_available(tool):
			tool = 0
			tool_picker.select(0)
	enroll_button.visible = progress == null
	enroll_button.disabled = pose_replay_requested or state.phase != "Preparing" or state.player.defense != null or not state.chalklings.is_empty()
	study_button.visible = progress != null
	study_button.disabled = true
	if progress == null:
		return
	if progress.diameter_bracing != null:
		study_button.text = "Learned: diameter bracing · from duel %d, arc %d" % [progress.diameter_bracing.encounter, progress.diameter_bracing.breached_arc]
	elif progress.available_breach != null:
		study_button.text = "Study duel %d's breach · unlock diameter bracing" % progress.available_breach.encounter
		study_button.disabled = pose_replay_requested or state.phase == "Dueling"
	else:
		study_button.text = "Apprentice: finish a breach duel to learn bracing\nConceding does not qualify"

func _set_inspection(enabled: bool) -> void:
	if not _finish_stroke(true, true):
		inspect_toggle.set_pressed_no_signal(inspect_mode)
		return
	inspect_mode = enabled
	inspected_actor = ""
	inspected_arc = -1
	_refresh()

func _inspect_pointer(screen: Vector2) -> void:
	var hit = Plane(Vector3.UP, board_height).intersects_ray(camera.project_ray_origin(screen), camera.project_ray_normal(screen))
	if hit == null:
		_pick_inspection(Vector2(INF, INF))
	else:
		var local: Vector3 = arena.to_local(hit)
		_pick_inspection(Vector2(local.x, -local.z))

func _pick_inspection(point: Vector2) -> void:
	var actor_hit := ""
	var arc_hit := -1
	var nearest := 0.05 * 0.05 # UI pick tolerance in slate meters, not a combat rule.
	if inspect_mode and point.is_finite():
		for actor in ["player", "rival"]:
			var defense = state[actor].defense
			if defense == null: continue
			var center := Vector2(defense.center[0], defense.center[1])
			for i in range(defense.stroke.size() - 1):
				var a := Vector2(defense.stroke[i][0], defense.stroke[i][1])
				var b := Vector2(defense.stroke[i+1][0], defense.stroke[i+1][1])
				var edge := b - a
				var closest := a if edge.length_squared() == 0 else a + edge * clampf((point - a).dot(edge) / edge.length_squared(), 0, 1)
				var distance := point.distance_squared_to(closest)
				if distance < nearest:
					nearest = distance
					actor_hit = actor
					# Match the render segment's arc attribution; never decide damage here.
					arc_hit = defense.stroke_arcs[i] if defense.get("binding") != null else mini(int(fposmod(((a+b)*0.5-center).angle(), TAU) / TAU * 48), 47)
	if actor_hit != inspected_actor or arc_hit != inspected_arc:
		inspected_actor = actor_hit
		inspected_arc = arc_hit
		_render_inspection()

func _render_inspection() -> void:
	_clear(inspection_marks)
	inspect_label.visible = inspect_mode
	if not inspect_mode: return
	var defense = state.get(inspected_actor, {}).get("defense")
	if defense == null or inspected_arc < 0 or inspected_arc >= defense.arcs.size():
		inspected_actor = ""
		inspected_arc = -1
		inspect_label.text = "Hover a drawn circle edge to inspect local integrity. No chalk is spent."
		return
	var arc = defense.arcs[inspected_arc]
	var owner := "Your" if inspected_actor == "player" else "Sera's"
	var view := "REPLAY · " if review_active else ""
	var condition := "BREACHED" if arc.remaining <= 0 else "intact"
	inspect_label.text = "%s%s arc %d · %s\nQuality %.3f · material %.2f · support %.2f\nCapacity %.3f · damage %.3f · remaining %.3f" % [view, owner, inspected_arc, condition, arc.quality, arc.material, arc.support, arc.capacity, arc.damage, arc.remaining]
	if arc.get("weak_junction", false):
		inspect_label.text += "\nOff-point junction: local capacity halved; damage retained."
	if arc.has("curvature_per_m"):
		inspect_label.text += "\nEstimated local curvature %.2f /m (not a strength formula)." % arc.curvature_per_m
	var angle := (inspected_arc + 0.5) / 48.0 * TAU
	var point: Vector2 = Vector2(defense.center[0], defense.center[1]) + Vector2(cos(angle), sin(angle)) * defense.radius
	_add_line(inspection_marks, [point + Vector2(-0.02, 0), point + Vector2(0.02, 0)], Color("70e8ed"), 0.014)
	_add_line(inspection_marks, [point + Vector2(0, -0.02), point + Vector2(0, 0.02)], Color("70e8ed"), 0.014)

func _pointer(screen: Vector2) -> void:
	var ray_origin := camera.project_ray_origin(screen)
	var direction := camera.project_ray_normal(screen)
	var hit = Plane(Vector3.UP, board_height).intersects_ray(ray_origin, direction)
	if hit == null:
		return
	var local: Vector3 = arena.to_local(hit)
	var point := Vector2(local.x, -local.z)
	if absf(point.x) > 1.4 or absf(point.y) > 1.5:
		_finish_stroke(true)
		return
	_append_point(point)

func _begin_contact() -> bool:
	if training_mode and not game.tool_available(tool):
		stroke_blocked = true
		return false
	if last_input_valid or state.get("pending_stroke") != null:
		if not _finish_stroke(true, true):
			return false
	stroke_blocked = false
	last_input_valid = false
	stroke.clear()
	drawing = true
	return true

func _append_point(point: Vector2) -> bool:
	if stroke_blocked or not persistence_ok:
		return persistence_ok
	if last_input_valid and last_input_point.distance_to(point) <= 0.0015:
		return true
	drawing = true
	last_input_valid = true
	last_input_point = point
	# Erasure is intentional and free; it does not deposit chalk.
	if tool == 6 and stroke.size() == 64:
		stroke[-1] = point
	else:
		stroke.append(point)
	_preview()
	if tool != 6 and stroke.size() == 64:
		return _flush_stroke(false)
	return true

func _preview() -> void:
	_clear(preview)
	var points: Array = []
	if state.get("pending_stroke") != null:
		var deposited: Array = state.pending_stroke.points
		if not deposited.is_empty():
			points.append(Vector2(deposited[-1][0], deposited[-1][1]))
	for point in stroke:
		points.append(point)
	_add_line(preview, points, Color("ffffff"))

func _flush_stroke(finish: bool) -> bool:
	if tool == 6 or not persistence_ok:
		return false
	if stroke.is_empty() and (not finish or state.get("pending_stroke") == null):
		return true
	var error := game.append_stroke(tool, stroke, finish)
	stroke.clear()
	chunk_elapsed = 0.0
	_clear(preview)
	_refresh()
	if not error.is_empty():
		stroke_blocked = true
		drawing = false
		message.text = error
		return false
	if state.pending_stroke == null and not finish:
		# Exhaustion/point limit ends this contact; a lift is required before another mark.
		stroke_blocked = true
		drawing = false
	return true

func _finish_stroke(cancelled: bool = false, released: bool = false) -> bool:
	var accepted := true
	var must_lift := stroke_blocked or last_input_valid
	cancelled = cancelled or stroke_blocked
	drawing = false
	if tool == 6:
		if not cancelled and stroke.size() >= 2 and persistence_ok:
			var error := game.draw_stroke(tool, stroke)
			_refresh()
			if not error.is_empty():
				message.text = error
				accepted = false
	elif cancelled:
		# Valid points received before interruption remain deposited and paid.
		accepted = _flush_stroke(false)
	else:
		accepted = _flush_stroke(true)
	# A failed completion must never be joined to a later contact.
	if state.get("pending_stroke") != null and persistence_ok:
		var error := game.cancel_stroke()
		_refresh()
		if not error.is_empty():
			accepted = false
			persistence_ok = false
			message.text = "Cannot persist stroke cancellation; restart after resolving storage: " + error
	stroke.clear()
	stroke_blocked = false if released else must_lift
	last_input_valid = false
	_clear(preview)
	return accepted

func _active_session(live: Dictionary) -> bool:
	return live.phase == "Dueling" or (live.get("training") != null and live.training.stage == "Preparation")

func _interrupt_play(reason: String) -> void:
	session_diagnostics.interruption()
	offhand_available = false
	pinch_gate.reset()
	preview_mouse_down = false
	frame_id += 1
	tick_accumulator = 0
	if spatial_menu != null:
		spatial_menu.cancel()
	if not _finish_stroke(true, true):
		persistence_ok = false
		message.text = "Cannot finish interruption safely; reopen before playing."
		return
	# Pause the live authority, even while the display shows a historical breach.
	var live: Dictionary = JSON.parse_string(game.snapshot_json())
	if persistence_ok and _active_session(live) and not live.paused:
		var error := game.action("pause")
		_refresh()
		if not error.is_empty():
			persistence_ok = false
			message.text = "Cannot persist interruption pause; reopen before playing: " + error
			return
	message.text = reason + " Recover input, then choose Resume."

func _observe_xr_input(available: bool) -> void:
	var was_available := xr_input_available
	xr_input_available = available
	if not available and persistence_ok:
		var live: Dictionary = JSON.parse_string(game.snapshot_json())
		if was_available or (_active_session(live) and not live.paused):
			_interrupt_play("XR input unavailable; training paused.")

func _xr_session_interrupted() -> void:
	_observe_xr_input(false)

func _notification(what: int) -> void:
	if not is_instance_valid(message) or pose_replay_requested or walkthrough_requested or provider_session_requested:
		return
	if what in [NOTIFICATION_APPLICATION_FOCUS_OUT, NOTIFICATION_APPLICATION_PAUSED] and application_focused:
		application_focused = false
		xr_input_available = false
		_interrupt_play("Application lost focus; training paused.")
	elif what in [NOTIFICATION_APPLICATION_FOCUS_IN, NOTIFICATION_APPLICATION_RESUMED]:
		application_focused = true

func _action(action: String) -> void:
	if action in ["begin", "resume"] and (not application_focused or (xr_active and not xr_input_available)):
		message.text = "Restore application focus and tracked XR input before starting or resuming."
		return
	if not _finish_stroke(action in ["pause", "concede", "begin", "rematch", "practice"]): return
	if action in ["review_before", "review_after"]:
		breach_review = JSON.parse_string(game.breach_review_json())
		if breach_review.is_empty():
			message.text = "Finish a duel by breaching a circle before reviewing the decisive hit."
			return
		review_active = true
		review_after = action == "review_after"
		_refresh()
		return
	review_active = false
	if action == "return_live":
		_refresh()
		return
	if not persistence_ok:
		return
	var before: Dictionary = JSON.parse_string(game.snapshot_json())
	var error := game.prepare_training(lifecycle.preparation_seconds()) if training_mode and action in ["begin", "rematch"] else game.action(action)
	_refresh()
	if training_mode and (before.paused != state.paused or before.training.stage != state.training.stage): tick_accumulator = 0
	if not error.is_empty():
		message.text = error

func start_packaged_models(helper: String, config: String) -> void:
	# Diagnostic and replay paths never start an ordinary provider worker.
	if not persistence_ok or training_smoke or provider_session_requested or walkthrough_requested or pose_replay_requested or spatial_preview_requested or _capture_requested() or "--smoke" in OS.get_cmdline_user_args(): return
	managed_models = true
	managed_helper = helper
	managed_config = config
	# Use accepted-history conversation for the app's post-duel reflection.
	if not campaign_dialogue:
		rival_conversation = true
		game.set_rival_conversation(true)
	_reconnect_models()

func _reconnect_models() -> void:
	if not managed_models or not persistence_ok: return
	var error := game.start_model_worker(managed_helper, managed_config)
	if not error.is_empty():
		models_status.text = error
		models_status.visible = true
		models_reconnect.visible = true
		return
	managed_state = "starting"
	models_status.text = "Starting model worker…"
	models_status.visible = true
	models_reconnect.visible = false

func _poll_managed_models() -> void:
	var parsed = JSON.parse_string(game.model_worker_status_json())
	if not parsed is Dictionary or parsed.is_empty(): return
	var worker: Dictionary = parsed
	var next: String = worker.get("state", "stopped")
	models_status.text = str(worker.get("message", "Model worker unavailable."))
	models_reconnect.visible = next not in ["ready", "starting"]
	models_toggle.disabled = next != "ready"
	if next != managed_state:
		var error := game.set_ai_enabled(next == "ready")
		if not error.is_empty():
			persistence_ok = false
			models_status.text = "Cannot synchronize model state; reopen after resolving storage."
		models_toggle.set_pressed_no_signal(next == "ready" and error.is_empty())
		managed_state = next
		_refresh()

func _process(delta: float) -> void:
	# Supervision continues while focus/training is paused.
	if managed_models:
		managed_poll += delta
		if managed_poll >= 0.25:
			managed_poll = 0
			_poll_managed_models()
	if lifecycle != null: lifecycle.animate(state)
	if training_smoke: return
	if session_diagnostics.active: session_diagnostics.frame(Time.get_ticks_usec(), xr_active)
	if provider_session_requested:
		if provider_session == null: return
		provider_session.advance(self)
		# Intentionally continue through ordinary polling/ticking/scheduling below.
	if walkthrough_requested:
		if walkthrough != null:
			walkthrough.advance(self)
		return
	if pose_replay_requested:
		if pose_replay != null:
			pose_replay.advance(self, delta, pose_replay_fast)
		return
	if state.is_empty() or not persistence_ok or not application_focused:
		tick_accumulator = 0
		return
	if xr_active:
		_update_hand()
		if not persistence_ok:
			return
	if review_active:
		return
	if drawing and tool != 6:
		chunk_elapsed += delta
		if chunk_elapsed >= 0.05 and not stroke.is_empty():
			_flush_stroke(false)
	ai_poll_accumulator += delta
	if ai_poll_accumulator >= 0.25:
		ai_poll_accumulator = 0
		if not state.pending_ai.is_empty():
			var ai_error := game.poll_ai()
			if not ai_error.is_empty():
				persistence_ok = false
				_refresh()
				message.text = "AI synchronization failed; reopen the laboratory: " + ai_error
				return
			_refresh()
	var ticking: bool = state.phase == "Dueling"
	if training_mode: ticking = state.training.stage in ["Preparation", "RivalTurn", "Resolution"]
	if not ticking or state.paused:
		tick_accumulator = 0
		return
	if training_mode and delta > 0.5:
		_interrupt_play("Application stalled or suspended; training paused.")
		return
	tick_accumulator += delta if training_mode else minf(delta, 0.25)
	if tick_accumulator >= 0.1:
		var ticks := mini(int(tick_accumulator * 60), 15)
		tick_accumulator -= ticks / 60.0
		var previous_stage: String = (str(state.training.stage) if state.get("training") != null else "")
		var error := game.advance(ticks)
		var now: Dictionary = JSON.parse_string(game.snapshot_json())
		if training_mode and previous_stage == "Preparation" and now.training.stage != "Preparation":
			# The authority already closed the paid contact; discard only its local preview.
			drawing = false
			stroke_blocked = true
			last_input_valid = false
			stroke.clear()
			_clear(preview)
		_refresh()
		if not error.is_empty():
			message.text = error
		if state.phase == "Dueling":
			var rival_error := game.rival_turn()
			_refresh()
			if not rival_error.is_empty():
				message.text = rival_error

func _prepare_xr_transition() -> bool:
	if not _finish_stroke(true, true):
		return false
	frame_id += 1
	if spatial_menu != null:
		spatial_menu.cancel()
	return true

func _connect_xr_lifecycle(interface: OpenXRInterface) -> void:
	for signal_name in ["session_visible", "session_synchronized", "session_stopping", "session_loss_pending", "instance_exiting", "pose_recentered"]:
		if not interface.is_connected(signal_name, _xr_session_interrupted):
			interface.connect(signal_name, _xr_session_interrupted)

func _enable_xr() -> void:
	if pose_replay_requested or xr_active:
		return
	if not _prepare_xr_transition():
		return
	var interface := XRServer.find_interface("OpenXR") as OpenXRInterface
	if interface == null or (not interface.is_initialized() and not interface.initialize()):
		message.text = "No OpenXR runtime available. Desktop drawing remains available."
		return
	xr_interface = interface
	_connect_xr_lifecycle(interface)
	xr_origin = XROrigin3D.new()
	add_child(xr_origin)
	xr_camera = XRCamera3D.new()
	xr_origin.add_child(xr_camera)
	xr_camera.current = true
	get_viewport().use_xr = true
	xr_active = true
	_reset_xr_placement()
	_enable_spatial_menu()
	_update_help()

func _reset_xr_placement() -> void:
	# A desktop preview reference is not an XR tracking-space reference.
	placement_initialized = false
	placement_origin = Vector3.ZERO
	placement_forward = Vector3.FORWARD
	placement_distance = 1.1
	placement_drop = 0.75
	placement_yaw = 0
	board_height = 0.75
	arena.global_transform = Transform3D(Basis.IDENTITY, Vector3(0, board_height, -1.0))
	_update_placement_ui()

func _update_placement_ui() -> void:
	placement_panel.visible = spatial_menu != null and not pose_replay_requested
	for button in placement_buttons:
		button.disabled = not placement_initialized or not persistence_ok
	placement_label.text = "Place the virtual slate first, then adjust height, reach and heading."
	if placement_initialized:
		placement_label.text = "Manual: %.2f m below initial view · near circle %.2f m ahead · turn %.0f°\nThis placement is for this session; it is not attached to a physical surface." % [placement_drop, placement_distance - 0.75, rad_to_deg(placement_yaw)]

func _recenter_slate() -> void:
	if pose_replay_requested or not persistence_ok or not application_focused:
		return
	if xr_active and not xr_input_available:
		message.text = "Restore tracked XR input before placing the slate."
		return
	var reference := xr_camera.global_transform if xr_active and is_instance_valid(xr_camera) else camera.global_transform
	_place_slate_from(reference)

func _place_slate_from(reference: Transform3D) -> bool:
	if not reference.origin.is_finite() or not reference.basis.z.is_finite():
		return false
	var forward := -reference.basis.z
	forward.y = 0
	if forward.length() < 0.05:
		message.text = "Look forward before placing the slate."
		return false
	forward = forward.normalized()
	if not _apply_slate_placement(reference.origin, forward, 1.1, 0.75, 0.0):
		return false
	placement_initialized = true
	_update_placement_ui()
	return true

func _nudge_slate(action: String) -> void:
	if not placement_initialized or pose_replay_requested or not persistence_ok or not application_focused:
		return
	if xr_active and not xr_input_available:
		message.text = "Restore tracked XR input before adjusting the slate."
		return
	var distance := placement_distance
	var drop := placement_drop
	var yaw := placement_yaw
	match action:
		"raise": drop -= 0.025
		"lower": drop += 0.025
		"near": distance -= 0.05
		"far": distance += 0.05
		"left": yaw += deg_to_rad(5)
		"right": yaw -= deg_to_rad(5)
		_: return
	_apply_slate_placement(placement_origin, placement_forward, clampf(distance, 0.85, 1.6), clampf(drop, 0.2, 1.25), clampf(yaw, -PI/4, PI/4))

func _apply_slate_placement(origin: Vector3, forward: Vector3, distance: float, drop: float, yaw: float) -> bool:
	if pose_replay_requested or not persistence_ok or not origin.is_finite() or not forward.is_finite() or not Vector3(distance, drop, yaw).is_finite():
		return false
	var basis := Basis(Vector3.UP, atan2(-forward.x, -forward.z) + yaw)
	# Turn around the near circle marker so heading changes preserve its reach.
	var pivot := origin + forward * (distance - 0.75) - Vector3.UP * drop
	var desired := Transform3D(basis, pivot - basis * Vector3(0, 0, 0.75))
	if desired != arena.global_transform:
		_interrupt_play("Slate placement changed; training paused.")
		if not persistence_ok:
			return false
		arena.global_transform = desired
		board_height = desired.origin.y
	placement_origin = origin
	placement_forward = forward
	placement_distance = distance
	placement_drop = drop
	placement_yaw = yaw
	_update_placement_ui()
	message.text = "Slate placed. Check height and reach; resume paused training when ready."
	return true

func _enable_spatial_menu() -> void:
	if spatial_menu != null or pose_replay_requested:
		return
	spatial_menu = SpatialMenu.new()
	arena.add_child(spatial_menu)
	spatial_menu.position = Vector3(-0.6, 0.6, 0.45)
	spatial_menu.configure(ui_panel)
	desktop_scroll.visible = false
	_update_placement_ui()
	if spatial_preview_requested:
		camera.position = Vector3(0.6, 1.1, 1.65)
		camera.look_at(arena.global_position + Vector3(-0.3, 0.35, 0.3))

func _consume_tracked_hand(world_position: Vector3, time_us: int, input_frame: int, tracked: bool, engaged: bool = true, chalk_tracking: bool = true, chalk_engaged: bool = true) -> bool:
	if spatial_menu != null:
		var packet := spatial_menu.sample(world_position, time_us, input_frame, tracked, engaged)
		if packet.capture:
			pinch_gate.reset()
			# Interrupt the chalk tracker and cancel local/persisted contact before a GUI action.
			if not _consume_hand_update(game.finger_sample(arena.to_local(world_position), time_us, input_frame, false, false)):
				return false
			if (drawing or state.get("pending_stroke") != null) and not _finish_stroke(true, true):
				return false
		spatial_menu.dispatch(packet)
		if packet.capture:
			return true
	if inspect_mode:
		var local := arena.to_local(world_position)
		_pick_inspection(Vector2(local.x, -local.z) if tracked and local.is_finite() and absf(local.y) <= 0.035 else Vector2(INF, INF))
		return _consume_hand_update(game.finger_sample(local, time_us, input_frame, false, false))
	if review_active:
		return _consume_hand_update(game.finger_sample(arena.to_local(world_position), time_us, input_frame, false, false))
	return _consume_hand_update(game.finger_sample(arena.to_local(world_position), time_us, input_frame, tracked and chalk_tracking, engaged and chalk_engaged))

func _route_menu_mouse(event: InputEvent) -> bool:
	if not event is InputEventMouseMotion and not event is InputEventMouseButton:
		return false
	if event is InputEventMouseButton:
		if event.button_index != MOUSE_BUTTON_LEFT:
			return false
		preview_mouse_down = event.pressed
	var origin := camera.project_ray_origin(event.position)
	var direction := camera.project_ray_normal(event.position)
	var plane := Plane(spatial_menu.global_transform.basis.z, spatial_menu.global_position)
	var hit = plane.intersects_ray(origin, direction)
	var point: Vector3 = hit if hit != null else Vector3.ZERO
	var packet := spatial_menu.sample(point, Time.get_ticks_usec(), frame_id, hit != null, preview_mouse_down, false)
	if packet.capture:
		if not _finish_stroke(true, true):
			return true
	spatial_menu.dispatch(packet)
	return packet.capture

func _update_hand() -> void:
	var hand := XRServer.get_tracker("/user/hand_tracker/right") as XRHandTracker
	var tracked := false
	var position := Vector3.ZERO
	if hand != null and hand.has_tracking_data:
		var flags := hand.get_hand_joint_flags(XRHandTracker.HAND_JOINT_INDEX_FINGER_TIP)
		tracked = (flags & XRHandTracker.HAND_JOINT_FLAG_POSITION_TRACKED) != 0
		if tracked:
			var joint := hand.get_hand_joint_transform(XRHandTracker.HAND_JOINT_INDEX_FINGER_TIP)
			position = xr_origin.global_transform * joint.origin
	var session_ready := xr_interface != null and xr_interface.get_session_state() == OpenXRInterface.SESSION_STATE_FOCUSED
	var tracking_ready := xr_interface != null and xr_interface.get_tracking_status() in [XRInterface.XR_NORMAL_TRACKING, XRInterface.XR_UNKNOWN_TRACKING]
	var available := application_focused and session_ready and tracking_ready and tracked and position.is_finite()
	_consume_xr_hand(position, Time.get_ticks_usec(), available)

func _set_engagement(index: int) -> void:
	if index not in [0, 1] or not persistence_ok or pose_replay_requested:
		engagement_picker.select(1 if offhand_pinch else 0)
		return
	if offhand_pinch == (index == 1):
		return
	_interrupt_play("XR chalk engagement changed.")
	if persistence_ok:
		offhand_pinch = index == 1
		offhand_available = not offhand_pinch
	_refresh()

func _offhand_state(time_us: int) -> Dictionary:
	if not offhand_pinch:
		return {"available": true, "engaged": true}
	var hand := XRServer.get_tracker("/user/hand_tracker/left") as XRHandTracker
	var valid := hand != null and hand.has_tracking_data
	var index := Vector3.ZERO
	var thumb := Vector3.ZERO
	if valid:
		var required := XRHandTracker.HAND_JOINT_FLAG_POSITION_TRACKED | XRHandTracker.HAND_JOINT_FLAG_POSITION_VALID
		valid = (hand.get_hand_joint_flags(XRHandTracker.HAND_JOINT_INDEX_FINGER_TIP) & required) == required and (hand.get_hand_joint_flags(XRHandTracker.HAND_JOINT_THUMB_TIP) & required) == required
		index = hand.get_hand_joint_transform(XRHandTracker.HAND_JOINT_INDEX_FINGER_TIP).origin
		thumb = hand.get_hand_joint_transform(XRHandTracker.HAND_JOINT_THUMB_TIP).origin
	return pinch_gate.sample(index, thumb, time_us, frame_id, valid)

func _consume_xr_hand(position: Vector3, time_us: int, right_available: bool) -> bool:
	if not right_available:
		pinch_gate.reset()
	var gate := _offhand_state(time_us) if right_available else {"available": not offhand_pinch, "engaged": not offhand_pinch}
	offhand_available = gate.available
	var available: bool = right_available and gate.available
	session_diagnostics.input_sample(time_us, frame_id, available)
	_observe_xr_input(available)
	if not persistence_ok:
		return false
	if available and not placement_initialized and is_instance_valid(xr_camera):
		_place_slate_from(xr_camera.global_transform)
	# Right-hand menu contact remains usable if the experimental offhand gate is unavailable.
	var accepted := _consume_tracked_hand(position, time_us, frame_id, right_available, true, gate.available, gate.engaged)
	_update_engagement_hint()
	return accepted

func _update_engagement_hint() -> void:
	engagement_hint.visible = offhand_pinch
	if not offhand_available:
		engagement_hint.text = "Hand input unavailable. Restore tracking or choose near-surface mode."
	elif not pinch_gate.armed:
		engagement_hint.text = "Open left thumb and index to arm chalk; then pinch to draw."
	elif pinch_gate.held:
		engagement_hint.text = "Chalk engaged. Lift the right fingertip or release the left pinch to finish."
	else:
		engagement_hint.text = "Ready. Pinch left thumb/index and touch the slate with the right index."

func _consume_hand_update(update: Dictionary) -> bool:
	session_diagnostics.contact(update)
	if update.get("lifted", false):
		if not _finish_stroke(update.get("cancelled", false), true):
			return false
	if update.has("point"):
		if update.get("begins", false):
			if not _begin_contact():
				return false
		return _append_point(update.point)
	return true

func _smoke() -> void:
	assert(state.phase == "Preparing")
	# Repeated UI activation after export auto-start must not create another XR rig.
	var children_before := get_child_count()
	xr_active = true
	_enable_xr()
	assert(get_child_count() == children_before)
	xr_active = false
	var contact := game.finger_sample(Vector3(0, 0, 0.75), 1, 1, true, true)
	assert(contact.get("begins", false))
	_append_point(contact.point)
	contact = game.finger_sample(Vector3(0.01, 0, 0.75), 10001, 1, true, true)
	_append_point(contact.point)
	assert(_flush_stroke(false))
	var paid_chalk: int = state.player.chalk
	assert(paid_chalk < 20000 and state.pending_stroke != null)
	var dropout := game.finger_sample(Vector3.ZERO, 20001, 1, false, true)
	assert(dropout.get("cancelled", false) and dropout.get("lifted", false))
	_finish_stroke(dropout.cancelled, true)
	assert(state.pending_stroke == null and state.player.defense == null)
	assert(state.player.chalk == paid_chalk and state.last_stroke.size() == 2)
	# Switching from pointer to XR must cancel recovered/pending contact before poses move.
	assert(game.append_stroke(0, PackedVector2Array([Vector2(0, -0.75), Vector2(0.01, -0.75)]), false).is_empty())
	_refresh()
	var transition_paid: int = state.player.chalk
	var old_frame := frame_id
	assert(_prepare_xr_transition())
	assert(frame_id == old_frame + 1 and state.pending_stroke == null)
	assert(state.player.chalk == transition_paid and state.player.defense == null)
	assert(game.action("refill").is_empty())
	_refresh()
	# Reach the real point limit while the hand tracker still reports continuous contact.
	assert(game.finger_sample(Vector3(0, 0, 0.75), 30001, 1, true, true).get("begins", false))
	var bounded := PackedVector2Array()
	for i in range(64):
		bounded.append(Vector2(0.002 * (i % 2), -0.75))
	for _i in range(63):
		assert(game.append_stroke(0, bounded, false).is_empty())
	for point in bounded:
		_append_point(point)
	assert(stroke_blocked and state.pending_stroke == null and state.last_stroke.size() == 4096)
	_finish_stroke() # The same finishing path used by a tool shortcut must keep the contact blocked.
	assert(stroke_blocked)
	_consume_hand_update(game.finger_sample(Vector3(0.01, 0, 0.75), 40001, 1, true, true))
	assert(stroke.is_empty() and state.pending_stroke == null)
	_consume_hand_update(game.finger_sample(Vector3(0.01, 0, 0.75), 50001, 1, true, false))
	assert(not stroke_blocked)
	_consume_hand_update(game.finger_sample(Vector3(0.02, 0, 0.75), 60001, 1, true, true))
	assert(_flush_stroke(false) and state.pending_stroke != null)
	_finish_stroke(true, true)
	assert(game.action("refill").is_empty())
	_refresh()
	var points := PackedVector2Array()
	for i in range(193):
		var angle := TAU * i / 192.0
		points.append(Vector2(cos(angle), sin(angle)) * 0.32 + Vector2(0, -0.75))
	# Pause cancels even a fully drawn recognizable circle that has not been explicitly completed.
	_begin_contact()
	for point in points:
		_append_point(point)
	_action("pause")
	assert(state.paused and state.pending_stroke == null and state.player.defense == null)
	assert(state.player.chalk < 20000)
	_finish_stroke(true, true) # Actual contact release.
	_action("resume")
	_action("refill")
	# Exercise the real presentation path: chalk is spent before a circle activates.
	_begin_contact()
	for i in range(points.size()):
		_append_point(points[i])
		if i == 63:
			assert(state.player.chalk < 20000 and state.player.defense == null)
	_finish_stroke(false, true)
	assert(state.player.defense != null and state.pending_stroke == null)
	assert(game.draw_stroke(1, PackedVector2Array([Vector2(0, -1.07), Vector2(0, -0.43)])).is_empty())
	var scout := PackedVector2Array([Vector2(0, -0.39), Vector2(0.04, -0.43), Vector2(0, -0.47), Vector2(-0.04, -0.43), Vector2(0, -0.39)])
	assert(game.draw_stroke(5, scout).is_empty())
	_refresh()
	assert(state.chalklings.size() == 1 and state.chalklings[0].mode.has("Bound"))
	assert(game.action("scouts_hold").is_empty())
	assert(game.action("scouts_attack").is_empty())
	assert(game.action("begin").is_empty())
	assert(game.advance(60).is_empty())
	_refresh()
	assert(state.phase == "Dueling")
	assert(state.player.defense != null)
	for _index in range(6):
		assert(game.draw_stroke(4, _wave_fixture(true)).is_empty())
		assert(game.advance(60).is_empty())
		_refresh()
		if state.phase == "Won":
			break
	assert(state.phase == "Won")
	_action("review_before")
	assert(review_active and state.phase == "Dueling")
	assert(breach_review.before_resistance > 0)
	_action("review_after")
	assert(state.phase == "Won")
	_action("rematch")
	_refresh()
	assert(state.phase == "Preparing" and state.memory.encounters == 1)
	assert(state.chalklings.is_empty())
	assert(game.draw_stroke(0, points).is_empty())
	assert(game.action("begin").is_empty())
	_refresh()
	var next_attack: int = state.next_projectile_id
	tool = 4
	_begin_contact()
	for point in _wave_fixture(true):
		_append_point(point)
	_action("concede")
	assert(state.next_projectile_id == next_attack) # No wave activates before conceding.
	_finish_stroke(true, true)
	tool = 0
	_refresh()
	assert(state.phase == "Lost" and state.memory.encounters == 2)
	assert(state.memory.last_breached_arc == null)
	assert(game.action("refill").is_empty())
	assert(game.action("rematch").is_empty())
	_refresh()
	assert(state.phase == "Preparing")
	var marks_before := marks.get_child_count()
	var chalk_before: int = state.player.chalk
	assert(game.draw_stroke(0, PackedVector2Array([Vector2(0, -0.75), Vector2(0.1, -0.75)])).is_empty())
	_refresh()
	assert(state.player.defense == null and state.player.chalk < chalk_before)
	assert(marks.get_child_count() > marks_before, "Unrecognized deposited chalk must stay visible")
	_smoke_engagement()
	_smoke_slate_placement()
	_smoke_arc_inspection()
	_smoke_tracking_pause()
	await _smoke_spatial_menu()
	_smoke_simple_boundary()
	await _smoke_source_bindings()
	_smoke_loadout()
	_smoke_progression()
	_smoke_campaign_dialogue()
	_smoke_rival_conversation()
	print("RITHMATICS_SMOKE_OK phase=", state.phase, " revision=", state.revision)
	get_tree().quit()

func _smoke_source_bindings() -> void:
	var laboratory := game
	var previous_tool := tool
	game = RithmaticsGame.new()
	add_child(game)
	_refresh()
	binding_picker.item_selected.emit(1)
	assert(state.binding_pattern == "Two" and binding_picker.selected == 1)
	assert(not game.tool_available(1) and game.tool_available(7))
	assert(not game.select_binding_pattern(4).is_empty())
	var points := PackedVector2Array()
	for i in range(193):
		var angle := TAU * i / 192.0
		points.append(Vector2(cos(angle), sin(angle)) * 0.32 + Vector2(0, -0.75))
	tool = 0
	_begin_contact()
	for point in points: _append_point(point)
	assert(_finish_stroke(false, true))
	assert(state.player.defense.binding.axis == null and state.player.defense.braces.is_empty())
	assert(binding_picker.disabled)
	var center := Vector2(state.player.defense.center[0], state.player.defense.center[1])
	var anchor: Vector2 = center + Vector2.RIGHT * state.player.defense.radius
	var scout: Vector2 = anchor + Vector2.RIGHT * 0.08
	assert(game.draw_stroke(5, PackedVector2Array([scout + Vector2(0.04, 0), scout + Vector2(0, 0.04), scout - Vector2(0.04, 0), scout - Vector2(0, 0.04), scout + Vector2(0.04, 0)])).is_empty())
	_refresh()
	assert(not state.chalklings[0].mode.has("Bound"))
	tool = 7
	tool_picker.select(7)
	_begin_contact()
	_append_point(anchor)
	_append_point(scout - Vector2.RIGHT * 0.04)
	var paid: int = state.player.chalk
	assert(_finish_stroke(false, true))
	assert(state.player.chalk < paid and state.chalklings[0].mode.has("Bound"))
	assert(state.player.defense.binding.links.size() == 1 and state.braces == 0)
	var linked: String = game.snapshot_json()
	var guide_count := marks.get_child_count()
	tool = 5
	_refresh()
	assert(marks.get_child_count() == guide_count - 4) # Two blue crosses are view-only guides.
	assert(game.snapshot_json() == linked)
	tool = 7
	var bad: Vector2 = center + Vector2.UP * state.player.defense.radius
	assert(game.append_stroke(7, PackedVector2Array([bad, bad + Vector2.UP * 0.07]), true).is_empty())
	_refresh()
	assert(state.player.defense.arcs.any(func(arc: Dictionary): return arc.get("weak_junction", false)))
	inspect_toggle.button_pressed = true
	_pick_inspection(bad)
	assert(inspect_label.text.contains("junction"))
	await get_tree().process_frame
	var before_scroll: String = game.snapshot_json()
	desktop_scroll.scroll_vertical = 10000
	await get_tree().process_frame
	assert(desktop_scroll.scroll_vertical > 0 and game.snapshot_json() == before_scroll)
	desktop_scroll.scroll_vertical = 0
	assert(game.action("ask_sera").is_empty())
	_refresh()
	assert(state.pending_ai[0].observation.dialogue_context.catalog_version == "binding-review-v1")
	game.free()
	game = laboratory
	tool = previous_tool
	inspect_mode = false
	inspect_toggle.set_pressed_no_signal(false)
	inspected_arc = -1
	_refresh()
	print("RITHMATICS_SOURCE_BINDING_OK")

func _smoke_engagement() -> void:
	var laboratory := game
	var original_mode := offhand_pinch
	var original_available := xr_input_available
	var original_tool := tool
	var old_left := XRServer.get_tracker("/user/hand_tracker/left")
	var left := XRHandTracker.new()
	left.name = "/user/hand_tracker/left"
	left.has_tracking_data = true
	var flags := XRHandTracker.HAND_JOINT_FLAG_POSITION_VALID | XRHandTracker.HAND_JOINT_FLAG_POSITION_TRACKED
	for joint in [XRHandTracker.HAND_JOINT_INDEX_FINGER_TIP, XRHandTracker.HAND_JOINT_THUMB_TIP]:
		left.set_hand_joint_flags(joint, flags)
	left.set_hand_joint_transform(XRHandTracker.HAND_JOINT_INDEX_FINGER_TIP, Transform3D.IDENTITY)
	XRServer.add_tracker(left)
	var baseline := ""
	tool = 0
	for mode in [0, 1]:
		game = RithmaticsGame.new()
		add_child(game)
		xr_input_available = false
		offhand_pinch = false
		pinch_gate.reset()
		_refresh()
		engagement_picker.item_selected.emit(mode)
		assert(offhand_pinch == (mode == 1))
		var clock := 10000
		var first := arena.to_global(Vector3(0.32, 0, 0.75))
		left.set_hand_joint_transform(XRHandTracker.HAND_JOINT_THUMB_TIP, Transform3D(Basis.IDENTITY, Vector3(0.02, 0, 0)))
		if mode == 1:
			# Inactive right/session input must not pre-arm the offhand in preparation.
			left.set_hand_joint_transform(XRHandTracker.HAND_JOINT_THUMB_TIP, Transform3D(Basis.IDENTITY, Vector3(0.05, 0, 0)))
			assert(_consume_xr_hand(first, clock, false))
			clock += 10000
			left.set_hand_joint_transform(XRHandTracker.HAND_JOINT_THUMB_TIP, Transform3D(Basis.IDENTITY, Vector3(0.02, 0, 0)))
			assert(_consume_xr_hand(first, clock, false))
			clock += 10000
			assert(_consume_xr_hand(first, clock, true))
			assert(not drawing and state.player.chalk == 20000) # Already pinched never auto-arms.
			clock += 10000
			left.set_hand_joint_transform(XRHandTracker.HAND_JOINT_THUMB_TIP, Transform3D(Basis.IDENTITY, Vector3(0.05, 0, 0)))
			assert(_consume_xr_hand(first, clock, true))
			left.set_hand_joint_transform(XRHandTracker.HAND_JOINT_THUMB_TIP, Transform3D(Basis.IDENTITY, Vector3(0.02, 0, 0)))
		for i in range(193):
			clock += 10000
			var angle := TAU * i / 192.0
			var point := arena.to_global(Vector3(cos(angle) * 0.32, 0, 0.75 - sin(angle) * 0.32))
			assert(_consume_xr_hand(point, clock, true))
			if i % 8 == 0:
				assert(_flush_stroke(false))
		assert(state.pending_stroke != null and state.player.defense == null)
		clock += 10000
		left.set_hand_joint_transform(XRHandTracker.HAND_JOINT_THUMB_TIP, Transform3D(Basis.IDENTITY, Vector3(0.05, 0, 0)))
		var lift := first if mode == 1 else first + arena.global_basis.y * 0.06
		assert(_consume_xr_hand(lift, clock, true))
		assert(state.pending_stroke == null and state.player.defense != null)
		if mode == 0:
			baseline = game.snapshot_json()
		else:
			assert(game.snapshot_json() == baseline) # Same geometry and chalk; only engagement differs.
			assert(game.action("begin").is_empty())
			_refresh()
			tool = 4
			left.set_hand_joint_transform(XRHandTracker.HAND_JOINT_THUMB_TIP, Transform3D(Basis.IDENTITY, Vector3(0.02, 0, 0)))
			for i in range(20):
				clock += 10000
				assert(_consume_xr_hand(arena.to_global(Vector3(i * 0.003, 0, 0.75)), clock, true))
			assert(_flush_stroke(false))
			var spent: int = state.player.chalk
			left.has_tracking_data = false
			assert(_consume_xr_hand(first, clock + 10000, true))
			assert(state.paused and state.pending_stroke == null and state.player.chalk == spent)
			assert(engagement_hint.text.contains("unavailable"))
			_refresh()
			assert(engagement_hint.text.contains("unavailable"))
			left.has_tracking_data = true
			assert(_consume_xr_hand(first, clock + 20000, true))
			assert(not drawing) # Reacquisition while still pinched needs open then close.
			engagement_picker.item_selected.emit(0)
			assert(not offhand_pinch and state.paused)
		game.free()
	# Hysteresis and discontinuities independently exercise the native gate's policy.
	var gate := PinchGate.new()
	assert(not gate.sample(Vector3.ZERO, Vector3(0.05, 0, 0), 10000, 1, true).engaged)
	assert(gate.sample(Vector3.ZERO, Vector3(0.02, 0, 0), 20000, 1, true).engaged)
	assert(gate.sample(Vector3.ZERO, Vector3(0.03, 0, 0), 30000, 1, true).engaged)
	assert(not gate.sample(Vector3.ZERO, Vector3(0.03, 0, 0), 30000, 1, true).available)
	assert(not gate.sample(Vector3.ZERO, Vector3(0.02, 0, 0), 40000, 1, true).engaged)
	assert(not gate.sample(Vector3.ZERO, Vector3(0.05, 0, 0), 200001, 1, true).available)
	assert(not gate.sample(Vector3.ZERO, Vector3(0.05, 0, 0), 210001, 2, true).available)
	assert(not gate.sample(Vector3(1, 0, 0), Vector3(1.02, 0, 0), 220001, 2, true).available)
	assert(not gate.sample(Vector3(INF, 0, 0), Vector3.ZERO, 230001, 2, true).available)
	var edge := PinchGate.new()
	assert(edge.sample(Vector3.ZERO, Vector3(0.05, 0, 0), 10000, 1, true).available)
	assert(edge.sample(Vector3.ZERO, Vector3(0.02, 0, 0), 160000, 1, true).engaged)
	assert(not edge.sample(Vector3.ZERO, Vector3(0.02, 0, 0), 310001, 1, true).available)
	XRServer.remove_tracker(left)
	if old_left != null:
		XRServer.add_tracker(old_left)
	game = laboratory
	tool = original_tool
	offhand_pinch = original_mode
	xr_input_available = original_available
	pinch_gate.reset()
	_refresh()
	print("RITHMATICS_ENGAGEMENT_OK")

func _smoke_slate_placement() -> void:
	var laboratory := game
	var previous_transform := arena.global_transform
	var previous_height := board_height
	game = RithmaticsGame.new()
	add_child(game)
	_refresh()
	var circle := PackedVector2Array()
	for i in range(193):
		var angle := TAU * i / 192.0
		circle.append(Vector2(cos(angle), sin(angle)) * 0.32 + Vector2(0, -0.75))
	assert(game.draw_stroke(0, circle).is_empty())
	var before := game.snapshot_json()
	var reference := Transform3D(Basis(Vector3.UP, -PI/2), Vector3(2, 1.6, 3))
	var original_frame := frame_id
	assert(_place_slate_from(reference))
	assert(frame_id == original_frame + 1 and game.snapshot_json() == before)
	var expected_pivot := Vector3(2.35, 0.85, 3)
	assert(arena.to_global(Vector3(0, 0, 0.75)).is_equal_approx(expected_pivot))
	_nudge_slate("left")
	assert(arena.to_global(Vector3(0, 0, 0.75)).is_equal_approx(expected_pivot))
	_nudge_slate("raise")
	assert(is_equal_approx(arena.global_position.y, 0.875))
	_nudge_slate("far")
	assert(is_equal_approx(arena.to_global(Vector3(0, 0, 0.75)).x, 2.4))
	assert(game.snapshot_json() == before)
	# Preview calibration cannot leak into a later native XR session.
	_reset_xr_placement()
	assert(not placement_initialized and placement_yaw == 0 and placement_origin == Vector3.ZERO)
	assert(arena.global_transform == Transform3D(Basis.IDENTITY, Vector3(0, 0.75, -1)))
	var xr_reference := Transform3D(Basis.IDENTITY, Vector3(-2, 1.2, 4))
	assert(_place_slate_from(xr_reference))
	assert(placement_initialized and placement_origin == xr_reference.origin)
	assert(arena.to_global(Vector3(0, 0, 0.75)).is_equal_approx(Vector3(-2, 0.45, 3.65)))
	assert(game.snapshot_json() == before)
	_action("begin")
	tool = 4
	_begin_contact()
	for point in _wave_fixture(true): _append_point(point)
	assert(_flush_stroke(false))
	var chalk: int = state.player.chalk
	var projectiles: int = state.next_projectile_id
	_nudge_slate("lower")
	assert(state.paused and state.pending_stroke == null and state.player.chalk == chalk)
	assert(state.next_projectile_id == projectiles)
	var paused := game.snapshot_json()
	for _i in range(100):
		_nudge_slate("left")
		_nudge_slate("raise")
		_nudge_slate("near")
	assert(is_equal_approx(placement_yaw, PI/4) and is_equal_approx(placement_drop, 0.2) and is_equal_approx(placement_distance, 0.85))
	for _i in range(100):
		_nudge_slate("right")
		_nudge_slate("lower")
		_nudge_slate("far")
	assert(is_equal_approx(placement_yaw, -PI/4) and is_equal_approx(placement_drop, 1.25) and is_equal_approx(placement_distance, 1.6))
	var boundary_frame := frame_id
	_nudge_slate("far")
	assert(frame_id == boundary_frame and game.snapshot_json() == paused)
	var stable := arena.global_transform
	assert(not _place_slate_from(Transform3D(Basis(Vector3.RIGHT, PI/2), Vector3.ZERO)))
	assert(not _place_slate_from(Transform3D(Basis.IDENTITY, Vector3(NAN, 0, 0))))
	assert(arena.global_transform == stable and game.snapshot_json() == paused)
	# Boundary samples still resolve to the same logical drawing after render placement.
	var local := Vector3(0.2, 0, 0.75)
	assert(arena.to_local(arena.to_global(local)).is_equal_approx(local))
	game.free()
	game = laboratory
	arena.global_transform = previous_transform
	board_height = previous_height
	placement_initialized = false
	placement_distance = 1.1
	placement_drop = 0.75
	placement_yaw = 0
	tool = 0
	_refresh()
	print("RITHMATICS_SLATE_PLACEMENT_OK")

func _smoke_arc_inspection() -> void:
	# Inspect accepted historical damage, keeping the current live authority untouched.
	var live := game.snapshot_json()
	_action("review_before")
	assert(review_active)
	inspect_toggle.button_pressed = true
	assert(inspect_mode)
	var actor: String = "player" if breach_review.actor == "Player" else "rival"
	var point := Vector2(breach_review.impact_point[0], breach_review.impact_point[1])
	_pick_inspection(point)
	assert(inspected_actor == actor and inspected_arc == int(breach_review.arc))
	assert(inspect_label.text.contains("REPLAY") and inspect_label.text.contains("intact"))
	_action("review_after")
	assert(inspect_label.text.contains("BREACHED"))
	assert(game.snapshot_json() == live)
	_action("return_live")
	_pick_inspection(Vector2(INF, INF))
	assert(inspected_arc == -1)
	inspect_toggle.button_pressed = false
	# Enabling inspection cancels paid contact without completing an attack.
	var laboratory := game
	game = RithmaticsGame.new()
	add_child(game)
	_refresh()
	assert(game.append_stroke(0, PackedVector2Array([Vector2.ZERO, Vector2(0.1, 0)]), false).is_empty())
	_refresh()
	var paid: int = state.player.chalk
	inspect_toggle.button_pressed = true
	assert(state.pending_stroke == null and state.player.chalk == paid and state.player.defense == null)
	var after_cancel := game.snapshot_json()
	var motion := InputEventMouseMotion.new()
	motion.position = camera.unproject_position(arena.to_global(Vector3(0, 0, 0.75)))
	_unhandled_input(motion)
	assert(_consume_tracked_hand(arena.to_global(Vector3(0, 0, 0.75)), 10000, frame_id, true))
	assert(game.snapshot_json() == after_cancel and not drawing)
	inspect_toggle.button_pressed = false
	_action("rematch")
	var circle := PackedVector2Array()
	for i in range(193):
		var angle := TAU * i / 192.0
		circle.append(Vector2(cos(angle), sin(angle)) * 0.32 + Vector2(0, -0.75))
	assert(game.draw_stroke(0, circle).is_empty())
	_action("begin")
	assert(game.advance(120).is_empty())
	assert(game.advance(60).is_empty())
	assert(game.rival_turn().is_empty())
	assert(game.advance(30).is_empty())
	_refresh()
	var damaged_arc := -1
	for i in range(48):
		if state.player.defense.arcs[i].damage > 0: damaged_arc = i
	assert(damaged_arc >= 0)
	var damage: float = state.player.defense.arcs[damaged_arc].damage
	var remaining: float = state.player.defense.arcs[damaged_arc].remaining
	var center := Vector2(state.player.defense.center[0], state.player.defense.center[1])
	var radius: float = state.player.defense.radius
	var angle := (damaged_arc + 0.5) / 48.0 * TAU
	point = center + Vector2(cos(angle), sin(angle)) * radius
	inspect_toggle.button_pressed = true
	_pick_inspection(point)
	assert(inspected_actor == "player" and inspected_arc == damaged_arc)
	assert(inspect_label.text.contains("damage %.3f" % damage))
	inspect_toggle.button_pressed = false
	var repair := PackedVector2Array()
	for i in range(5):
		var theta := angle + (i - 2) * 0.02
		repair.append(center + Vector2(cos(theta), sin(theta)) * radius)
	assert(game.draw_stroke(2, repair).is_empty())
	_refresh()
	inspect_toggle.button_pressed = true
	_pick_inspection(point)
	assert(state.player.defense.arcs[damaged_arc].damage == damage)
	assert(state.player.defense.arcs[damaged_arc].remaining > remaining)
	assert(inspect_label.text.contains("remaining %.3f" % state.player.defense.arcs[damaged_arc].remaining))
	inspect_toggle.button_pressed = false
	game.free()
	game = laboratory
	_refresh()
	print("RITHMATICS_ARC_INSPECTION_OK")

func _smoke_tracking_pause() -> void:
	var laboratory := game
	game = RithmaticsGame.new()
	add_child(game)
	var save := ""
	for argument in OS.get_cmdline_user_args():
		if argument.begins_with("--smoke-save="):
			save = argument.trim_prefix("--smoke-save=") + ".tracking.json"
	if not save.is_empty():
		assert(game.open_journal(save).is_empty())
	_refresh()
	var circle := PackedVector2Array()
	for i in range(193):
		var angle := TAU * i / 192.0
		circle.append(Vector2(cos(angle), sin(angle)) * 0.32 + Vector2(0, -0.75))
	assert(game.draw_stroke(0, circle).is_empty())
	_action("begin")
	assert(state.phase == "Dueling" and not state.paused)
	# A paid partial contact is cancelled without activation/refund before pause.
	tool = 4
	_begin_contact()
	for point in _wave_fixture(true):
		_append_point(point)
	assert(_flush_stroke(false))
	var chalk: int = state.player.chalk
	var projectile: int = state.next_projectile_id
	var tick: int = state.tick
	var original_frame := frame_id
	xr_active = true
	xr_input_available = true
	_observe_xr_input(false)
	assert(state.paused and state.pending_stroke == null and state.player.chalk == chalk)
	assert(state.next_projectile_id == projectile and frame_id == original_frame + 1)
	var paused_snapshot := game.snapshot_json()
	if not save.is_empty():
		game.free()
		game = RithmaticsGame.new()
		add_child(game)
		assert(game.open_journal(save).is_empty())
		_refresh()
		assert(game.snapshot_json() == paused_snapshot and state.paused)
	_observe_xr_input(false)
	assert(game.snapshot_json() == paused_snapshot) # No repeated pause receipts.
	_action("resume")
	assert(state.paused)
	_observe_xr_input(true)
	assert(state.paused) # Recovery never resumes automatically.
	_action("resume")
	assert(not state.paused)
	# Exercise actual signal wiring without initializing a native session.
	var synthetic_interface := OpenXRInterface.new()
	_connect_xr_lifecycle(synthetic_interface)
	_connect_xr_lifecycle(synthetic_interface)
	for signal_name in ["session_visible", "session_synchronized", "session_stopping", "session_loss_pending", "instance_exiting", "pose_recentered"]:
		assert(synthetic_interface.get_signal_connection_list(signal_name).size() == 1)
		synthetic_interface.emit_signal(signal_name)
		assert(state.paused and not xr_input_available)
		_observe_xr_input(true)
		_action("resume")
		assert(not state.paused)
	synthetic_interface.emit_signal("session_visible")
	assert(state.paused and not xr_input_available)
	xr_active = false
	_notification(NOTIFICATION_APPLICATION_FOCUS_OUT)
	_process(1.0)
	assert(state.tick == tick and state.paused)
	_action("resume")
	assert(state.paused)
	_notification(NOTIFICATION_APPLICATION_FOCUS_IN)
	_process(1.0)
	assert(state.tick == tick and state.paused)
	_action("resume")
	assert(not state.paused)
	_action("concede")
	assert(state.phase == "Lost") # Recovery remains possible without chalk/input.
	# A historical pre-breach display must not trigger repeated live interruptions.
	_action("rematch")
	assert(game.draw_stroke(0, circle).is_empty())
	_action("begin")
	for _i in range(8):
		assert(game.draw_stroke(4, _wave_fixture(true)).is_empty())
		assert(game.advance(42).is_empty())
		_refresh()
		if state.phase != "Dueling": break
	assert(state.phase == "Won")
	_action("review_before")
	assert(review_active and state.phase == "Dueling")
	xr_input_available = false
	var review_frame := frame_id
	var reviewed_snapshot := game.snapshot_json()
	_observe_xr_input(false)
	_observe_xr_input(false)
	assert(frame_id == review_frame and game.snapshot_json() == reviewed_snapshot)
	_action("return_live")
	assert(state.phase == "Won")
	game.free()
	# Failed initial deposition must stop both focus recovery and this XR frame.
	for source in ["focus", "xr"]:
		game = RithmaticsGame.new()
		add_child(game)
		_refresh()
		assert(game.draw_stroke(0, circle).is_empty())
		_action("begin")
		_begin_contact()
		assert(_append_point(Vector2(5, 0)))
		assert(_append_point(Vector2(5.02, 0)))
		var rejected_snapshot := game.snapshot_json()
		if source == "focus":
			_notification(NOTIFICATION_APPLICATION_FOCUS_OUT)
			_notification(NOTIFICATION_APPLICATION_FOCUS_IN)
		else:
			xr_active = true
			xr_input_available = true
			_process(1.0) # No runtime: _update_hand interrupts during this frame.
			xr_active = false
		assert(not persistence_ok and state.pending_stroke == null)
		assert(game.snapshot_json() == rejected_snapshot)
		_process(1.0)
		_action("resume")
		assert(game.snapshot_json() == rejected_snapshot)
		game.free()
		persistence_ok = true # Discard isolated failure; real sessions must reopen.

	game = laboratory
	persistence_ok = true # Discard the failed isolated session; real sessions must reopen.
	tool = 0
	_refresh()
	print("RITHMATICS_TRACKING_PAUSE_OK")

func _find_menu_button(text: String, node: Node = ui_panel) -> Button:
	if node is Button and node.text == text:
		return node
	for child in node.get_children():
		var found := _find_menu_button(text, child)
		if found != null:
			return found
	return null

func _spatial_test_sample(pixel: Vector2, depth: float, clock: int, tracked: bool = true, input_frame: int = 1) -> void:
	assert(_consume_tracked_hand(spatial_menu.pixel_to_world(pixel, depth), clock, input_frame, tracked))

func _smoke_spatial_menu() -> void:
	set_process(false)
	var laboratory := game
	game = RithmaticsGame.new()
	add_child(game)
	var parent := ui_panel.get_parent()
	var old_position := ui_panel.position
	var old_flags := ui_panel.size_flags_horizontal
	_refresh()
	_enable_spatial_menu()
	await get_tree().process_frame
	await get_tree().process_frame
	var clock := 10000
	# Select real loadout dropdown, including its embedded popup.
	var pixel := loadout_picker.get_global_rect().get_center()
	_spatial_test_sample(pixel, 0.01, clock)
	_spatial_test_sample(pixel, 0.06, clock + 10000)
	await get_tree().process_frame
	assert(loadout_picker.get_popup().visible)
	var popup := loadout_picker.get_popup()
	var popup_pixel := Vector2(popup.position) + Vector2(30, popup.size.y * 5.0 / 6.0)
	_spatial_test_sample(popup_pixel, 0.01, clock + 20000)
	_spatial_test_sample(popup_pixel, 0.06, clock + 30000)
	await get_tree().process_frame
	assert(state.player.chalk == 5000 and loadout_picker.selected == 2)
	clock += 40000
	# Real begin/pause/resume/concede/rematch buttons use the normal command path.
	var circle := PackedVector2Array()
	for i in range(193):
		var angle := TAU * i / 192.0
		circle.append(Vector2(cos(angle), sin(angle)) * 0.32 + Vector2(0, -0.75))
	assert(game.draw_stroke(0, circle).is_empty())
	_refresh()
	await get_tree().process_frame
	for text in ["Begin duel", "Pause", "Resume"]:
		pixel = _find_menu_button(text).get_global_rect().get_center()
		_spatial_test_sample(pixel, 0.01, clock)
		_spatial_test_sample(pixel, 0.06, clock + 10000)
		clock += 20000
		await get_tree().process_frame
		if text == "Begin duel": assert(state.phase == "Dueling")
		if text == "Pause": assert(state.paused)
		if text == "Resume": assert(not state.paused)
	# A dropped held press cannot concede or rearm until the finger lifts.
	pixel = _find_menu_button("Concede").get_global_rect().get_center()
	_spatial_test_sample(pixel, 0.01, clock)
	_spatial_test_sample(pixel, 0.01, clock + 10000, false)
	_spatial_test_sample(pixel, 0.01, clock + 20000)
	_spatial_test_sample(pixel, 0.06, clock + 30000)
	assert(state.phase == "Dueling")
	clock += 40000
	# Finite fresh contact after lift can intentionally concede.
	_spatial_test_sample(pixel, 0.01, clock)
	_spatial_test_sample(pixel, 0.06, clock + 10000)
	assert(state.phase == "Lost")
	clock += 20000
	pixel = _find_menu_button("Rematch").get_global_rect().get_center()
	_spatial_test_sample(pixel, 0.01, clock)
	_spatial_test_sample(pixel, 0.06, clock + 10000)
	await get_tree().process_frame
	assert(state.phase == "Preparing" and state.player.chalk == 5000)
	clock += 20000
	# Start chalk through the tracked path; a menu press interrupts, never completes it.
	var board_tip := arena.to_global(Vector3(0, 0, 0.75))
	assert(_consume_tracked_hand(board_tip, clock, 1, true))
	assert(_consume_tracked_hand(board_tip + Vector3(0.02, 0, 0), clock + 10000, 1, true))
	assert(_flush_stroke(false))
	var paid: int = state.player.chalk
	assert(paid < 5000 and state.pending_stroke != null)
	pixel = _find_menu_button("Pause").get_global_rect().get_center()
	_spatial_test_sample(pixel, 0.01, clock + 20000)
	assert(state.pending_stroke == null and state.player.defense == null and state.player.chalk == paid)
	_spatial_test_sample(pixel, 0.06, clock + 30000)
	assert(state.paused)
	# Frame changes and focus loss cancel held controls without changing the domain.
	pixel = _find_menu_button("Resume").get_global_rect().get_center()
	_spatial_test_sample(pixel, 0.01, clock + 40000)
	_spatial_test_sample(pixel, 0.01, clock + 50000, true, 2)
	_spatial_test_sample(pixel, 0.06, clock + 60000, true, 2)
	assert(state.paused)
	_spatial_test_sample(pixel, 0.01, clock + 70000, true, 2)
	_notification(NOTIFICATION_APPLICATION_FOCUS_OUT)
	_notification(NOTIFICATION_APPLICATION_FOCUS_IN)
	assert(state.paused)
	# Stale, out-of-order, nonfinite and jumping tracked contacts never release-click.
	clock += 80000
	for failure in ["gap", "stale", "nan", "jump", "back"]:
		_spatial_test_sample(pixel, 0.06, clock, true, 2)
		_spatial_test_sample(pixel, 0.01, clock + 10000, true, 2)
		if failure == "gap":
			_spatial_test_sample(pixel, 0.01, clock + 200000, true, 2)
		elif failure == "stale":
			_spatial_test_sample(pixel, 0.01, clock + 10000, true, 2)
		elif failure == "nan":
			assert(_consume_tracked_hand(Vector3(NAN, 0, 0), clock + 20000, 2, true))
		elif failure == "jump":
			_spatial_test_sample(pixel + Vector2(-300, 0), 0.01, clock + 20000, true, 2)
		else:
			_spatial_test_sample(pixel, -0.06, clock + 20000, true, 2)
		clock += 210000 if failure == "gap" else 30000
		_spatial_test_sample(pixel, 0.06, clock, true, 2)
		assert(state.paused)
		clock += 10000
	# Open popups also dismiss on interrupted tracking, without selecting an item.
	_action("rematch")
	await get_tree().process_frame
	pixel = loadout_picker.get_global_rect().get_center()
	_spatial_test_sample(pixel, 0.01, clock, true, 2)
	await get_tree().process_frame
	assert(loadout_picker.get_popup().visible)
	_spatial_test_sample(pixel, 0.01, clock + 10000, false, 2)
	assert(not loadout_picker.get_popup().visible and state.player.chalk == 5000)
	_spatial_test_sample(pixel, 0.06, clock + 20000, true, 2)
	clock += 30000
	# Review controls remain operable, while slate contact cannot edit a replay.
	game.queue_free()
	game = laboratory
	_action("review_before")
	assert(review_active)
	await get_tree().process_frame
	var live_before: String = game.snapshot_json()
	assert(_consume_tracked_hand(arena.to_global(Vector3(0, 0, 0.75)), clock, 2, true))
	assert(game.snapshot_json() == live_before)
	pixel = _find_menu_button("Return").get_global_rect().get_center()
	_spatial_test_sample(pixel, 0.01, clock + 10000, true, 2)
	_spatial_test_sample(pixel, 0.06, clock + 20000, true, 2)
	assert(not review_active and game.snapshot_json() == live_before)
	# The desktop preview maps camera rays to the same GUI without tracking-time rules.
	_action("pause")
	await get_tree().process_frame
	var resume := _find_menu_button("Resume")
	var pointer := InputEventMouseButton.new()
	pointer.position = camera.unproject_position(spatial_menu.pixel_to_world(resume.get_global_rect().get_center()))
	pointer.button_index = MOUSE_BUTTON_LEFT
	pointer.pressed = true
	assert(_route_menu_mouse(pointer))
	pointer.pressed = false
	assert(_route_menu_mouse(pointer))
	assert(not state.paused)
	# Losing focus can swallow the physical release: motion alone must not re-press.
	_action("pause")
	pointer.pressed = true
	assert(_route_menu_mouse(pointer))
	_notification(NOTIFICATION_APPLICATION_FOCUS_OUT)
	assert(not preview_mouse_down and not spatial_menu.pressed)
	_notification(NOTIFICATION_APPLICATION_FOCUS_IN)
	var motion := InputEventMouseMotion.new()
	motion.position = camera.unproject_position(spatial_menu.pixel_to_world(Vector2(-100, -100)))
	_route_menu_mouse(motion)
	motion.position = pointer.position
	_route_menu_mouse(motion)
	assert(not spatial_menu.pressed and state.paused)
	pointer.pressed = false
	_route_menu_mouse(pointer)
	assert(state.paused)
	pointer.pressed = true
	assert(_route_menu_mouse(pointer))
	pointer.pressed = false
	assert(_route_menu_mouse(pointer))
	assert(not state.paused)
	# Real world-space placement controls remain usable as their own plane moves.
	var saved_transform := arena.global_transform
	var saved_height := board_height
	var saved_placement := [placement_initialized, placement_origin, placement_forward, placement_distance, placement_drop, placement_yaw]
	var before_placement := game.snapshot_json()
	var placement_clock := Time.get_ticks_usec() + 10000
	for text in ["Place virtual slate in front of me", "Raise"]:
		pixel = _find_menu_button(text).get_global_rect().get_center()
		var placement_frame := frame_id
		_spatial_test_sample(pixel, 0.06, placement_clock, true, placement_frame)
		_spatial_test_sample(pixel, 0.06, placement_clock + 10000, true, placement_frame)
		_spatial_test_sample(pixel, 0.01, placement_clock + 20000, true, placement_frame)
		_spatial_test_sample(pixel, 0.06, placement_clock + 30000, true, placement_frame)
		placement_clock += 40000
		await get_tree().process_frame
		assert(placement_initialized and frame_id == placement_frame + 1)
		assert(game.snapshot_json() == before_placement)
	assert(is_equal_approx(board_height, camera.global_position.y - 0.725))
	# Missing offhand input cannot trap the player in the experimental mode.
	_set_engagement(1)
	await get_tree().process_frame
	await get_tree().process_frame
	var menu_chalk: int = state.player.chalk
	var engagement_clock := placement_clock + 10000
	pixel = engagement_picker.get_global_rect().get_center()
	for depth in [0.06, 0.06, 0.01, 0.06]:
		assert(_consume_xr_hand(spatial_menu.pixel_to_world(pixel, depth), engagement_clock, true))
		engagement_clock += 10000
	await get_tree().process_frame
	var engagement_popup := engagement_picker.get_popup()
	assert(engagement_popup.visible)
	var near_mode_pixel := Vector2(engagement_popup.position) + Vector2(30, engagement_popup.size.y * 0.25)
	assert(_consume_xr_hand(spatial_menu.pixel_to_world(near_mode_pixel, 0.01), engagement_clock, true))
	assert(_consume_xr_hand(spatial_menu.pixel_to_world(near_mode_pixel, 0.06), engagement_clock + 10000, true))
	assert(not offhand_pinch and state.player.chalk == menu_chalk)
	arena.global_transform = saved_transform
	board_height = saved_height
	placement_initialized = saved_placement[0]
	placement_origin = saved_placement[1]
	placement_forward = saved_placement[2]
	placement_distance = saved_placement[3]
	placement_drop = saved_placement[4]
	placement_yaw = saved_placement[5]
	ui_panel.reparent(parent)
	desktop_scroll.visible = true
	ui_panel.position = old_position
	ui_panel.size_flags_horizontal = old_flags
	spatial_menu.queue_free()
	spatial_menu = null
	_refresh()
	set_process(true)
	print("RITHMATICS_SPATIAL_MENU_OK")

func _smoke_simple_boundary() -> void:
	var laboratory := game
	game = RithmaticsGame.new()
	add_child(game)
	var circle := PackedVector2Array()
	for i in range(193):
		var angle := TAU * i / 192.0
		circle.append(Vector2(cos(angle), sin(angle)) * 0.32 + Vector2(0, -0.75))
	var crossing := circle.duplicate()
	for i in range(12):
		crossing[40+i] = circle[51-i]
	assert(game.draw_stroke(0, crossing).is_empty())
	_refresh()
	assert(state.player.defense == null and state.player.chalk < 20000)
	assert(state.last_tool == "CircleSimpleV1" and state.message.contains("crosses"))
	_action("rematch")
	assert(game.draw_stroke(0, circle).is_empty())
	_refresh()
	assert(state.player.defense != null)
	game.queue_free()
	game = laboratory
	_refresh()
	print("RITHMATICS_SIMPLE_BOUNDARY_OK")

func _smoke_loadout() -> void:
	var laboratory := game
	game = RithmaticsGame.new()
	add_child(game)
	_refresh()
	assert(not loadout_picker.disabled and loadout_picker.selected == 0)
	_select_loadout(2)
	assert(state.player.chalk == 5000 and loadout_picker.selected == 2)
	assert(not game.select_training_loadout(-1).is_empty())
	assert(not game.select_training_loadout(3).is_empty())
	assert(game.append_stroke(0, PackedVector2Array([Vector2.ZERO, Vector2(3, 0)]), false).is_empty())
	assert(game.append_stroke(0, PackedVector2Array([Vector2(-3, 0)]), true).is_empty())
	_refresh()
	assert(state.player.chalk == 0 and state.player.defense == null and state.pending_stroke == null)
	assert(loadout_picker.disabled and not game.select_training_loadout(0).is_empty())
	_action("refill")
	assert(state.player.chalk == 5000 and state.last_stroke.size() == 3)
	_action("rematch")
	assert(state.player.chalk == 5000 and not loadout_picker.disabled and loadout_picker.selected == 2)
	_select_loadout(0)
	assert(state.player.chalk == 20000 and loadout_picker.selected == 0)
	game.queue_free()
	game = laboratory
	_refresh()
	print("RITHMATICS_LOADOUT_OK")

func _smoke_progression() -> void:
	var laboratory := game
	game = RithmaticsGame.new()
	add_child(game)
	var save := ""
	for argument in OS.get_cmdline_user_args():
		if argument.begins_with("--smoke-save="):
			save = argument.trim_prefix("--smoke-save=")
	if save.is_empty():
		assert(game.action("enroll").is_empty())
	else:
		assert(game.open_journal(save).is_empty()) # Fresh native saves enroll authoritatively.
	_refresh()
	assert(state.apprenticeship != null and not game.tool_available(1))
	assert(tool_picker.is_item_disabled(1) and study_button.disabled)
	var circle := PackedVector2Array()
	for i in range(193):
		var angle := TAU * i / 192.0
		circle.append(Vector2(cos(angle), sin(angle)) * 0.32 + Vector2(0, -0.75))
	var brace := PackedVector2Array([Vector2(0, -1.07), Vector2(0, -0.43)])
	assert(game.draw_stroke(0, circle).is_empty())
	var before: Dictionary = JSON.parse_string(game.snapshot_json())
	assert(not game.draw_stroke(1, brace).is_empty())
	assert(JSON.parse_string(game.snapshot_json()).player.chalk == before.player.chalk)
	assert(game.action("begin").is_empty())
	for _i in range(8):
		assert(game.draw_stroke(4, _wave_fixture(true)).is_empty())
		assert(game.advance(42).is_empty())
		_refresh()
		if state.phase != "Dueling":
			break
	assert(state.phase == "Won" and not study_button.disabled)
	var source: Dictionary = state.apprenticeship.available_breach
	_action("study_breach")
	assert(game.tool_available(1) and not tool_picker.is_item_disabled(1))
	assert(state.apprenticeship.diameter_bracing == source and study_button.disabled)
	_action("rematch")
	assert(game.draw_stroke(0, circle).is_empty())
	assert(game.append_stroke(1, brace, true).is_empty())
	_refresh()
	assert(state.braces == 1)
	game.free()
	if not save.is_empty():
		game = RithmaticsGame.new()
		add_child(game)
		assert(game.open_journal(save).is_empty())
		_refresh()
		assert(state.apprenticeship.diameter_bracing == source and game.tool_available(1))
		assert(state.braces == 1)
		assert(game.action("ask_sera").is_empty())
		_refresh()
		var job: Dictionary = state.pending_ai[0]
		assert(job.prompt_version == "sera-v8")
		var context: Dictionary = job.observation.dialogue_context
		var result := {"job_id": int(job.id), "context_revision": int(job.observation.revision), "prompt_version": job.prompt_version,
			"model": "recorded-contract-fixture", "response_hash": "a".repeat(64), "input_tokens": 0, "output_tokens": 0,
			"output": {"DialogueDraft": {"observation": context.facts[0], "lesson": context.lessons[0].id, "text": context.lessons[0].guidance}}}
		var output := FileAccess.open(save.get_basename() + ".ai/" + str(int(job.id)) + ".result.json", FileAccess.WRITE)
		assert(output != null)
		output.store_string(JSON.stringify(result))
		output.close()
		assert(game.poll_ai().is_empty())
		_refresh()
		assert(state.get("dialogue_source") == null and not dialogue_rule.visible)
		var review: Dictionary = state.pending_ai[0]
		assert(review.kind == "DialogueReview" and review.prompt_version == "sera-review-v2")
		result = {"job_id": int(review.id), "context_revision": int(review.observation.revision), "prompt_version": review.prompt_version,
			"model": "recorded-review-fixture", "response_hash": "b".repeat(64), "input_tokens": 0, "output_tokens": 0,
			"output": {"DialogueAssessment": {"verdict": "Supported", "claim": review.proposal.text, "assessment": "The selected rule supports this advice."}}}
		output = FileAccess.open(save.get_basename() + ".ai/" + str(int(review.id)) + ".result.json", FileAccess.WRITE)
		assert(output != null)
		output.store_string(JSON.stringify(result))
		output.close()
		assert(game.poll_ai().is_empty())
		_refresh()
		assert(state.get("dialogue_source") != null and dialogue_rule.visible)
		assert(dialogue_rule.text.contains(context.lessons[0].guidance))
		var evidence_source: Dictionary = state.dialogue_source.duplicate(true)
		evidence_source.evidence = {"player_circle": {"supported_arc_ids": [1, 2]}, "player_progression": {"diameter_bracing": {"Learned": {}}}}
		assert(_dialogue_source_text(evidence_source).contains("At approval · Player supported arcs: [1, 2] · Player bracing: Learned by Player"))
		evidence_source.evidence.player_circle = null
		evidence_source.evidence.player_progression.diameter_bracing = "Locked"
		assert(_dialogue_source_text(evidence_source).contains("no ward · Player bracing: Locked"))
		print("RITHMATICS_GUIDED_DIALOGUE_OK")
		print("RITHMATICS_REVIEWED_DIALOGUE_OK")
		# Exercise the actual request/cancel control against a durable outbox.
		talk.pressed.emit()
		assert(dialogue_pending and talk.text == "Cancel Sera request")
		var cancelled: Dictionary = state.pending_ai[0]
		var cancelled_id := str(int(cancelled.id))
		talk.pressed.emit()
		assert(not dialogue_pending and talk.text.begins_with("Ask Sera"))
		assert(state.dialogue.contains("unavailable") and not dialogue_rule.visible)
		assert(FileAccess.file_exists(save.get_basename() + ".ai/" + cancelled_id + ".cancelled.json"))
		assert(not FileAccess.file_exists(save.get_basename() + ".ai/" + cancelled_id + ".request.json"))
		talk.pressed.emit()
		assert(dialogue_pending and state.pending_ai[0].id != cancelled.id)
		game.free()
		game = RithmaticsGame.new()
		add_child(game)
		assert(game.open_journal(save).is_empty())
		_refresh()
		assert(dialogue_pending and talk.text == "Cancel Sera request")
		var model_button := _find_menu_button("Use model rival (worker required)") as CheckButton
		model_button.button_pressed = true
		assert(game.action("begin").is_empty())
		assert(game.rival_turn().is_empty())
		_refresh()
		assert(state.pending_ai.size() == 2)
		# Cancellation can commit before transport fails. Stop even after the dialogue job is gone.
		var transport_path := save.get_basename() + ".ai/transport.json"
		var transport := FileAccess.get_file_as_string(transport_path)
		output = FileAccess.open(transport_path, FileAccess.WRITE)
		assert(output != null)
		output.store_string("{}")
		output.close()
		talk.pressed.emit()
		assert(not dialogue_pending and not persistence_ok and talk.disabled)
		var failed_snapshot := game.snapshot_json()
		model_button.button_pressed = false
		assert(model_button.button_pressed) # Restore blocked toggle without retiring its tactic.
		_action("refill")
		_process(1.0)
		assert(game.snapshot_json() == failed_snapshot)
		output = FileAccess.open(transport_path, FileAccess.WRITE)
		assert(output != null)
		output.store_string(transport)
		output.close()
		# Correcting the sidecar alone cannot clear the latched stop; reopen can.
		_refresh()
		assert(not persistence_ok)
		game.free()
		game = RithmaticsGame.new()
		add_child(game)
		assert(game.open_journal(save).is_empty())
		assert(not game.ai_sync_failed())
		persistence_ok = true
		_refresh()
		assert(not dialogue_pending and not talk.disabled)
		model_button.set_pressed_no_signal(false)
		print("RITHMATICS_DIALOGUE_RECOVERY_OK")
		# The Python smoke runner compares this with a separate Godot process.
		print("RITHMATICS_RESTART_EXPECTED " + game.snapshot_json())
		game.free()
	game = laboratory
	tool = 0
	_refresh()
	print("RITHMATICS_PROGRESSION_OK")

func _capture_requested() -> bool:
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--capture="):
			return true
	return false

func _wave_fixture(saw: bool) -> PackedVector2Array:
	var points := PackedVector2Array()
	for i in range(65):
		var t := i / 64.0
		var phase := t * 2.0
		var lateral := 1.0 - 4.0 * absf(fposmod(phase, 1.0) - 0.5) if saw else sin(phase * TAU)
		points.append(Vector2(-lateral * 0.03, -0.75 + t * 0.4))
	return points

func _capture() -> void:
	if not pose_replay_requested:
		var points := PackedVector2Array()
		for i in range(193):
			var angle := TAU * i / 192.0
			var radius := 0.32 * (1.0 - 0.16 * pow(maxf(0, cos(angle)), 16))
			points.append(Vector2(cos(angle), sin(angle)) * radius + Vector2(0, -0.75))
		game.draw_stroke(0, points)
	_refresh()
	# Keep replay captures faithful, including paid marks with no active defense.
	if not pose_replay_requested and state.player.defense != null and not state.player.defense.stroke.is_empty():
		inspect_toggle.button_pressed = true
		var boundary: Array = state.player.defense.stroke
		var edge = boundary[mini(12, boundary.size() - 1)]
		_pick_inspection(Vector2(edge[0], edge[1]))
	await get_tree().process_frame
	await RenderingServer.frame_post_draw
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--capture="):
			var error := get_viewport().get_texture().get_image().save_png(arg.trim_prefix("--capture="))
			assert(error == OK)
	print("RITHMATICS_CAPTURE_OK")
	get_tree().quit()


func _campaign_fixture_result(save: String, job: Dictionary, output: Dictionary) -> void:
	var result := {"job_id": int(job.id), "context_revision": int(job.observation.revision), "prompt_version": job.prompt_version,
		"provider_id": "mock-native", "model": "native-campaign-contract", "response_hash": "c".repeat(64), "input_tokens": 0, "output_tokens": 0, "output": output}
	var file := FileAccess.open(save.get_basename() + ".ai/" + str(int(job.id)) + ".result.json", FileAccess.WRITE)
	assert(file != null)
	file.store_string(JSON.stringify(result))
	file.close()
	assert(game.poll_ai().is_empty())
	_refresh()

func _smoke_campaign_dialogue() -> void:
	var save := ""
	for argument in OS.get_cmdline_user_args():
		if argument.begins_with("--smoke-save="):
			save = argument.trim_prefix("--smoke-save=") + ".campaign.json"
	if save.is_empty():
		return # Strict runner supplies an isolated persistent save.
	var laboratory := game
	var old_profile := campaign_dialogue
	game = RithmaticsGame.new()
	add_child(game)
	assert(game.open_journal(save).is_empty())
	game.set_campaign_dialogue(true)
	campaign_dialogue = true
	_refresh()
	assert(talk.text.contains("experimental campaign"))
	var circle := PackedVector2Array()
	for i in range(193):
		var angle := TAU * i / 192.0
		circle.append(Vector2(cos(angle), sin(angle)) * 0.32 + Vector2(0, -0.75))
	assert(game.draw_stroke(0, circle).is_empty())
	assert(game.action("begin").is_empty())
	for i in range(12):
		_refresh()
		if state.phase != "Dueling":
			break
		assert(game.draw_stroke(4, _wave_fixture(true)).is_empty())
		assert(game.advance(42).is_empty())
	_refresh()
	assert(state.phase == "Won")
	assert(game.action("study_breach").is_empty())
	assert(game.action("rematch").is_empty())
	assert(game.draw_stroke(0, circle).is_empty())
	assert(game.action("begin").is_empty())
	assert(game.action("concede").is_empty())
	assert(game.action("rematch").is_empty())
	_refresh()
	# Exercise the actual pending/cancel button on the new request path.
	talk.pressed.emit()
	assert(dialogue_pending and state.pending_ai[0].prompt_version == "sera-v15")
	talk.pressed.emit()
	assert(not dialogue_pending and state.pending_ai.is_empty())
	talk.pressed.emit()
	var job: Dictionary = state.pending_ai[0]
	var context: Dictionary = job.observation.dialogue_context
	var memory: Dictionary = context.evidence.accepted_memory
	assert(context.catalog_version == "dialogue-evidence-v3")
	assert(memory.completed_encounters == 2 and memory.player_wins == 1 and memory.player_breached_losses == 0 and memory.player_concessions == 1 and memory.current_encounter == 3)
	assert(memory.learning_event.value.learner == "Player" and memory.learning_event.value.source.encounter == 1)
	var text := "Your first Study taught you bracing. Draw a closed circle around the near marker before we begin again."
	_campaign_fixture_result(save, job, {"DialogueDraft": {"observation": context.facts[0], "lesson": "DrawCircle", "text": text}})
	assert(state.get("dialogue_source") == null)
	var review: Dictionary = state.pending_ai[0]
	assert(review.prompt_version == "sera-review-v7" and review.observation.dialogue_context.evidence.accepted_memory == memory)
	game.free()
	game = RithmaticsGame.new()
	add_child(game)
	assert(game.open_journal(save).is_empty())
	game.set_campaign_dialogue(true)
	_refresh()
	assert(dialogue_pending and state.pending_ai[0].observation.dialogue_context.evidence.accepted_memory == memory)
	_campaign_fixture_result(save, review, {"DialogueAssessment": {"verdict": "Supported", "claim": text, "assessment": "Synthetic native contract approval; no provider inference."}})
	assert(not dialogue_pending and state.pending_ai.is_empty())
	assert(state.dialogue_source.evidence.accepted_memory == memory)
	assert(dialogue_rule.text.contains("Memory at request") and dialogue_rule.text.contains("Learned in duel 1"))
	print("RITHMATICS_CAMPAIGN_EXPECTED " + game.snapshot_json())
	print("RITHMATICS_CAMPAIGN_DIALOGUE_OK")
	game.free()
	game = laboratory
	campaign_dialogue = old_profile
	_refresh()

func _exit_tree() -> void:
	if session_diagnostics.active: session_diagnostics.finish("tree_exit", Time.get_ticks_usec())

func _smoke_rival_conversation() -> void:
	var save := ""
	for argument in OS.get_cmdline_user_args():
		if argument.begins_with("--smoke-save="):
			save = argument.trim_prefix("--smoke-save=") + ".conversation.json"
	if save.is_empty(): return
	var laboratory := game
	var old_profile := rival_conversation
	game = RithmaticsGame.new()
	add_child(game)
	assert(game.open_journal(save).is_empty())
	game.set_rival_conversation(true)
	rival_conversation = true
	_refresh()
	talk.pressed.emit()
	assert(state.pending_ai[0].prompt_version == "sera-v16")
	assert(state.pending_ai[0].observation.dialogue_context.evidence.conversation.intent == "Teaching")
	assert(not state.pending_ai[0].observation.dialogue_context.evidence.conversation.paused)
	talk.pressed.emit()
	assert(state.pending_ai.is_empty())
	var circle := PackedVector2Array()
	for i in range(193):
		var angle := TAU * i / 192.0
		circle.append(Vector2(cos(angle), sin(angle)) * 0.32 + Vector2(0, -0.75))
	assert(game.draw_stroke(0, circle).is_empty())
	assert(game.action("begin").is_empty())
	_refresh()
	talk.pressed.emit()
	var teaching_job: Dictionary = state.pending_ai[0]
	var teaching_context: Dictionary = teaching_job.observation.dialogue_context
	assert(teaching_context.evidence.conversation.intent == "Teaching" and teaching_context.evidence.conversation.next_action == null)
	var selected_guidance := ""
	for lesson in teaching_context.lessons:
		if lesson.id == "MakeScout": selected_guidance = str(lesson.guidance)
	assert(not selected_guidance.is_empty() and teaching_context.lessons[0].id != "MakeScout")
	_campaign_fixture_result(save, teaching_job, {"DialogueDraft": {"observation": teaching_context.facts[0], "lesson": "MakeScout", "text": selected_guidance}})
	var teaching_review: Dictionary = state.pending_ai[0]
	_campaign_fixture_result(save, teaching_review, {"DialogueAssessment": {"verdict": "Supported", "claim": selected_guidance, "assessment": "Synthetic selected-lesson presentation only."}})
	assert(state.dialogue_source.lesson.id == "MakeScout")
	assert(dialogue_rule.text.contains(selected_guidance) and not dialogue_rule.text.contains(teaching_context.lessons[0].guidance))
	for _i in range(12):
		_refresh()
		if state.phase != "Dueling": break
		assert(game.draw_stroke(4, _wave_fixture(true)).is_empty())
		assert(game.advance(42).is_empty())
	_refresh()
	assert(state.phase == "Won" and talk.text.contains("Reflect"))
	talk.pressed.emit()
	var job: Dictionary = state.pending_ai[0]
	var context: Dictionary = job.observation.dialogue_context
	assert(context.evidence.conversation.intent == "Reflection")
	assert(context.facts.size() == 1 and context.facts[0].contains("duel 1"))
	var text := str(context.facts[0]) + " A rematch will keep this memory."
	_campaign_fixture_result(save, job, {"DialogueDraft": {"observation": context.facts[0], "lesson": "ReflectEncounter", "text": text}})
	assert(state.get("dialogue_source") == null)
	var review: Dictionary = state.pending_ai[0]
	_campaign_fixture_result(save, review, {"DialogueAssessment": {"verdict": "Supported", "claim": text, "assessment": "Synthetic reflection approval, not inference."}})
	assert(state.dialogue_source.evidence.conversation.intent == "Reflection")
	assert(dialogue_rule.text.contains("Remembered event"))
	assert(game.action("study_breach").is_empty())
	assert(game.action("rematch").is_empty())
	_refresh()
	assert(talk.text.contains("Plan rematch"))
	talk.pressed.emit()
	job = state.pending_ai[0]
	context = job.observation.dialogue_context
	assert(context.evidence.conversation.intent == "Rematch")
	assert(context.evidence.conversation.anchor.value.has("Learning"))
	assert(context.facts[0].contains("studying duel 1") and context.facts[0].contains("arc 36"))
	text = str(context.facts[0]) + " Draw a closed circle for our rematch."
	_campaign_fixture_result(save, job, {"DialogueDraft": {"observation": context.facts[0], "lesson": "PlanRematch", "text": text}})
	review = state.pending_ai[0]
	game.free()
	game = RithmaticsGame.new()
	add_child(game)
	assert(game.open_journal(save).is_empty())
	game.set_rival_conversation(true)
	_refresh()
	assert(dialogue_pending and state.get("dialogue_source") == null)
	_campaign_fixture_result(save, review, {"DialogueAssessment": {"verdict": "Supported", "claim": text, "assessment": "Synthetic rematch approval, not inference."}})
	assert(state.pending_ai.is_empty() and state.apprenticeship.diameter_bracing != null)
	assert(state.dialogue_source.catalog_version == "dialogue-evidence-v4")
	assert(state.dialogue_source.evidence.conversation.anchor == context.evidence.conversation.anchor)
	assert(dialogue_rule.text.contains("not paused") and dialogue_rule.text.contains("studying duel 1"))
	print("RITHMATICS_CONVERSATION_EXPECTED " + game.snapshot_json())
	print("RITHMATICS_RIVAL_CONVERSATION_OK")
	game.free()
	game = laboratory
	rival_conversation = old_profile
	_refresh()
