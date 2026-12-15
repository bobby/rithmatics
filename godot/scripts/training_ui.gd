extends RefCounted
## Presentation from accepted lifecycle state; clocks and permissions belong to Rust.
var action_slot: VBoxContainer
var arranged := false
var sticky: VBoxContainer
var sticky_heading: Label
var sticky_countdown: Label
var duration: OptionButton
var heading: Label
var countdown: Label
var guidance: Label
var effects: Label
var reduced_motion: CheckButton

func build(column: VBoxContainer, layer: CanvasLayer) -> void:
	# Independent of the sidebar's scroll: essential state stays visible on desktop.
	sticky = VBoxContainer.new()
	sticky.position = Vector2(650, 20)
	sticky.mouse_filter = Control.MOUSE_FILTER_IGNORE
	layer.add_child(sticky)
	sticky_heading = Label.new()
	sticky_heading.add_theme_font_size_override("font_size", 28)
	sticky_heading.mouse_filter = Control.MOUSE_FILTER_IGNORE
	sticky.add_child(sticky_heading)
	sticky_countdown = Label.new()
	sticky_countdown.add_theme_font_size_override("font_size", 48)
	sticky_countdown.mouse_filter = Control.MOUSE_FILTER_IGNORE
	sticky.add_child(sticky_countdown)
	duration = OptionButton.new()
	for seconds in [15, 30, 60, 120]: duration.add_item("Preparation: %d seconds" % seconds, seconds)
	duration.select(1)
	column.add_child(duration)
	heading = Label.new()
	heading.add_theme_font_size_override("font_size", 30)
	column.add_child(heading)
	countdown = Label.new()
	countdown.add_theme_font_size_override("font_size", 42)
	column.add_child(countdown)
	guidance = Label.new()
	guidance.custom_minimum_size.x = 560
	guidance.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	column.add_child(guidance)
	action_slot = VBoxContainer.new()
	column.add_child(action_slot)
	effects = Label.new()
	effects.custom_minimum_size.x = 560
	effects.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	column.add_child(effects)
	reduced_motion = CheckButton.new()
	reduced_motion.text = "Reduce motion · static countdown"
	column.add_child(reduced_motion)

func preparation_seconds() -> int:
	return duration.get_selected_id()

func refresh(demo: Node, live: Dictionary) -> void:
	if live.get("training") == null:
		heading.text = "SAVE UNAVAILABLE"
		sticky_heading.text = heading.text
		sticky_countdown.visible = false
		guidance.text = "Close other sessions and inspect the journal error. Reopen after resolving storage; the existing save is preserved."
		countdown.visible = false
		duration.visible = false
		effects.visible = false
		demo.tool_picker.disabled = true
		demo.talk.visible = false
		for button in demo.lifecycle_buttons.values(): button.visible = false
		return
	var t: Dictionary = live.training
	duration.visible = t.stage in ["Practice", "PreparationFailed", "Outcome"]
	if not arranged:
		var row: Node = demo.lifecycle_buttons.begin.get_parent()
		row.reparent(action_slot)
		arranged = true
	var stage: String = t.stage
	if not demo.review_active:
		var actor_label := Label3D.new()
		actor_label.text = {"PlayerTurn":"YOUR TURN", "RivalTurn":"SERA'S TURN", "Preparation":"PREPARE · %d" % ceili(t.remaining_ticks / 60.0), "Practice":"SAFE PRACTICE", "PreparationFailed":"RETRY PREPARATION", "Resolution":"RESOLVING", "Outcome":"DUEL COMPLETE"}[stage]
		if live.paused: actor_label.text = "PAUSED · " + actor_label.text
		var rival_active: bool = stage == "RivalTurn" or (stage == "Resolution" and t.next_actor == "Player")
		actor_label.position = Vector3(0, 0.09, -0.75 if rival_active else 0.75)
		actor_label.billboard = BaseMaterial3D.BILLBOARD_ENABLED
		actor_label.pixel_size = 0.002
		actor_label.font_size = 32
		demo.marks.add_child(actor_label)
	var color := Color("8de0b9")
	var titles := {"Practice": "○ PRACTICE · safe drawing", "Preparation": "◷ PREPARE YOUR DEFENSE", "PreparationFailed": "△ PREPARATION INCOMPLETE", "PlayerTurn": "▶ YOUR TURN", "RivalTurn": "◷ SERA'S TURN · thinking…", "Resolution": "◆ RESOLVING ACTION", "Outcome": "◆ DUEL COMPLETE"}
	var hints := {"Practice": "Draw a circle around the near cross. Practice is safe; Sera will not attack. Start duel clears the board and refills training chalk.", "Preparation": "Draw and finish a closed circle before zero. You can prepare scouts and unlocked support. Combat starts automatically.", "PreparationFailed": "No valid circle was finished. No loss recorded. Retry preparation, or practice first.", "PlayerTurn": "Take your time: one successful repair, wave, chalkling, tether, brace or scout order. Then End turn; Pass is also allowed. Invalid marks cost chalk but leave your action available.", "RivalTurn": "Inspect your defense while Sera chooses one move. Combat physics is frozen. Drawing returns on your turn.", "Resolution": "Two seconds of combat: waves travel, scouts move and attack. Watch local damage. Drawing returns after resolution.", "Outcome": "Study an earned breach to learn, inspect the decisive hit, then Rematch or return to Practice. Learned techniques and rival memory persist."}
	if stage in ["Preparation", "PreparationFailed"]: color = Color("f6c274")
	elif stage not in ["Practice", "Outcome"]: color = Color("ff8176")
	heading.text = titles[stage]
	if stage == "Outcome": heading.text = "◆ " + ("DUEL CONCEDED" if t.conceded else "YOU WON" if live.phase == "Won" else "SERA WON")
	if live.paused: heading.text = "Ⅱ PAUSED · " + heading.text
	heading.modulate = color
	countdown.visible = stage == "Preparation"
	countdown.text = "%02d" % ceili(t.remaining_ticks / 60.0)
	countdown.modulate = color
	sticky.visible = not demo.xr_active
	sticky_heading.text = heading.text
	sticky_heading.modulate = color
	sticky_countdown.text = countdown.text
	sticky_countdown.visible = countdown.visible
	sticky_countdown.modulate = color
	guidance.text = "Choose Resume when ready. No time passes while paused." if live.paused else hints[stage]
	if stage == "PlayerTurn" and t.action_used:
		guidance.text = "Action accepted. Inspect the result, then choose End turn."
	effects.text = t.action_summary
	if not t.effects.is_empty(): effects.text += "\n" + "\n".join(t.effects)
	effects.visible = stage in ["Resolution", "PlayerTurn", "RivalTurn", "Outcome"] and not effects.text.is_empty()
	var available := []
	if stage in ["Practice", "PreparationFailed"]: available = ["begin", "practice", "refill"]
	elif stage == "Preparation": available = ["practice", "pause"]
	elif stage == "PlayerTurn": available = ["end_turn", "pause", "concede"]
	elif stage in ["RivalTurn", "Resolution"]: available = ["pause", "concede"]
	elif stage == "Outcome": available = ["rematch", "practice", "review_before", "review_after", "return_live"]
	if stage in ["Practice", "Preparation", "PlayerTurn"] and not t.action_used:
		available.append_array(["scouts_attack", "scouts_hold"])
	if stage == "Outcome" and t.conceded:
		available.erase("review_before")
		available.erase("review_after")
	if live.paused: available = ["resume", "concede"] if live.phase == "Dueling" else ["resume", "practice"]
	for action in demo.lifecycle_buttons:
		var button: Button = demo.lifecycle_buttons[action]
		button.visible = action in available
		button.disabled = not demo.persistence_ok
	demo.lifecycle_buttons.begin.text = "Retry preparation" if stage == "PreparationFailed" else "Start duel"
	demo.lifecycle_buttons.practice.text = "Reset practice" if stage == "Practice" else "Practice"
	demo.lifecycle_buttons.end_turn.text = "End turn [Space]" if t.action_used else "Pass / End turn [Space]"
	var tools: Array[int] = []
	var shown: Array[int] = []
	for id in range(demo.TOOL_LABELS.size()):
		if demo.game.tool_available(id): tools.append(id)
	for index in range(demo.tool_picker.item_count): shown.append(demo.tool_picker.get_item_id(index))
	if tools != shown:
		demo.tool_picker.clear()
		for id in tools: demo.tool_picker.add_item(demo.TOOL_LABELS[id], id)
	if not tools.is_empty():
		if not demo.game.tool_available(demo.tool): demo.tool = tools[0]
		demo.tool_picker.select(demo.tool_picker.get_item_index(demo.tool))
	demo.tool_picker.disabled = not demo.game.tool_available(demo.tool) or not demo.persistence_ok
	demo.tool_picker.visible = stage in ["Practice", "Preparation", "PlayerTurn"] and not live.paused and not t.action_used
	demo.enroll_button.visible = false
	demo.study_button.visible = stage == "Outcome"
	demo.loadout_picker.visible = stage in ["Practice", "Preparation"]
	demo.binding_picker.visible = demo.loadout_picker.visible
	demo.engagement_picker.visible = demo.xr_active
	demo.engagement_hint.visible = demo.xr_active
	demo.talk.visible = demo.dialogue_pending or stage == "Outcome"
	demo.status.text = "Chalk %.2f m · HP %d · Duel %d · Sera remembers %d" % [live.player.chalk / 1000.0, live.player.vitality, live.encounter, live.memory.encounters]
	demo.help.text = "Hold mouse / touch slate to draw · 1–8 available tools · Esc cancels\nSpace: start / End turn / Resume · A/H: scout orders\nChalk is spent even on invalid or canceled marks. No attacks while you choose.\nTraining rules v1 · baseline rival unless model worker enabled."
	animate(live)

func animate(live: Dictionary) -> void:
	if live.get("training") == null: return
	var t: Dictionary = live.training
	countdown.modulate.a = 1.0
	if t.stage == "Preparation" and 0 < t.remaining_ticks and t.remaining_ticks <= 300 and not live.paused and not reduced_motion.button_pressed:
		# View-only pulse: the displayed integer comes exclusively from accepted ticks.
		countdown.modulate.a = 0.45 + 0.55 * absf(cos(Time.get_ticks_msec() * TAU / 1000.0))
	sticky_countdown.modulate.a = countdown.modulate.a
