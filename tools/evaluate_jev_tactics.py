#!/usr/bin/env python3
"""Prepare accepted tactical fixtures offline; optional approved live probe makes at most5 requests."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time
import urllib.error
import urllib.parse
import urllib.request

ROOT = Path(__file__).resolve().parent.parent
CASES = ["plain", "braced-after-probe", "scout-on-line", "scout-off-line"]
MAX_CALLS = 5


def reserve(report, output):
    if report["requests_reserved"] >= MAX_CALLS:
        raise ValueError("Five-request cap exhausted before HTTP")
    report["requests_reserved"] += 1
    (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")


def batch_request(rows, model):
    state = {"cases": {row["case"]: row["request"]["state"] for row in rows}}
    questions = {}
    for row in rows:
        question = dict(row["request"]["questions"]["tactic"])
        question["instructions"] = (
            f'For this question use only `cases["{row["case"]}"]`. '
            "In the instructions below, observed means that case's observed field. "
            "Do not use other cases or infer their hidden geometry. "
            + question["instructions"]
        )
        questions[row["case"]] = question
    return {"model": model, "state": state, "questions": questions}


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args, **kwargs):
        raise ValueError("API redirect refused")


def validate_endpoint(url):
    parsed = urllib.parse.urlsplit(url)
    if parsed.username or parsed.password or parsed.query or parsed.fragment:
        raise ValueError("Credentials/query/fragment forbidden in endpoint")
    if not (
        (
            parsed.scheme == "https"
            and parsed.hostname == "api.typesafe.ai"
            and parsed.path == "/v1/systemone"
        )
        or (
            parsed.scheme == "http"
            and parsed.hostname == "127.0.0.1"
            and parsed.path == "/v1/systemone"
        )
    ):
        raise ValueError("Use the official HTTPS API or an explicit IPv4 loopback mock")


def contains_credential(value, key):
    if isinstance(value, str):
        return key in value
    if isinstance(value, dict):
        return any(
            contains_credential(name, key) or contains_credential(item, key)
            for name, item in value.items()
        )
    if isinstance(value, list):
        return any(contains_credential(item, key) for item in value)
    return False


def post(body, endpoint, key):
    validate_endpoint(endpoint)
    raw = json.dumps(body).encode()
    if len(raw) > 32768 or not 1 <= len(body["questions"]) <= 4:
        raise ValueError("Prepared request exceeds benchmark bounds")
    request = urllib.request.Request(
        endpoint,
        data=raw,
        headers={"Content-Type": "application/json", "Authorization": "Bearer " + key},
    )
    started = time.monotonic()
    with urllib.request.build_opener(NoRedirect).open(request, timeout=8) as response:
        raw = response.read(65537)
    elapsed = time.monotonic() - started
    if len(raw) > 65536 or key.encode() in raw:
        raise ValueError("Response oversized or echoes credential; not retained")
    parsed = json.loads(raw)
    if contains_credential(parsed, key):
        raise ValueError("Response echoes credential after JSON decoding; not retained")
    if (
        not isinstance(parsed, dict)
        or not isinstance(parsed.get("answers"), dict)
        or set(parsed["answers"]) != set(body["questions"])
    ):
        raise ValueError("Response answer keys mismatch")
    if not isinstance(parsed.get("usage"), dict):
        raise ValueError("Invalid aggregate usage")
    for name in ["input_tokens", "output_tokens"]:
        value = parsed.get("usage", {}).get(name)
        if (
            isinstance(value, bool)
            or not isinstance(value, int)
            or not 0 <= value <= 2**32 - 1
        ):
            raise ValueError("Invalid aggregate token usage")
    return parsed, elapsed, hashlib.sha256(raw).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True, help="fresh directory")
    parser.add_argument("--model", default="jev-latest")
    parser.add_argument(
        "--live",
        action="store_true",
        help="requires additional owner-approved five-request budget and TYPESAFE_API_KEY; no retries",
    )
    args = parser.parse_args()
    key = endpoint = None
    if args.live:
        key = os.environ.get("TYPESAFE_API_KEY", "").strip()
        if not key:
            parser.error("Live run requires TYPESAFE_API_KEY in host environment")
        endpoint = os.environ.get(
            "TYPESAFE_ENDPOINT", "https://api.typesafe.ai/v1/systemone"
        )
        validate_endpoint(endpoint)
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    subprocess.run(
        [
            "cargo",
            "build",
            "--locked",
            "--offline",
            "-p",
            "state_local",
            "--example",
            "tactic_choice_eval",
        ],
        cwd=ROOT,
        check=True,
    )
    subprocess.run(
        [
            "cargo",
            "build",
            "--locked",
            "--offline",
            "-p",
            "ai_worker",
            "--example",
            "request_fixture",
            "--example",
            "validate_choice",
        ],
        cwd=ROOT,
        check=True,
    )
    driver = ROOT / "target/debug/examples/tactic_choice_eval"
    requester = ROOT / "target/debug/examples/request_fixture"
    validator = ROOT / "target/debug/examples/validate_choice"
    encounters = output / "encounters"
    subprocess.run([str(driver), "prepare", str(encounters)], check=True)
    report = {
        "mode": "live" if args.live else "prepared_only_no_network",
        "model": args.model,
        "http_provider": (
            "loopback_mock"
            if args.live and endpoint.startswith("http://127.0.0.1:")
            else "official_typesafe"
            if args.live
            else "none"
        ),
        "source_commit": subprocess.check_output(
            ["git", "rev-parse", "HEAD"], cwd=ROOT, text=True
        ).strip(),
        "source_dirty": bool(
            subprocess.check_output(["git", "status", "--porcelain"], cwd=ROOT)
        ),
        "requests_reserved": 0,
        "max_requests": MAX_CALLS,
        "rows": [],
        "scope": "Direct HTTP/TLS latency, not worker/render-loop latency. Frozen decision clock. Synthetic accepted setup; idle-human counterfactuals are not learned predictions or an optimal policy.",
    }
    for name in CASES:
        directory = encounters / name
        data = json.loads((directory / "prepared.json").read_text())
        job = data["job"]
        job_path = directory / "job.json"
        job_path.write_text(json.dumps(job))
        request = json.loads(
            subprocess.check_output(
                [str(requester), str(job_path), args.model, "--typesafe-tactic"],
                text=True,
            )
        )
        branches = [
            {
                key: r[key]
                for key in [
                    "tactic",
                    "horizon_ticks",
                    "player_arc_damage",
                    "first_player_arc_damage_after_ticks",
                    "rival_chalk_spent",
                ]
            }
            for r in data["rollouts"]
        ]
        report["rows"].append(
            {
                "case": name,
                "job": job,
                "request": request,
                "rollouts": branches,
                "baseline": data["baseline"],
                "setup": data["setup"],
                "future": data["future"],
                "expected_teacher_preference": {
                    "plain": "ProbeWeakArc",
                    "braced-after-probe": "PressureBrace",
                }.get(name),
            }
        )
    on, off = report["rows"][2:]
    if (
        on["request"] != off["request"]
        or on["rollouts"][0]["player_arc_damage"] != 0
        or off["rollouts"][0]["player_arc_damage"] != 3
    ):
        raise RuntimeError(
            "Expected exact observation alias with different wave outcomes"
        )
    report["observation_alias"] = {
        "cases": CASES[2:],
        "identical_provider_requests": True,
        "probe_damage": [0, 3],
        "finding": "Current v5 observation omits scout positions. These cases cannot score positional model understanding.",
    }
    report["batched_request"] = batch_request(report["rows"], args.model)
    (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
    if args.live:
        report["calls"] = []
        plan = [(row["case"], row["request"], [row]) for row in report["rows"]]
        plan.append(("batch", report["batched_request"], report["rows"]))
        for name, body, rows in plan:
            reserve(report, output)
            call = {"id": name, "question_count": len(body["questions"])}
            report["calls"].append(call)
            try:
                response, elapsed, wire_hash = post(body, endpoint, key)
                call.update(
                    response=response, http_seconds=elapsed, wire_sha256=wire_hash
                )
                path = output / (name + "-response.json")
                path.write_text(json.dumps(response))
                for row in rows:
                    directory = encounters / row["case"]
                    extra = [row["case"]] if name == "batch" else []
                    validated = json.loads(
                        subprocess.check_output(
                            [
                                str(validator),
                                str(directory / "job.json"),
                                str(path),
                                *extra,
                            ],
                            text=True,
                        )
                    )
                    if name == "batch":
                        row["batch_choice"] = validated
                    else:
                        row["single_result"] = validated
                        spool = directory / "history.ai"
                        (spool / f"{row['job']['id']}.result.json").write_text(
                            json.dumps(validated)
                        )
                        subprocess.run(
                            [str(driver), "apply", str(encounters), row["case"]],
                            check=True,
                        )
                        row["accepted"] = json.loads(
                            (directory / "accepted.json").read_text()
                        )
                call["valid"] = True
            except (ValueError, OSError, subprocess.SubprocessError) as error:
                # Do not echo request headers, API error bodies or credentials.
                call["valid"] = False
                call["failure_type"] = type(error).__name__
            (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
    if args.live:
        report["usage_observed"] = {
            name: sum(
                call.get("response", {}).get("usage", {}).get(name, 0)
                for call in report["calls"]
            )
            for name in ["input_tokens", "output_tokens"]
        }
        report["calls_without_observed_usage"] = sum(
            "response" not in call for call in report["calls"]
        )
        (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
    print(output / "report.json")


if __name__ == "__main__":
    main()
