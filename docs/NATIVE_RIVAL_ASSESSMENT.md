# Bounded native rival assessment preparation

Issue [#98](https://github.com/bobby/rithmatics/issues/98) prepares the next live-quality measurement after the [synthetic native integration](NATIVE_PROVIDER_SESSION.md). No hosted run is authorized or recorded here. The previous campaign allowance is closed and cannot be reused.

## Scope for fresh owner approval

Use the ordinary Godot scene loop, GDExtension, local authority and unchanged worker in a private project/save. The four dialogue checkpoints are initial unpaused Teaching, post-breach Reflection, post-Study Rematch, and paused Teaching in duel 2. Two ordinary scheduled tactical turns run in each duel. Player drawing/finish strokes are synthetic; only the tactical windows use ordinary wall-clock advancement. A second native process verifies exact state/source recovery before the rematch, followed by stopped-worker cancellation.

| Bound | Prepared value |
| --- | --- |
| Models | SubQ Savant `subq-savant-1.4` for generation; Snap `subq-snap-1.3` for tactics and batched four-question review |
| Endpoints | `https://api.subq.ai/v1/chat/completions` and `https://api.subq.ai/v1/systemone` |
| Physical requests | At most 24 total: up to 16 dialogue stages, at most 8 tactical requests including possible cancellation |
| Retries/warmups | Zero hosted retries and zero warmups; one attempted request per job |
| Revision | Existing single revision per dialogue chain; no threshold changes |
| Output | Existing 4096-token Savant cap, low reasoning, temperature 1 |
| Time | 40-second chat / 6-second classification socket waits; 900-second parent session limit |
| Guard | $20 conservative accounting guard at assumed $10/M input and $50/M output, estimating input tokens by request bytes+4096; **not an invoice cap or current price quote** |
| Allowance | `build/evaluations/native-rival-v1-allowance/`, exclusive durable claim, never reset/resume/reuse |
| Failure | Stop after transport, HTTP, model identity, truncation/refusal, invalid output, secret echo or integrity failure; preserve partial/uncertain receipts |

The scope measures actual choices and withholding; it does not require a predetermined tactic or assume all four lines are approved. Protocol completion is labeled `completed_requires_semantic_review`, never a semantic pass. A terminally withheld reply remains withheld. Timing fallback/late cancellation is measured without freezing combat. The driver counts scheduler transitions instead of inferring turn count from a due-tick threshold, including when late fallback shifts subsequent turns.

## Offline preparation and mocks

Close the ordinary laboratory before building. From this repository:

```sh
python3 tools/build.py
python3 tools/evaluate_native_rival.py --prepare build/evaluations/native-rival-prepared
python3 tools/evaluate_native_rival.py --mock build/evaluations/native-rival-prepared --output build/evaluations/native-rival-mock
```

Preparation compiles host tools offline, copies read-only private worker/formatter/parser/auditor executables and the Godot project/extension, imports that project, and pins their hashes plus source commit, drivers, Godot binary/version, endpoints/models and limits. Rebuild the extension first. Saves stay under the fresh output directory; the ordinary manifest is hashed before/after and never used as the test authority. Keep ordinary play closed. Preparation and mock mode read no credentials or `.env` files and cannot forward to hosted providers. Use fresh directories; stopped runs cannot resume. The planned second-process restart within one running assessment is separate from restarting a stopped assessment.

The report, checkpoints, full audited history, canonical and exact wire request/response JSON, parsed results, worker reservations and allowance receipts are retained. No Authorization header is recorded. The real key lives only in the parent relay; Godot and the worker get process essentials and dummy local-relay credentials. Camera/room/location/player data are not test inputs. Socket waits alone are not whole-response deadlines; the parent session bound stops its owned processes, labels in-flight work uncertain and retains its reservation. Such a request may still be billed; never rerun it.

```sh
python3 tools/test_native_assessment.py /opt/homebrew/bin/godot
```

Tests run three synthetic native sessions: ordinary approval/revision, universal withholding plus a late first tactical result and actual fallback, and legal chalkling choices in all four turns. Both projectiles and actual scout creation count as charged actions. Guards cover one-use claims, duplicate attempts, transport/HTTP402 failure, malformed/oversized/truncated/model-mismatched replies, literal and escaped credential echo, exhausted budget, changed request bodies, executable/extension-registry tampering, dirty hosted source, changed checksums and paired plan/checksum replacement (including whitespace-only rewrites). All provider I/O is mocked or loopback-only. CI runs this after the existing strict native integration.

## Hosted execution — only after approval

After the stack is reviewed/merged, rebuild and prepare from the exact clean intended source. Inspect `plan.json` and `plan.sha256`; hosted execution refuses changed source, drivers, tools, project sources/extension registry, Godot binary, endpoints/models or limits. Supply only `SUBQ_API_KEY` to the parent shell; do not pass it to Godot, source all private environment values, or print it.

The following command **incurs provider requests** and is reserved for a separately approved run:

```sh
python3 tools/evaluate_native_rival.py --execute build/evaluations/native-rival-prepared --output build/evaluations/native-rival-live --approval native-rival-v1-24-calls
```

The worker talks to a local recording relay, which verifies each exact body against the pinned formatter and the worker's newly reserved job/attempt before forwarding to the fixed endpoint. It synchronizes an exclusive global allowance receipt before I/O. Ordinary spool code can retry a local failed exchange, but the relay refuses a second hosted attempt and stops the session. Redirects, proxy environment overrides and implicit hosted retries are disabled. Recorded provider labels are `subq-native-relay`; relay verification/parsing adds overhead, so wait times include this development path and are not production network latency.

After a live run, independently inspect every draft/revision and approved displayed line against accepted sources: duel/arc recall, Player/Sera ownership, pause state, Study cause, rules and useful counterplay. Report withholding, late/canceled tactics, charged attacks, wait times, usage and failures. Do not promote defaults or close #15 based on a model verdict or clean replay. This remains headless automation; rendered human playthrough, Quest/Aura placement/tracking, frame cadence, drift, lifecycle and comfort remain separate gates.

## Recorded offline preparation

Clean `e34c0c2` preparation and a full mock session pass on macOS ARM64 / Godot 4.7.2. The [retained receipt](../fixtures/ai/native-rival-preparation-v1.json) pins the plan, 37 prepared files and the complete mock artifact hashes. The mock made 14 synthetic requests: five generation, five review and four tactical calls, with exact restore and full audit. The global hosted allowance remains unclaimed; no provider credentials were read or hosted inference performed.

Local artifacts are `build/evaluations/native-rival-reviewed-prepared/` and `build/evaluations/native-rival-reviewed-mock/`. The approved live run must be prepared again from the clean intended source after review/merge; the historical receipt identifies this preparation and is not a license to reset an allowance or bypass source checks.
