# Future brace rules and accepted rival memory

This addresses the observation gaps from the [46-call evaluation](DIALOGUE_EVIDENCE.md#actual-result-and-decision), tracked in [#79](https://github.com/bobby/rithmatics/issues/79). It changes offline/opt-in evidence, not native model defaults. No new inference allowance or model-quality pass is implied.

## Future constructions versus current support

New opt-in **sera-v14 / sera-review-v6** uses **dialogue-evidence-v2**. It retains v13's current Player arc IDs and progression ownership, adding `evidence.diameter_brace_rule`:

- A valid diameter's endpoint arc and its immediate neighbors (`-1, 0, +1`, modulo 48) are eligible at each end: **three per endpoint, six per diameter**.
- Each eligible arc gains two support up to a cap of four. Overlapping/already supported/saturated arcs do not necessarily gain new support. “Six eligible” does not mean “six newly supported on every stroke.”
- These are numerical rules of the separate diameter-brace **training adaptation**, not canonical bind-point geometry. Physical braces remain unavailable in source-binding profiles, even after learning the training technique.

Current support, a future valid construction's footprint, material, damage and total resistance remain distinct. The new selected bracing lesson and review invariant explain the footprint even when the current circle has no brace. Generation, chat/atomic review, rejection/revision, stale-context validation and approved source snapshots share the same evidence. Older v13/v5 and preceding versions omit the new optional field and keep their previous wording.

## Event-derived memory

Pure Rust `RivalMemorySummary::from_accepted_events` folds a **complete, already accepted** domain stream in order. It does not validate imported histories. `LocalAuthority::rival_memory_summary()` supplies its complete in-memory history, including immutable archived segments loaded on reopen. Neither the original `State`/`RivalMemory` projection nor save/domain schema changes.

Rust computes current encounter, completed encounters, player wins, breached losses and concessions separately. Concessions count as completed encounters, never as breached losses or learning evidence. Rematched advances current encounter. Legacy access without an observed Study event stays distinct from enrolled/locked and learned progression.

The bounded summary retains:

- The latest accepted breach, with encounter, winner and arc, retained across a later concession. The legacy `State.memory.last_breached_arc` still clears on concession; its different historical meaning is unchanged.
- Player's actual `TechniqueLearned` event and its original Study source; it is **not replaced by a later breach**.
- At most the three most recent completed outcomes, while aggregate counts cover all accepted history.

Each selected record has a zero-based `event_sequence` position in that domain stream, counting all events, including unselected ones. It is not a command ID, duel number or global identity. References are local to the authority's stream; another save's references cannot be interpreted against this one. `history_event_count` bounds those positions. The query contains no inventories, seeds, model drafts/jobs, camera/room data or raw strokes. Memory growth is bounded; scanning the already loaded full history is linear, with bounded additional working memory. This does not claim constant-time queries or unbounded journal retention.

## Narration consumes facts; it does not compute state

`ai_worker::memory::memory_request` gives the model the computed summary and asks for **only `reply`**, at most 240 characters. Models no longer return replacement counters in this new path. The prompt distinguishes latest breach from learning source, source sequence from duel number, selected outcomes from complete history and unknown Sera progression from Player's actual learning.

`parse_memory_reply` rejects incomplete/refused/malformed responses, extra state fields, controls and oversized/empty replies. This is structural validation, **not semantic truth validation**. Replies remain proposals and this API commits no dialogue, reward or memory transition. Event-derived inputs cannot guarantee that generated prose obeys them.

The new research command `subq_eval memory-grounded-v3` and offline formatter consume the production core/backend query; `memory`, `memory-owned-v2` and retained reports remain unchanged. Native Ask Sera still uses v8/review-v2. The standalone prose-only narration API remains research-only. The [experimental native v15 teaching chain](NATIVE_CAMPAIGN_DIALOGUE.md) now consumes the same accepted memory query through durable review jobs and an explicit provider profile; fresh live quality is still unverified. There is no database, vector store, second campaign log or new background service.

## Reproduction and verification

```sh
python3 tools/prepare_grounded_memory.py --output /tmp/rithmatics-grounded-memory
python3 tools/test_grounded_memory.py
cargo test -p game_core --test future_brace --locked
cargo test -p state_local --test rival_memory --locked
cargo test -p ai_worker --test grounded_memory --locked
```

Preparation makes zero provider calls, reads no credentials and creates no allowance. It emits 28 authored development proposals (14 positive/14 negative), including future footprint and repeated/saturated constructions, plus two compact memory narration requests from eight/sixteen accepted synthetic encounters. These are development diagnostics, not held-out generalization or semantic success.

Tests compare the rule to actual deposited support across modular wraparound, overlap and saturation; maintain binding-profile restrictions; and exercise new review/revision/approval plumbing. Accepted mixed win/loss/concession histories cross the archive/checkpoint boundary, preserve the first arc-36 Study separately from the later arc-5 breach, bound retained evidence and match complete replay/reopen. Existing history decisions, frozen requests, native gameplay and consumed inference ledgers must remain unchanged. Clean `5815302` [offline identities](../fixtures/ai/grounded-memory-prepared-v1.json) retain 28 case/job/request hashes, two bounded memory summaries and narration-request hashes with zero provider calls. These describe native macOS ARM64 preparation, not cross-platform float identity. Final validation and independent reviews are recorded on PR #80. Hardware and fresh model quality remain unverified.
