extends RefCounted
## Provisional adapter policy in meters. No poses or timers enter domain history.

const CLOSE := 0.025
const OPEN := 0.04
const MAX_GAP_US := 150000
var armed := false
var held := false
var previous_time := -1
var previous_frame := -1
var previous_center := Vector3.ZERO

func reset() -> void:
	armed = false
	held = false
	previous_time = -1
	previous_frame = -1

func sample(index: Vector3, thumb: Vector3, time_us: int, frame: int, tracked: bool) -> Dictionary:
	var center := (index + thumb) * 0.5
	var distance := index.distance_to(thumb)
	var valid := tracked and index.is_finite() and thumb.is_finite() and center.is_finite() and is_finite(distance) and time_us > 0 and frame >= 0
	if previous_time >= 0:
		valid = valid and time_us > previous_time and time_us - previous_time <= MAX_GAP_US and frame == previous_frame and center.distance_to(previous_center) <= 0.15
	previous_time = maxi(previous_time, time_us)
	previous_frame = frame
	previous_center = center
	if not valid:
		armed = false
		held = false
		return {"available": false, "engaged": false}
	if distance >= OPEN:
		armed = true
		held = false
	elif armed and distance <= CLOSE:
		held = true
	return {"available": true, "engaged": held}
