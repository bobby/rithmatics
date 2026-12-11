#!/usr/bin/env python3
"""Offline builds and synthetic loopback-only database evaluation; owns its server.

Run after `cargo fetch --locked --manifest-path experiments/spacetimedb/Cargo.toml`.
Tokens, keys, raw database exports and logs stay in a private temporary directory.
The public report contains synthetic identities and measurements, never tokens.
"""
import argparse
import hashlib
import json
from pathlib import Path
import platform
import signal
import shutil
import socket
import statistics
import subprocess
import tempfile
import time

REPO = Path(__file__).resolve().parents[2]
MANIFEST = REPO / "experiments/spacetimedb/Cargo.toml"
URI = "http://127.0.0.1:38743"
DATABASE = "rithmatics-local-spike"


def digest(path):
    hasher = hashlib.sha256()
    with Path(path).open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            hasher.update(chunk)
    return hasher.hexdigest()


def run(args, *, stdout=None, timeout=300):
    return subprocess.run([str(a) for a in args], cwd=REPO, check=True,
                          stdout=stdout or subprocess.PIPE, stderr=subprocess.PIPE,
                          timeout=timeout, text=True)


def build(package, target, directory, kind):
    output = run(["cargo", "build", "--manifest-path", MANIFEST, "-p", package,
                  "--target", target, "--target-dir", directory,
                  "--locked", "--offline", "--message-format=json"]).stdout
    artifacts = [json.loads(line) for line in output.splitlines() if line.startswith("{")]
    matches = [a for a in artifacts if a.get("reason") == "compiler-artifact"
               and a["target"]["name"].replace("_", "-") == package]
    assert len(matches) == 1, "ambiguous Cargo artifact"
    artifact = matches[0]["executable"] if kind == "bin" else next(
        name for name in matches[0]["filenames"] if name.endswith(".wasm"))
    assert artifact and Path(artifact).is_file()
    return Path(artifact)


def pin_artifact(source, destination, mode):
    """Use private verified copies throughout, never mutable Cargo outputs."""
    expected = digest(source)
    shutil.copyfile(source, destination)
    destination.chmod(mode)
    assert digest(destination) == expected == digest(source), "artifact changed during copy"
    return destination, expected


def rows(path):
    result = json.loads(path.read_text())
    assert len(result) == 1
    names = [e["name"]["some"] for e in result[0]["schema"]["elements"]]
    return [dict(zip(names, row)) for row in result[0]["rows"]]


def owner(row):
    return row["owner"][0].removeprefix("0x")


def audit(probe, exports, private):
    snapshots, batches, events, receipts = [rows(exports[k]) for k in
                                           ("snapshot", "domain_batch", "domain_event", "receipt")]
    summary = []
    for snapshot in snapshots:
        identity = owner(snapshot)
        stream = sorted((b for b in batches if owner(b) == identity), key=lambda b: b["batch"])
        sequence = 0
        expected_events = []
        for index, batch in enumerate(stream, 1):
            assert batch["batch"] == index
            request, emitted = json.loads(batch["request_json"]), json.loads(batch["events_json"])
            assert request["id"] == index
            assert batch["first_sequence"] == sequence + 1
            assert batch["count"] == len(emitted)
            for event in emitted:
                sequence += 1
                expected_events.append((sequence, index, event))
        stored = sorted((e for e in events if owner(e) == identity), key=lambda e: e["sequence"])
        assert [(e["sequence"], e["batch"], json.loads(e["event_json"])) for e in stored] == expected_events
        assert all(e["schema_version"] == 2 and e["ruleset"] == "demo-adaptation-v2" for e in stored)
        assert snapshot["batches"] == len(stream) and snapshot["sequence"] == sequence
        path = private / f"audit-{identity}.json"
        path.write_text(json.dumps([(json.loads(b["request_json"]), json.loads(b["events_json"])) for b in stream]))
        native = json.loads(run([probe, "audit", path]).stdout)
        assert native == json.loads(snapshot["state_json"]), "native re-decision final snapshot differs"
        owned_receipts = [r for r in receipts if owner(r) == identity]
        assert all(1 <= r["batch"] <= len(stream) for r in owned_receipts)
        rival_plans = sum("RivalPlan" in json.loads(b["request_json"])["command"] for b in stream)
        player_damage = sum(isinstance(e, dict) and e.get("ArcDamaged", {}).get("actor") == "Player"
                            for _, _, e in expected_events)
        if any(json.loads(b["request_json"])["command"] == "StartTrainingDuel" for b in stream):
            assert rival_plans > 0 and player_damage > 0, "scheduled rival never inflicted damage"
        summary.append({"owner":identity, "batches":len(stream), "events":sequence,
                        "noop_batches":sum(b["count"] == 0 for b in stream),
                        "receipts":len(owned_receipts), "rival_plans":rival_plans,
                        "player_arc_damage_events":player_damage, "native_redecision_matches":True})
    return summary


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--runtime-dir", type=Path, default=REPO / "build/tools/spacetimedb-2.18.0-aarch64-apple-darwin")
    parser.add_argument("--output", type=Path, required=True, help="new public JSON report; refuses overwrite")
    args = parser.parse_args()
    if args.output.exists():
        raise SystemExit("Report already exists; choose a new path")
    cli = args.runtime_dir.resolve() / "spacetimedb-cli"
    standalone = cli.with_name("spacetimedb-standalone")
    for binary in (cli, standalone):
        assert "2.18.0" in run([binary, "--version"]).stdout
    host = next(line.split(": ", 1)[1] for line in run(["rustc", "-vV"]).stdout.splitlines() if line.startswith("host:"))
    target_dir = REPO / "build/spacetimedb-feasibility"
    revision = run(["git", "rev-parse", "HEAD"]).stdout.strip()
    dirty = bool(run(["git", "status", "--porcelain"]).stdout)
    # Fixed loopback port deliberately makes concurrent probes fail rather than attach.
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 38743))
    with tempfile.TemporaryDirectory(prefix="rithmatics-spacetimedb-") as temporary:
        private = Path(temporary)
        wasm, wasm_hash = pin_artifact(
            build("rithmatics-db-spike", "wasm32-unknown-unknown", target_dir, "wasm"),
            private / "module.wasm", 0o400)
        probe, probe_hash = pin_artifact(
            build("rithmatics-db-probe", host, target_dir, "bin"),
            private / "probe", 0o500)
        root, data = private / "root", private / "data"
        prefix = [cli, "--root-dir", root]
        server = None
        log = None

        def start(label):
            nonlocal server, log
            log = (private / f"{label}.log").open("w")
            server = subprocess.Popen([str(a) for a in prefix + ["start", "--listen-addr", "127.0.0.1:38743",
                "--data-dir", data, "--page_pool_max_size", "134217728", "--non-interactive"]],
                cwd=REPO, stdout=log, stderr=subprocess.STDOUT)
            deadline = time.monotonic() + 20
            while True:
                assert server.poll() is None, "isolated server exited; no other process was stopped"
                try:
                    with socket.create_connection(("127.0.0.1", 38743), timeout=0.2):
                        return
                except OSError:
                    if time.monotonic() >= deadline:
                        raise TimeoutError("server startup timeout")
                    time.sleep(0.05)

        def stop():
            if server and server.poll() is None:
                server.send_signal(signal.SIGINT)
                try:
                    server.wait(timeout=20)
                except subprocess.TimeoutExpired:
                    server.kill()
                    server.wait(timeout=5)
                    raise TimeoutError("server required kill; graceful restart evidence invalid")
            if log:
                log.close()

        try:
            start("initial")
            run(prefix + ["publish", "--bin-path", wasm, "--server", URI, "--no-config", "--yes=skip-login", DATABASE])
            recovery_path = private / "recovery.json"
            prepare = json.loads(run([probe, "prepare", recovery_path], timeout=40).stdout)
            before = {}
            for table in ("snapshot", "domain_batch", "domain_event", "receipt", "inventory"):
                before[table] = private / f"{table}.json"
                before[table].write_text(run(prefix + ["sql", "--server", URI, "--no-config", "--format", "json", DATABASE, f"SELECT * FROM {table}"]).stdout)
            audited = audit(probe, before, private)
            # Explicit disconnect/reconnect with the same token while the server stays up.
            reconnect = json.loads(run([probe, "recover", recovery_path]).stdout)
            stop()
            data_stats = [p.stat() for p in data.rglob("*") if p.is_file()]
            logical_bytes = sum(s.st_size for s in data_stats)
            allocated_bytes = sum(s.st_blocks * 512 for s in data_stats)
            restart_start = time.monotonic()
            start("restarted")
            recovered = json.loads(run([probe, "recover", recovery_path]).stdout)
            restart_seconds = time.monotonic() - restart_start
            for table, path in before.items():
                after = private / f"after-{table}.json"
                after.write_text(run(prefix + ["sql", "--server", URI, "--no-config", "--format", "json", DATABASE, f"SELECT * FROM {table}"]).stdout)
                assert sorted(rows(path), key=lambda r:str(r)) == sorted(rows(after), key=lambda r:str(r))
            samples = prepare.pop("projection_observations_tick_age_micros_bsatn_bytes")
            ages = sorted(sample[1] for sample in samples)
            sizes = [sample[2] for sample in samples]
            report = {"runtime_version":"2.18.0", "source_commit":revision, "source_dirty":dirty,
                "host":host, "platform":platform.platform(), "runner_sha256":digest(__file__),
                "cli_sha256":digest(cli), "server_sha256":digest(standalone),
                "module_sha256":wasm_hash, "client_sha256":probe_hash,
                "cargo_lock_sha256":digest(MANIFEST.with_name("Cargo.lock")), "page_pool_limit_bytes":134217728,
                "prepare":prepare, "reconnect":reconnect, "restart":recovered,
                "restart_to_subscribed_seconds":restart_seconds, "native_audit":audited,
                "database_file_logical_bytes_after_graceful_stop":logical_bytes,
                "database_file_allocated_bytes_after_graceful_stop":allocated_bytes,
                "projection_delivery":{"observations":len(samples), "same_host_age_micros_min":min(ages),
                    "same_host_age_micros_median":statistics.median(ages), "same_host_age_micros_p95":ages[int((len(ages)-1)*0.95)],
                    "same_host_age_micros_max":max(ages), "bsatn_row_bytes_min":min(sizes), "bsatn_row_bytes_max":max(sizes),
                    "bsatn_new_rows_bytes_total":sum(sizes)},
                "scope":{"network":"loopback only", "simulation":"one scripted duel, two identities, target at least 240 ticks through first rival impact",
                    "restart":"graceful stop, same data and JWT keys; explicit SDK reconnect",
                    "payload":"BSATN new projection rows only; not measured wire bytes; excludes old rows, envelopes, receipts, compression",
                    "history":"explicit domain tables; no pruning/archival implemented",
                    "unverified":["crash/power-loss durability", "automatic SDK reconnect", "remote networking", "multi-encounter load", "nested WASM execution", "mobile clients"]}}
            assert digest(wasm) == wasm_hash and digest(probe) == probe_hash
            args.output.parent.mkdir(parents=True, exist_ok=True)
            with args.output.open("x") as destination:
                json.dump(report, destination, indent=2)
                destination.write("\n")
            print(f"Passed local SpacetimeDB feasibility probe: {args.output}")
        finally:
            stop()


if __name__ == "__main__":
    main()
