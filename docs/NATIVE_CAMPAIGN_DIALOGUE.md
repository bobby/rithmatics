# Experimental desktop campaign dialogue

The newer opt-in [v16 accepted-history conversation](RIVAL_CONVERSATION.md) adds explicit reflection/rematch intent and pause state. This document retains the v15 comparison profile; its worker configuration is shared, but old requests remain pinned.

[#81](https://github.com/bobby/rithmatics/issues/81) connects [accepted rival memory](GROUNDED_RIVAL_MEMORY.md) to native Ask Sera. It is an explicit development option; ordinary launch keeps v8/review-v2. The [measured semantic failures](DIALOGUE_EVIDENCE.md#actual-result-and-decision) still prevent default promotion. No new hosted calls are part of this implementation or its tests.

## Launch on macOS

Close Godot before rebuilding, then in the repository:

```sh
python3 tools/build.py
godot --headless --path godot --editor --import --quit
godot --path godot --xr-mode off -- --campaign-dialogue
```

Play the ordinary circle/breach/Study/rematch loop. **Ask Sera · experimental campaign memory** uses a durable sourced request; its button becomes **Cancel Sera request** while waiting. Approved responses show the training rule and **Memory at request** with Player's outcome counts and actual Study source. That snapshot is historical; subsequent play does not rewrite it. Missing workers still expire/cancel through the existing provisional 120-second session wait. Scripted combat remains available. Tactics remain an independent checkbox.

Launching Godot alone does not call a provider. To use the separately configured model worker, set credentials **only in its terminal**. For the explicit Snap/Savant profile:

```sh
# SUBQ_API_KEY must already be set in this terminal; do not put it in Godot/project files.
export RITHMATICS_LLM_PROFILE=experimental-subq-v1
export RITHMATICS_LLM_URL=https://api.subq.ai/v1/chat/completions
export RITHMATICS_LLM_MODEL=subq-savant-1.4
export RITHMATICS_LLM_PROVIDER_ID=subq
export RITHMATICS_LLM_API_KEY="$SUBQ_API_KEY"
export TYPESAFE_ENDPOINT=https://api.subq.ai/v1/systemone
export TYPESAFE_MODEL=subq-snap-1.3
export TYPESAFE_PROVIDER_ID=subq
export TYPESAFE_API_KEY="$SUBQ_API_KEY"
export RITHMATICS_TACTIC_PROVIDER=typesafe
export RITHMATICS_REVIEW_PROVIDER=typesafe
export RITHMATICS_LLM_JSON_MODE=schema
unset RITHMATICS_REVIEW_MODEL
cargo run --locked -p ai_worker -- --watch \
  "$HOME/Library/Application Support/Godot/app_userdata/Rithmatics — Chalk laboratory/demo-history-v2.ai"
```

Use the actual save location from [README](../README.md#saves-and-model-worker) if overridden. Do not reset an exhausted spool to repeat work; its ordinary worker limits remain **24 physical attempts/spool, two attempts/job, one-hour watch**. These are separate from the consumed research allowances. Running this worker can incur charges; it has no dollar billing cap. This document supplies configuration, not an instruction for agents to spend a new inference allowance.

The explicit profile pins Savant 1.4 and Snap 1.3, requires schema mode, an explicit choice endpoint and choice-based tactics/review, and rejects incompatible configuration. It never inherits the generic TypeSafe endpoint when this SubQ profile is selected. Savant chat transport uses temperature 1, low reasoning effort, 4,096 completion tokens and a 45-second total HTTP request timeout. Snap review keeps its four batched questions and 12-second timeout; tactics retain eight seconds. Requests have no implicit protocol retries; any spool retry needs another counted attempt. Responses remain bounded to 64 KiB. Incomplete/refused chat output or a returned model identity differing from the configured pinned model is rejected. Generic worker settings remain unchanged. The ordinary native chain wait can expire before a slow revision chain finishes.

This is compatibility configuration tested with localhost responses, not a claim of live native participation, game-quality dialogue, realtime tactic quality or Android/device support. Hosted evaluation must use a separately authorized scope.

## Authoritative and deterministic boundaries

`QueueCampaignDialogue` is a System command carrying a boxed `RivalMemorySummary`. The local authority derives it from its complete accepted journal. Before append, it requires exact equality with a fresh canonical query. The core validates bounds and the current state it can establish (version, Player ownership, counters, encounter and progression). Complete historical source verification belongs to the authority, which has the journal; pure core has no filesystem/history-query dependency.

New **sera-v15 / sera-review-v7** and **dialogue-evidence-v3** pin this summary in `evidence.accepted_memory`. They inherit the v14 future-brace rule and current geometry. Generation still proposes only observation/lesson/text, never replacement counters, rewards or new rules. Review/revision carry the same snapshot, including its original event cursor; AI bookkeeping does not silently replace it. Current-state/teaching-context changes still invalidate results. Only a Supported review displays the source-backed draft.

The root's canonical prefix is checked again on reopen and full audit, including roots archived behind a checkpoint. An incremental event reducer validates each root in linear time with bounded working memory. Ordinary duplicate-command receipts are returned before freshness checks; retries do not append or queue twice. Failed validation/persistence commits no job. A post-commit uncertainty still stops writes until reopen.

Value/source equality is scoped to the current stream. It is not authentication of an arbitrary imported journal, nor a claim to distinguish identical public evidence copied from elsewhere. Existing checksums are not signatures; use full audit for imported histories. The Android relay's separate save-stream/request-hash binding remains unchanged.

No original State/RivalMemory field, old command decision, prompt template or default changes. New optional evidence is omitted from historical jobs. New executables read old saves; older executables cannot understand the new command/versions. Save and `.history/` still travel together.

## Verification and remaining gates

```sh
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
python3 tools/build.py
python3 tools/smoke.py /opt/homebrew/bin/godot
```

Authority tests cover canonical/tampered sources, authorization, expired/changed contexts, rejected revision, hidden drafts, accepted-source snapshots, duplicate receipts, checkpoint/reopen and prefix audit. A localhost-only worker test sends exactly one Savant-shaped generation and one batched Snap-shaped review through the actual HTTP provider, parses them and commits the chain. It is synthetic transport evidence.

The native smoke performs a real accepted win/Study, concession and rematch, uses the actual pending/cancel button, injects explicitly synthetic results into its isolated sidecar, reopens between generation/review and inspects the approved source. A fresh Godot process must restore its exact sourced-dialogue snapshot without changing journal bytes. Required markers include `RITHMATICS_CAMPAIGN_DIALOGUE_OK` and `RITHMATICS_CAMPAIGN_RESTART_OK`. No response is from a hosted model.

The [fresh direct-HTTP v15 assessment](CAMPAIGN_EVALUATION.md#actual-result-and-decision) matched 16 authored labels and approved three of four chains, but withheld novice guidance and did not demonstrate specific historical/relationship recall. Several actual live desktop rematches and broader semantic evidence remain needed before promotion. Quest/Aura launch, physical tracking, frame pacing, spatial stability and comfort remain unverified hardware gates. The milestone is not complete.

Local acceptance: all 207 workspace Rust tests, all-target Clippy, rebuilt strict native smoke (both fresh-process baselines), existing 11 SubQ mocks, the prior 28-case grounded-memory formatter and the 25-body frozen Jev offline preflight pass. Two independent agents reviewed authority and client/worker paths; follow-up negative profile tests and source-capture simplification address their findings. Final CI/readiness is tracked on PR #82. These are synthetic/software checks; no hosted inference, allowance consumption or hardware validation occurred.
