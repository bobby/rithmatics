extends Node3D
## Godot-owned presentation/input. This node never changes domain state directly.

const PIXELS := Vector2i(640, 1024)
const METERS := Vector2(0.64, 1.024)
const PRESS_BAND := 0.02
const LIFT_BAND := 0.035
const MAX_GAP_US := 150000

var viewport: SubViewport
var panel: Control
var cursor: MeshInstance3D
var pressed := false
var armed := true
var last_time := -1
var last_frame := -1
var last_position := Vector3.ZERO
var has_last_position := false
var last_pixel := Vector2(-1, -1)
var mouse_inside := false

func configure(content: Control) -> void:
	viewport = SubViewport.new()
	viewport.size = PIXELS
	viewport.transparent_bg = true
	viewport.disable_3d = true
	viewport.gui_embed_subwindows = true
	viewport.handle_input_locally = true
	viewport.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(viewport)
	var scroll := ScrollContainer.new()
	viewport.add_child(scroll)
	scroll.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	panel = content
	panel.reparent(scroll)
	panel.position = Vector2.ZERO
	panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var display := MeshInstance3D.new()
	var quad := QuadMesh.new()
	quad.size = METERS
	display.mesh = quad
	var material := StandardMaterial3D.new()
	material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	material.albedo_texture = viewport.get_texture()
	display.material_override = material
	add_child(display)
	cursor = MeshInstance3D.new()
	var dot := SphereMesh.new()
	dot.radius = 0.006
	dot.height = 0.012
	cursor.mesh = dot
	var ink := StandardMaterial3D.new()
	ink.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	ink.albedo_color = Color("70e8ed")
	cursor.material_override = ink
	cursor.visible = false
	add_child(cursor)

func pixel_to_world(pixel: Vector2, depth: float = 0.0) -> Vector3:
	return to_global(Vector3((pixel.x / PIXELS.x - 0.5) * METERS.x, (0.5 - pixel.y / PIXELS.y) * METERS.y, depth))

## Compute capture first; host must cancel chalk BEFORE dispatching any GUI event.
func sample(world_position: Vector3, time_us: int, frame_id: int, tracked: bool, engaged: bool = true, continuous_tracking: bool = true) -> Dictionary:
	var local := to_local(world_position)
	var pixel := Vector2((local.x / METERS.x + 0.5) * PIXELS.x, (0.5 - local.y / METERS.y) * PIXELS.y)
	var inside := Rect2(Vector2.ZERO, Vector2(PIXELS)).has_point(pixel)
	var discontinuity := continuous_tracking and last_time >= 0 and (time_us <= last_time or time_us - last_time > MAX_GAP_US or frame_id != last_frame)
	var jumped := continuous_tracking and has_last_position and world_position.distance_to(last_position) > 0.15
	var valid := tracked and world_position.is_finite() and local.is_finite()
	last_time = maxi(last_time, time_us)
	last_frame = frame_id
	last_position = world_position
	has_last_position = valid and inside and absf(local.z) <= LIFT_BAND
	var was_pressed := pressed
	var cancelled := discontinuity or jumped or not valid or (pressed and not inside) or local.z < -LIFT_BAND
	var packet := {"capture": false, "pixel": pixel, "hover": valid and inside and absf(local.z) < 0.12, "press": false, "release": false, "cancelled": false}
	if not valid:
		packet.pixel = last_pixel if last_pixel.is_finite() else Vector2(-1, -1)
	if cancelled:
		pressed = false
		armed = false
		packet.release = was_pressed
		packet.cancelled = true
		packet.capture = was_pressed or (valid and inside and absf(local.z) <= LIFT_BAND)
		return packet
	if not armed:
		if not inside or absf(local.z) > LIFT_BAND or not engaged:
			armed = true
		else:
			packet.capture = true
			return packet
	if pressed:
		if not engaged or absf(local.z) > LIFT_BAND:
			pressed = false
			packet.release = true
	elif engaged and inside and absf(local.z) <= PRESS_BAND:
		pressed = true
		packet.press = true
	packet.capture = pressed or was_pressed or (inside and absf(local.z) <= LIFT_BAND)
	return packet

func dispatch(packet: Dictionary) -> void:
	var pixel: Vector2 = packet.pixel
	if packet.cancelled:
		_close_popups(panel)
		pixel = Vector2(-10000, -10000)
	if packet.hover or packet.capture:
		if not mouse_inside:
			viewport.notify_mouse_entered()
			mouse_inside = true
		var motion := InputEventMouseMotion.new()
		motion.position = pixel
		motion.global_position = pixel
		motion.relative = pixel - last_pixel
		motion.button_mask = MOUSE_BUTTON_MASK_LEFT if pressed else 0
		viewport.push_input(motion, true)
	if packet.press or packet.release:
		var button := InputEventMouseButton.new()
		button.position = pixel
		button.global_position = pixel
		button.button_index = MOUSE_BUTTON_LEFT
		button.pressed = packet.press
		button.canceled = packet.cancelled
		button.button_mask = MOUSE_BUTTON_MASK_LEFT if packet.press else 0
		viewport.push_input(button, true)
	if not packet.hover and not pressed and mouse_inside:
		viewport.notify_mouse_exited()
		mouse_inside = false
	var ink := cursor.material_override as StandardMaterial3D
	ink.albedo_color = Color("e5b76e") if not armed else Color("8de0b9") if pressed else Color("70e8ed")
	cursor.visible = packet.hover
	if cursor.visible:
		cursor.position = to_local(pixel_to_world(packet.pixel, 0.008))
	last_pixel = pixel

func cancel() -> void:
	var packet := {"pixel": last_pixel, "hover": false, "capture": pressed, "press": false, "release": pressed, "cancelled": true}
	pressed = false
	armed = false
	has_last_position = false
	dispatch(packet)

func _close_popups(node: Node) -> void:
	if node is OptionButton:
		node.get_popup().hide()
	for child in node.get_children():
		_close_popups(child)
