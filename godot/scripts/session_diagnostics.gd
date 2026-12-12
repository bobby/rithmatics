extends RefCounted
## Opt-in aggregate client diagnostics. No poses, domain state, providers or uploads.

const MAX_FRAMES := 1000000
const COUNTERS := ["input_samples", "input_available_samples", "input_unavailable_transitions", "input_recoveries", "input_frame_changes", "input_nonincreasing_times", "input_gaps_over_150ms", "contact_points", "contact_begins", "contact_lifts", "contact_cancellations", "interruption_requests"]
var active := false
var report_path := ""
var last_error := ""
var duration_us := 300000000
var started_us := 0
var previous_frame_us := 0
var frames := 0
var interval_count := 0
var interval_sum_us := 0
var interval_min_us := 0
var interval_max_us := 0
var invalid_clock_samples := 0
var bins := PackedInt64Array()
var counters: Dictionary = {}
var input_seen := false
var previous_available := false
var previous_input_us := 0
var previous_input_frame := 0
var context: Dictionary = {}
var xr_active_seen := false

func configure(arguments: PackedStringArray, now_us: int, mode: String) -> String:
	var directory := ""
	var duration := ""
	var seen_output := false
	var seen_duration := false
	for argument in arguments:
		if argument.begins_with("--diagnostics-seconds"):
			if seen_duration or not argument.begins_with("--diagnostics-seconds="):
				return "Specify --diagnostics-seconds=5..600 once"
			seen_duration = true
			duration = argument.trim_prefix("--diagnostics-seconds=")
		elif argument.begins_with("--diagnostics"):
			if seen_output or not argument.begins_with("--diagnostics="):
				return "Specify --diagnostics=FRESH_ABSOLUTE_DIRECTORY once"
			seen_output = true
			directory = argument.trim_prefix("--diagnostics=")
	if not seen_output:
		return "Diagnostics duration requires an output directory" if seen_duration else ""
	if now_us < 0 or mode not in ["interactive", "pose_replay", "walkthrough", "smoke", "spatial_preview"]:
		return "Invalid diagnostics clock/context"
	if seen_duration:
		if duration.is_empty() or not duration.is_valid_int() or int(duration) < 5 or int(duration) > 600:
			return "Diagnostics duration must be 5..600 integer seconds"
		duration_us = int(duration) * 1000000
	if directory.is_empty() or not directory.is_absolute_path() or directory.begins_with("res://"):
		return "Diagnostics require a fresh absolute directory (user:// is also supported)"
	directory = ProjectSettings.globalize_path(directory)
	# Exclusive directory creation reserves a new report; never reuse or truncate a report.
	if DirAccess.make_dir_absolute(directory) != OK:
		return "Cannot reserve fresh diagnostics directory"
	report_path = directory.path_join("report.json")
	started_us = now_us
	previous_frame_us = now_us
	bins.resize(1002) # ceil(ms) buckets 0..1000 plus >1000ms overflow.
	for counter in COUNTERS: counters[counter] = 0
	context = {"mode": mode, "godot": Engine.get_version_info().string, "os": OS.get_name(), "arm64": OS.has_feature("arm64"), "headless": DisplayServer.get_name() == "headless"}
	active = true
	print("RITHMATICS_DIAGNOSTICS_STARTED · aggregates only · bounded local capture")
	return ""

func frame(now_us: int, xr_active: bool = false) -> void:
	if not active: return
	if now_us < previous_frame_us:
		invalid_clock_samples += 1
		return
	xr_active_seen = xr_active_seen or xr_active
	frames += 1
	# Configuration-to-first-process delay is startup, not an inter-frame interval.
	if frames > 1:
		var elapsed := now_us - previous_frame_us
		interval_count += 1
		interval_sum_us += elapsed
		interval_min_us = elapsed if interval_count == 1 else mini(interval_min_us, elapsed)
		interval_max_us = maxi(interval_max_us, elapsed)
		bins[mini(1001, ceili(elapsed / 1000.0))] += 1
	previous_frame_us = now_us
	if now_us - started_us >= duration_us:
		finish("duration_limit", now_us)
	elif frames >= MAX_FRAMES:
		finish("frame_limit", now_us)

func input_sample(time_us: int, input_frame: int, available: bool) -> void:
	if not active: return
	counters.input_samples += 1
	if available: counters.input_available_samples += 1
	if input_seen:
		if previous_available and not available: counters.input_unavailable_transitions += 1
		if not previous_available and available: counters.input_recoveries += 1
		if input_frame != previous_input_frame: counters.input_frame_changes += 1
		if time_us <= previous_input_us: counters.input_nonincreasing_times += 1
		elif time_us - previous_input_us > 150000: counters.input_gaps_over_150ms += 1
	input_seen = true
	previous_available = available
	previous_input_us = time_us
	previous_input_frame = input_frame

func contact(update: Dictionary) -> void:
	if not active: return
	# Only flags are inspected. The position-bearing point value is never retained.
	if update.has("point"): counters.contact_points += 1
	if update.get("begins", false): counters.contact_begins += 1
	if update.get("lifted", false): counters.contact_lifts += 1
	if update.get("cancelled", false): counters.contact_cancellations += 1

func interruption() -> void:
	if active: counters.interruption_requests += 1

func _percentile(fraction: float) -> Variant:
	if interval_count == 0: return null
	var target := ceili(interval_count * fraction)
	var cumulative := 0
	for index in range(bins.size()):
		cumulative += bins[index]
		if cumulative >= target:
			return {"upper_ms": index if index <= 1000 else null, "overflow": index > 1000}
	return null

func finish(reason: String, now_us: int) -> void:
	if not active: return
	if reason not in ["tree_exit", "duration_limit", "frame_limit"]: reason = "tree_exit"
	active = false
	var report := {"version": 1, "scope": "application process intervals and sampled input counters; not motion-to-photon latency or optical accuracy", "context": context,
		"stop_reason": reason, "elapsed_us": maxi(0, now_us - started_us), "requested_duration_us": duration_us,
		"xr_active_seen": xr_active_seen, "frames": frames, "intervals": interval_count, "invalid_clock_samples": invalid_clock_samples,
		"frame_ms": {"min": interval_min_us / 1000.0 if interval_count else null, "max": interval_max_us / 1000.0 if interval_count else null,
			"mean": interval_sum_us / float(interval_count) / 1000.0 if interval_count else null,
			"p50": _percentile(0.5), "p95": _percentile(0.95), "p99": _percentile(0.99)}, "counters": counters}
	if FileAccess.file_exists(report_path):
		last_error = "Diagnostics report already exists; refusing overwrite"
	else:
		var output := FileAccess.open(report_path, FileAccess.WRITE)
		if output == null:
			last_error = "Cannot create diagnostics report"
		else:
			output.store_string(JSON.stringify(report))
			output.flush()
			if output.get_error() != OK: last_error = "Cannot finish diagnostics report"
			output.close()
	if not last_error.is_empty():
		push_error(last_error)
	else:
		print("RITHMATICS_DIAGNOSTICS_OK")
