extends SceneTree
## Deterministic diagnostics-only contract checks. Never opens an authority/player save.

const Diagnostics = preload("res://scripts/session_diagnostics.gd")

func _initialize() -> void:
	var arguments := OS.get_cmdline_user_args()
	if arguments.size() not in [1, 2] or not arguments[0].is_absolute_path() or not DirAccess.dir_exists_absolute(arguments[0]):
		quit(1)
		return
	var root: String = arguments[0]
	if arguments.size() == 2:
		var collision := Diagnostics.new()
		assert(arguments[1] == "collision")
		assert(collision.configure(["--diagnostics=" + root.path_join("collision")], 0, "smoke").is_empty())
		var original := FileAccess.open(collision.report_path, FileAccess.WRITE)
		original.store_string("preserve existing report")
		original.close()
		collision.finish("tree_exit", 1000)
		assert(not collision.last_error.is_empty())
		assert(FileAccess.get_file_as_string(collision.report_path) == "preserve existing report")
		quit(1) # Expected I/O rejection, not a successful capture.
		return
	assert("user://diagnostic-test".is_absolute_path())
	var disabled := Diagnostics.new()
	assert(disabled.configure([], 0, "smoke").is_empty())
	assert(not disabled.active and disabled.report_path.is_empty())
	disabled.frame(100)
	disabled.input_sample(1, 1, true)
	disabled.contact({"point": Vector2(123, 456)})
	disabled.interruption()
	disabled.finish("tree_exit", 200)
	assert(DirAccess.get_files_at(root).is_empty() and DirAccess.get_directories_at(root).is_empty())
	var existing := root.path_join("existing")
	assert(DirAccess.make_dir_absolute(existing) == OK)
	for invalid in [
		["--diagnostics"], ["--diagnostics=relative"], ["--diagnostics=res://forbidden"],
		["--diagnostics-seconds=5"], ["--diagnostics=" + existing],
		["--diagnostics=" + root.path_join("missing/child")],
		["--diagnostics=" + root.path_join("duplicate"), "--diagnostics=" + root.path_join("duplicate")],
		["--diagnostics=" + root.path_join("duration"), "--diagnostics-seconds=4"],
		["--diagnostics=" + root.path_join("duration"), "--diagnostics-seconds=601"],
		["--diagnostics=" + root.path_join("duration"), "--diagnostics-seconds=NaN"],
		["--diagnostics=" + root.path_join("duration"), "--diagnostics-seconds=5.5"],
		["--diagnostics=" + root.path_join("duration"), "--diagnostics-seconds=5", "--diagnostics-seconds=5"]]:
		var rejected := Diagnostics.new()
		assert(not rejected.configure(PackedStringArray(invalid), 0, "smoke").is_empty())
		assert(not rejected.active)
	assert(DirAccess.get_directories_at(root).size() == 1)
	var stats := Diagnostics.new()
	assert(stats.configure(["--diagnostics=" + root.path_join("stats"), "--diagnostics-seconds=5"], 0, "smoke").is_empty())
	stats.frame(1000)
	stats.frame(11000, true)
	stats.frame(31000)
	stats.frame(2031000)
	stats.frame(2000000) # Regression counts; it must not produce an interval or move the baseline.
	stats.input_sample(100, 1, true)
	stats.input_sample(200, 1, false)
	stats.input_sample(201, 1, false)
	stats.input_sample(400000, 2, true)
	stats.input_sample(400000, 2, true)
	stats.contact({"point": Vector2(123, 456), "begins": true, "secret": "SECRET_DO_NOT_RECORD"})
	stats.contact({"lifted": true, "cancelled": true})
	stats.interruption()
	stats.finish("tree_exit", 2032000)
	assert(stats.last_error.is_empty())
	var text := FileAccess.get_file_as_string(stats.report_path)
	var report: Dictionary = JSON.parse_string(text)
	assert(report.frames == 4 and report.intervals == 3 and report.invalid_clock_samples == 1)
	assert(report.frame_ms.min == 10 and report.frame_ms.max == 2000)
	assert(is_equal_approx(report.frame_ms.mean, 2030.0 / 3))
	assert(report.frame_ms.p50.upper_ms == 20 and report.frame_ms.p95.overflow and report.frame_ms.p99.upper_ms == null)
	assert(report.xr_active_seen)
	assert(report.counters.input_samples == 5 and report.counters.input_available_samples == 3)
	assert(report.counters.input_unavailable_transitions == 1 and report.counters.input_recoveries == 1)
	assert(report.counters.input_frame_changes == 1 and report.counters.input_nonincreasing_times == 1 and report.counters.input_gaps_over_150ms == 1)
	assert(report.counters.contact_points == 1 and report.counters.contact_begins == 1 and report.counters.contact_lifts == 1 and report.counters.contact_cancellations == 1)
	assert(report.counters.interruption_requests == 1 and not text.contains("SECRET_DO_NOT_RECORD"))
	stats.finish("tree_exit", 9999999)
	assert(FileAccess.get_file_as_string(stats.report_path) == text)
	stats.frame(10000000)
	assert(stats.frames == 4)
	var duration := Diagnostics.new()
	assert(duration.configure(["--diagnostics=" + root.path_join("limit"), "--diagnostics-seconds=5"], 0, "smoke").is_empty())
	duration.frame(5000000)
	assert(not duration.active and duration.last_error.is_empty())
	assert(JSON.parse_string(FileAccess.get_file_as_string(duration.report_path)).stop_reason == "duration_limit")
	var bounded := Diagnostics.new()
	assert(bounded.configure(["--diagnostics=" + root.path_join("bounded")], 0, "smoke").is_empty())
	bounded.frames = Diagnostics.MAX_FRAMES - 1
	bounded.frame(1000)
	assert(not bounded.active and bounded.last_error.is_empty())
	assert(JSON.parse_string(FileAccess.get_file_as_string(bounded.report_path)).stop_reason == "frame_limit")
	print("RITHMATICS_DIAGNOSTICS_CONTRACT_OK")
	quit()
