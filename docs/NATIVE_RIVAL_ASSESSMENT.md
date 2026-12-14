# Bounded native rival assessment

Issue [#98](https://github.com/bobby/rithmatics/issues/98) prepared the native assessment after the [synthetic integration](NATIVE_PROVIDER_SESSION.md). The owner-approved run completed on clean merged main `67bbd10`; [#101](https://github.com/bobby/rithmatics/issues/101) records its evidence below. This document authorizes no further calls. Both this allowance and the previous campaign allowance are closed.

## Approved scope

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

## Recorded hosted execution — allowance closed

Execution used a fresh preparation from exact clean merged source. The original plan digest, drivers, private tools/project sources/extension registry, Godot binary, endpoints/models and limits were checked throughout. The parent launch selected only the existing SubQ key from the ignored credential file and passed it to the relay environment; Godot and worker received dummy relay credentials. No credential value or Authorization header is retained.

The following is the completed execution record, **not an instruction to rerun the spent allowance**:

```sh
python3 tools/evaluate_native_rival.py --execute build/evaluations/native-rival-hosted-prepared-67bbd10 --output build/evaluations/native-rival-hosted-67bbd10 --approval native-rival-v1-24-calls
```

The worker talks to a local recording relay, which verifies each exact body against the pinned formatter and the worker's newly reserved job/attempt before forwarding to the fixed endpoint. It synchronizes an exclusive global allowance receipt before I/O. Ordinary spool code can retry a local failed exchange, but the relay refuses a second hosted attempt and stops the session. Redirects, proxy environment overrides and implicit hosted retries are disabled. Recorded provider labels are `subq-native-relay`; relay verification/parsing adds overhead, so wait times include this development path and are not production network latency.

After a live run, independently inspect every draft/revision and approved displayed line against accepted sources: duel/arc recall, Player/Sera ownership, pause state, Study cause, rules and useful counterplay. Report withholding, late/canceled tactics, charged attacks, wait times, usage and failures. Do not promote defaults or close #15 based on a model verdict or clean replay. This remains headless automation; rendered human playthrough, Quest/Aura placement/tracking, frame cadence, drift, lifecycle and comfort remain separate gates.

## Recorded offline preparation

Clean `e34c0c2` preparation and a full mock session pass on macOS ARM64 / Godot 4.7.2. The [retained receipt](../fixtures/ai/native-rival-preparation-v1.json) pins the plan, 37 prepared files and the complete mock artifact hashes. The mock made 14 synthetic requests: five generation, five review and four tactical calls, with exact restore and full audit. At that offline preparation the global hosted allowance was unclaimed; no provider credentials had been read or hosted inference performed.

Local artifacts are `build/evaluations/native-rival-reviewed-prepared/` and `build/evaluations/native-rival-reviewed-mock/`. The completed hosted run used a separate fresh preparation from merged main. This historical offline receipt does not authorize resetting an allowance or bypassing source checks.


## Actual result and decision

The [unaltered live report](../fixtures/ai/native-rival-live-v1.json), SHA256 `fda25934e413f39dd93566faed6990b854e925d5d539660ec8507a580e361b83`, retains all 12 actual requests/responses. The [execution receipt](../fixtures/ai/native-rival-execution-v1.json) pins clean `67bbd10483fdb9a274919b2af090a672d726c01a`, plan `4e264a145723a8632f84f1d9e233d426e6f0a46ea77b4bd21adaf430253d4bb6`, 37 prepared files and all 12 durable reservations. All 115 run artifact hashes match. The 76.174-second session completed with zero retries, warmups, failures, revisions or unavailable results. **Twelve unused request slots are closed**; never reset/reuse/resume the allowance.

| Measure | Actual result |
| --- | --- |
| Dialogue | 4/4 approved on first review: initial Teaching, Reflection, Rematch, paused Teaching |
| Tactical participation | 4/4 accepted and acted at their due ticks 180/420 in each duel; no fallback or expired tactical result |
| Actual counterplay |Plain defense: two 3-damage round waves. Braced rematch: two 4-damage saw waves. Each action charged 600 chalk once and targeted exposed Player arc 9 |
| Persistence/recovery |Exact full snapshot/source restore in a new Godot process; full command re-decision; original breach→Study learning retained; stopped-worker request canceled with no further HTTP calls |
| Savant generation | 4 calls; relay median 11.614s, range 4.866–19.941s; 7,885 input / 2,409 output tokens |
| Snap tactics | 4 calls; relay median 1.332s, range 1.045–1.442s |
| Snap review | 4 calls; relay median 1.369s, range 1.195–1.524s; combined Snap usage 11,838 input / 0 output tokens |
| Native dialogue waits | 8.138s initial, 22.578s reflection, 8.024s rematch, 20.735s paused teaching |
| Accounting guard | $2.24244 reserved under conservative assumptions; **not an actual charge or invoice** |

The [separate prose inspection](../fixtures/ai/native-rival-prose-review-v1.json) covers all four drafts, all of which were displayed. Reflection recalls Player's win over Sera's circle in duel 1 at arc 36. Rematch explicitly recalls Player learning diameter bracing through Study of that original breach. The initial unpaused line makes no resumption claim; When play resumes occurs only in the deliberately paused teaching context. Its repair advice targets current Player arc 9, retains accumulated damage and describes paid material up to three coats. Primary and independent inspection found no clear unsupported mechanic, role reversal, false learning cause or unsupported pause claim in these four lines. Independent read-only full re-decision reproduces 178 batches/243 events without changing journal/archive bytes.

This demonstrates actual native scene/worker participation in a bounded headless session, including recorded round→saw changes after bracing and source-specific recall. It is not a controlled causal comparison with v15, a held-out semantic corpus, longer relationship development, unrestricted spatial planning or a rendered human playthrough. Prose mostly follows supplied training guidance, and the UI repeats structured observations before prose that often repeats them again. Generation waits of 8–23s including review are acceptable to this experiment's deadline, not proof of good conversational pacing. Relay validation/parsing overhead is included; socket times are not production latency measurements.

**Decision: keep the mode experimental and preserve ordinary defaults.** The selected native-live gate has encouraging evidence; broad semantic reliability, richer character/encounter variety, actual rendered play and all Quest/Aura placement/tracking/frame/drift/lifecycle/comfort criteria remain under #15. No new prompt, threshold, gameplay rule or default was introduced to obtain this result.
