# Local inference-job contract and issue #11 audit

The first demo's provider integration runs in the separate `ai_worker` process.
The headless core accepts typed outcomes and owns validation; Godot performs no
provider HTTP calls or credential reads. This contract covers local authority
and the credential-free Android development relay. It is not production remote
multiplayer, untethered Android transport or a guarantee of model quality.

## Provider provenance

New worker endpoints require a configured logical service label:

- Chat endpoint: `RITHMATICS_LLM_PROVIDER_ID`, for example `ollama-local`.
- System One endpoint: `TYPESAFE_PROVIDER_ID`, for example `typesafe`.

Labels contain 1–64 ASCII letters/digits, dots, underscores or hyphens. Missing
or invalid labels fail before HTTP. Do not use endpoint URLs or credentials as
labels. The worker attaches `provider_id` after parsing; an upstream response
cannot supply or override it. Labels describe operator configuration, not
cryptographic verification of a vendor or loaded weights. Review-model overrides
use their endpoint's provider label and the actual returned model identifier.

Every new provider execution through the worker spool must identify its provider
before a result file is published. IDs accompany the model identifier, prompt
version, response-content hash, token usage and accepted typed output in domain
history. Core validation checks the bounded label; it does not grant new actions
or trust the generated prose because a provider is named.

`provider_id` is additive optional result metadata under domain protocol v2,
separate from storage format 3. Legacy accepted outcomes/result files deserialize
with an absent label and remain unattributed; no endpoint/provider is guessed
from a model name or current configuration. Offline raw-response parsers likewise
cannot invent a source. Accepted history replays recorded outcomes without HTTP.
Use the current reader/writer when retaining new metadata; do not treat older
binaries that ignore unknown fields as safe metadata-preserving writers.

## Acceptance evidence

| Issue #11 requirement | Authoritative implementation and verification |
| --- | --- |
| Typed visible observations, legal actions, dialogue/story outcomes, context/version guards | `game_core::ai`, `simulation::Command::CompleteAi`; worker contract tests and original v2–v12 exact request fixtures. Generated text is narration, not permission to issue a command. |
| Durable IDs/outbox, bounded retry/deadline/cancellation and idempotent effects | `state_local::sync_ai`, `ai_worker::spool`, worker/scheduling/review/bridge tests. 24 call reservations per spool, 2 attempts/job, 16 encounter jobs with review-chain reservation. One optional revision; no implicit HTTP retry or redirect. |
| Provider/model/prompt/schema identity, accepted outputs and artifact hashes | Explicit new provider labels; `ModelResult`, accepted `AiCompleted` events and event envelopes carry model/prompt/hash/usage/output plus enclosing domain schema/rules versions. Provider-provenance HTTP/worker/history integration and legacy live-result round-trip tests. |
| Invalid/stale results, timeouts, missing worker/outage and fallback | Core/state job/scheduling/bridge tests, spool failure/budget tests, native `dialogue_wait` checks and strict Godot smoke. Tactics use 180-tick lookahead and 120-tick grace; worker HTTP limits are 8 seconds, or 12 for evidence-bearing review. |
| Credential isolation and documented budgets | Worker-only explicit environment; configured labels, not URLs/keys, enter results. Mock integration checks request bodies and persisted results exclude credentials. README documents token accounting/call caps and absence of a dollar cap. |
| Real dialogue and typed choices plus deterministic CI fixtures | Retained local v8 generation/review run, v5 counterplay/rematch/worker-outage run and actual Jev atomic-review transport measurements, with exact requests/results/digests/provenance. These are distinct evidence scopes, not interchangeable quality passes. |
| Only validated commands mutate gameplay | System actor, job/context/version/kind/phase/turn/resource checks remain authoritative. Duplicate/stale/malformed outcomes cannot spend chalk or grant rewards. Study requires an accepted breach; model text cannot unlock a technique. |

The missing-worker dialogue policy is a **120-second client-session monotonic
deadline** across generation/review/revision, with explicit Cancel. Reopening
grants recovered work a fresh client-session wait; it does not inject wall-clock
reads into deterministic core logic. Tracking/focus recovery checks expiry before
using a late answer. Persistence uncertainty stops mutations until reopen.

See [review and outage details](REVIEWED_DIALOGUE.md),
[tactical scheduling evidence](RIVAL_COUNTERPLAY.md),
[local history and audit](LOCAL_STORAGE.md),
[Android relay limits](ANDROID_AI_BRIDGE.md), and
[bounded Jev diagnostic execution](ATOMIC_REVIEW.md#bounded-execution-preflight).

## Fresh provider-identity measurement

The clean `2a2f4fa` [local report](../fixtures/ai/provider-provenance-live-v1.json)
records one actual request using the already installed, unchanged R7B artifact.
The existing one-call worker enforced one reservation/attempt, no retries or
warmup. It returned a legal typed tactic with `provider_id=ollama-local`; the
accepted event, snapshot and full history audit/reopen match. Rival chalk was
charged 600 once. The report retains job/request/result, source/executable/model
hashes, usage and accepted state/events. No hosted call or new download occurred.

Whole-worker elapsed time was about 6.40 seconds, including process/HTTP overhead.
The game clock was frozen at the due tick. This is actual provenance/transport
and replay evidence, not proof of the native tactical lookahead/grace deadline,
useful action selection, dialogue accuracy or headset behavior. Raw-response
bytes were not retained by the worker; its response hash identifies canonical
parsed response content. The recorded ModelResult is the accepted artifact.

## What this does not establish

The actual local v8 loop persisted/replayed correctly but manual review found
accepted role/target errors. Bonsai reviews and later boolean diagnostics also
failed semantic quality. Typed outputs, a provider label and replay equality do
not prove narrative truth, useful tactics or realtime headset performance.
Production model promotion and the milestone's accurate-dialogue/hardware gates
remain open. The explicit Jev diagnostic allowance remains unapproved; this work
does not authorize another paid call or reset any existing ledger.

The sidecar remains a single-user development boundary. There is no dollar
spending cap, new automatic paid retry, cloud deployment or production client
credential distribution. Calls and token usage are bounded/documented rather
than presented as a hosted price guarantee.
