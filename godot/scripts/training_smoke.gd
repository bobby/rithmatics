extends RefCounted
## Exercise visible lifecycle controls with the real Rust authority; no worker or device.
var output := ""
func frame(demo: Node, name: String) -> void:
	if output.is_empty(): return
	await demo.get_tree().process_frame
	await RenderingServer.frame_post_draw
	assert(demo.get_viewport().get_texture().get_image().save_png(output.path_join(name + ".png")) == OK)

func run(demo: Node) -> void:
	for argument in OS.get_cmdline_user_args():
		if argument.begins_with("--training-frames="):
			output = argument.trim_prefix("--training-frames=")
			assert(output.is_absolute_path() and DirAccess.dir_exists_absolute(output) and DirAccess.get_files_at(output).is_empty() and DisplayServer.get_name() != "headless")
	assert(demo.state.training.stage == "Practice")
	assert(demo.lifecycle.heading.text.contains("PRACTICE"))
	assert(demo.lifecycle_buttons.begin.visible and not demo.lifecycle_buttons.end_turn.visible)
	assert(demo.tool_picker.get_item_index(3) == -1)
	await frame(demo, "01-practice")
	# The preparation deadline is recoverable, not a surprise loss.
	demo.lifecycle_buttons.begin.pressed.emit()
	assert(demo.state.training.stage == "Preparation")
	assert(demo.lifecycle.countdown.text == "30")
	demo.tick_accumulator = 0.075
	demo._action("scouts_attack") # Rejected commands cannot postpone preparation.
	assert(is_equal_approx(demo.tick_accumulator, 0.075))
	demo.desktop_scroll.scroll_vertical = 10000
	assert(demo.lifecycle.sticky.get_parent() is CanvasLayer)
	assert(demo.lifecycle.sticky_countdown.text == "30")
	demo.desktop_scroll.scroll_vertical = 0
	for _i in range(13): assert(demo.game.advance(120).is_empty())
	demo._refresh()
	assert(demo.lifecycle.countdown.text == "04")
	await frame(demo, "02-preparation")
	demo.lifecycle.reduced_motion.button_pressed = true
	demo.lifecycle.animate(demo.state)
	assert(demo.lifecycle.countdown.modulate.a == 1.0)
	demo._begin_contact()
	demo._append_point(Vector2(0, -0.75))
	demo._append_point(Vector2(0.1, -0.75))
	assert(demo._flush_stroke(false))
	var chalk: int = demo.state.player.chalk
	demo._interrupt_play("Synthetic focus loss")
	assert(demo.state.paused and demo.state.pending_stroke == null)
	assert(demo.state.player.chalk == chalk)
	assert(demo.game.advance(120).is_empty())
	demo._refresh()
	assert(demo.state.training.remaining_ticks == 240)
	demo.lifecycle_buttons.resume.pressed.emit()
	for _i in range(2): assert(demo.game.advance(120).is_empty())
	demo._refresh()
	assert(demo.state.training.stage == "PreparationFailed" and demo.state.memory.encounters == 0)
	assert(demo.lifecycle_buttons.begin.visible and demo.lifecycle_buttons.practice.visible)
	demo.lifecycle_buttons.begin.pressed.emit()
	var points := PackedVector2Array()
	for i in range(193): points.append(Vector2(0, -0.75) + Vector2.from_angle(TAU * i / 192.0) * 0.32)
	# Recorded normalized fingertip samples use the same adapter as XR, including lift.
	for index in range(points.size()):
		var point: Vector2 = points[index]
		demo._consume_hand_update(demo.game.finger_sample(Vector3(point.x, 0, -point.y), 100000 + index * 10000, demo.frame_id, true, true))
	demo._consume_hand_update(demo.game.finger_sample(Vector3(0.32, 0, 0.75), 2100000, demo.frame_id, true, false))
	assert(demo.state.player.defense != null)
	for _i in range(15): assert(demo.game.advance(120).is_empty())
	demo._refresh()
	assert(demo.state.training.stage == "PlayerTurn")
	assert(demo.lifecycle.heading.text.contains("YOUR TURN"))
	await frame(demo, "03-player-turn")
	assert(not demo.lifecycle_buttons.begin.visible and demo.lifecycle_buttons.end_turn.visible)
	assert(demo.tool_picker.get_item_index(0) == -1 and demo.tool_picker.get_item_index(4) >= 0)
	var tick: int = demo.state.tick
	assert(demo.game.advance(120).is_empty())
	demo._refresh()
	assert(demo.state.tick == tick)
	demo.lifecycle_buttons.end_turn.pressed.emit()
	assert(demo.state.training.stage == "Resolution")
	assert(demo.game.advance(120).is_empty())
	demo._refresh()
	assert(demo.state.training.stage == "RivalTurn" and not demo.game.tool_available(4))
	assert(demo.lifecycle.heading.text.contains("SERA'S TURN"))
	await frame(demo, "04-rival-turn")
	assert(not demo._begin_contact())
	assert(demo.game.advance(89).is_empty())
	assert(demo.game.rival_turn().is_empty())
	demo._refresh()
	assert(demo.state.projectiles.is_empty())
	assert(demo.game.advance(1).is_empty())
	assert(demo.game.rival_turn().is_empty())
	demo._refresh()
	assert(demo.state.training.stage == "Resolution" and demo.state.projectiles.size() == 1)
	assert(demo.lifecycle.effects.text.contains("Sera targets arc"))
	await frame(demo, "05-accepted-move")
	assert(demo.game.advance(120).is_empty())
	demo._refresh()
	assert(demo.state.training.stage == "PlayerTurn")
	assert(demo.lifecycle.effects.text.contains("Player circle · arc"))
	await frame(demo, "06-damage")
	# Earn a real breach and learned rematch through the new controls.
	for _turn in range(32):
		if demo.state.training.stage == "Outcome": break
		demo.lifecycle_buttons.end_turn.pressed.emit()
		assert(demo.game.advance(120).is_empty())
		demo._refresh()
		if demo.state.training.stage == "Outcome": break
		assert(demo.game.advance(90).is_empty())
		assert(demo.game.rival_turn().is_empty())
		assert(demo.game.advance(120).is_empty())
		demo._refresh()
	assert(demo.state.training.stage == "Outcome" and not demo.state.training.conceded)
	assert(not demo.study_button.disabled)
	await frame(demo, "07-outcome")
	demo.study_button.pressed.emit()
	assert(demo.state.apprenticeship.diameter_bracing != null)
	demo.lifecycle_buttons.rematch.pressed.emit()
	assert(demo.state.training.stage == "Preparation")
	assert(demo.game.draw_stroke(0, points).is_empty())
	assert(demo.game.draw_stroke(1, PackedVector2Array([Vector2(-0.32, -0.75), Vector2(0.32, -0.75)])).is_empty())
	demo._refresh()
	assert(demo.state.braces == 1 and demo.state.player.chalk < 20000)
	await frame(demo, "08-learned-rematch")
	for _i in range(15): assert(demo.game.advance(120).is_empty())
	demo._refresh()
	demo.lifecycle_buttons.pause.pressed.emit()
	demo.lifecycle_buttons.concede.pressed.emit()
	assert(demo.state.training.conceded and not demo.state.paused)
	demo.lifecycle_buttons.practice.pressed.emit()
	assert(demo.state.training.stage == "Practice" and demo.state.memory.encounters == 2)
	var original: RithmaticsGame = demo.game
	var unavailable := RithmaticsGame.new()
	demo.add_child(unavailable)
	assert(not unavailable.open_training_journal("/dev/null/rithmatics-training.json").is_empty())
	demo.game = unavailable
	demo.persistence_ok = false
	demo._refresh()
	assert(demo.lifecycle.heading.text == "SAVE UNAVAILABLE")
	assert(not demo.lifecycle_buttons.begin.visible and demo.tool_picker.disabled)
	demo.game = original
	unavailable.queue_free()
	print("RITHMATICS_TRAINING_OK")
	demo.get_tree().quit()
