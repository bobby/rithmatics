# Accepted-history rival conversations

Issue [#94](https://github.com/bobby/rithmatics/issues/94) follows the [v15 assessment](CAMPAIGN_EVALUATION.md#actual-result-and-decision): available memory did not make prose recall a specific event, and several replies presumed a pause. New **sera-v16 / sera-review-v8 / dialogue-evidence-v4** makes purpose, accepted source and pause state explicit. This remains opt-in. The [approved native hosted session](NATIVE_RIVAL_ASSESSMENT.md#actual-result-and-decision) now records four first-pass approved lines and four on-time tactical actions; broader semantic quality and hardware usability remain unproven.

## Play on macOS

Close the laboratory before rebuilding, then:

```sh
python3 tools/build.py
godot --path godot --xr-mode off -- --rival-conversation
```

For a toolchain-free build, use the [current Apple Silicon package](MACOS_EXPORT.md#recorded-rival-conversation-artifact).

Use the ordinary laboratory controls. Draw a circle, begin a duel and reach a breach or concede. **Reflect with Sera** requests discussion of the latest accepted outcome or Study event. Study an earned breach with the existing button, choose Rematch, and **Plan rematch with Sera** connects the selected historical source to current preparation. Before any completed encounter, or during active combat, **Ask Sera** retains ordinary teaching intent.

The selected anchor is whichever is later in accepted history: the newest recorded outcome or the actual Study learning event. Immediately after Study, the learning source takes precedence; a later concession becomes the new outcome anchor without erasing the old learning source. A concession is not a breach or a technique unlock. This bounded choice is a declared conversation policy, not an inferred personality or new combat rule.

Dialogue still uses a separate worker. The [existing experimental Snap/Savant configuration](NATIVE_CAMPAIGN_DIALOGUE.md#launch-on-macos) applies to this mode when explicitly launched by the developer. No worker/provider starts just by opening Godot. Without a worker, cancel the request or let the existing 120-second session wait expire; scripted combat remains available. Do not treat these instructions as agent authorization for more inference: the previous 32-request assessment allowance is closed after 26 calls. A live validation run needs a separately approved scope.

Use this flag on each launch; it is a session selection, not a change to ordinary defaults. `--campaign-dialogue` remains the separately pinned v15 teaching experiment, and selecting both flags fails before opening the save. Existing pending jobs keep their old versions. Rebuild client and worker together. New command/lesson variants are additive protocol 2; older executables cannot read histories containing them. Copy the save and its `.history/` together; the earlier `d1b21a6` Mac ZIP predates this profile.

## Contract and source display

| Intent | Trigger | Allowed observation/lesson |
| --- | --- | --- |
| Teaching | No completed preparation history, or active duel | Existing applicable teaching facts/lessons, plus explicit paused/unpaused information |
| Reflection | Won/lost outcome | One exact accepted historical anchor, `ReflectEncounter` |
| Rematch | Preparation after completed history | One exact accepted historical anchor, `PlanRematch` |

`QueueRivalConversationV1` carries a proposed accepted-memory summary. The local authority requires equality with its canonical complete-history query before append; archived roots are checked on reopen and full audit. Core validates known current-state/bounds and constructs `ConversationEvidence`: intent, current phase, training paused boolean (not tracker/focus availability), one typed sourced Outcome/Learning anchor (when applicable), and an available next action for reflection/rematch. Teaching retains its selected applicable lesson instead of a separate first-action suggestion. No model chooses replacement counters or learning causes.

Reflection/rematch selectable fact lists contain only that historical anchor. Separate `current_facts` retain the former current-context evidence (including the visible weak arc); they participate in freshness comparisons and focused review but cannot replace the historical observation. Redrawing a different weak arc with the same supported-arc list invalidates pending work. A generic current-state observation or teaching lesson cannot substitute structurally. Generation and both review transports additionally require the **prose itself** to recall the anchor, including its duel and arc when present, before generic advice. The schema alone cannot prove this semantic property; the review model can still fail. Explicit `paused=false` forbids unsupported resumption/pause claims; preparation is not a pause. Normal gameplay facts, profile restrictions, Player/Rival ownership and the original Study source remain authoritative.

The source panel shows conversation purpose, pause state **at request**, the remembered event and a suggested step at request. It preserves the approved historical snapshot when later play changes the board. Raw event positions and model-review instructions are not player-facing controls. The source is evidence for the line, not a claim that the remembered condition still describes the current board.

The existing durable generation→review→one revision→review path remains: drafts stay hidden until Supported, current-context changes invalidate stale results, cancellation/timeout retire work and duplicate results cannot display twice. Pause/phase/learning changes cannot be hidden by retaining an old anchor. Source/progression/inventory checks remain atomic; model text grants no reward, technique, chalk or new combat behavior. No threshold, resource rule or tactical default changes.

## Validation and limitations

```sh
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
python3 tools/build.py
python3 tools/smoke.py /opt/homebrew/bin/godot
```

Authority tests cover actual breach→Study→rematch→concession anchor selection, Player scope/canonical source rejection, stale pause/Study results, hidden drafts, one revision, immutable source, duplicate receipts and archive/checkpoint/reopen without model-granted resources. Worker tests exercise new generation/review bodies and unchanged atomic thresholds, and compare all ten actual retained v15 generation/review request values to their original report.

Native smoke uses isolated saves and explicitly synthetic responses. It exercises the real pending/cancel button, earned breach, reflection, Study/rematch, process reopen between generation/review and source-panel content. `RITHMATICS_RIVAL_CONVERSATION_OK` is required. A separate fresh Godot process must restore the exact complete snapshot/source with unchanged manifest bytes (`RITHMATICS_CONVERSATION_RESTART_OK`), alongside both existing restart baselines. The Mac exporter now requires this third restore case for future builds; old package receipts are unchanged.

These tests establish contract/UI/persistence behavior, not model recall, relationship development or realtime quality. Fresh held-out semantic examples and actual native desktop provider sessions remain necessary before promotion. Quest/Aura launch, tracking, frame pacing, drift and comfort still need physical devices. The first-playable milestone remains incomplete.
