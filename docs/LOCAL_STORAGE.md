# Local save checkpoints and recovery

The first-playable local backend stores domain commands/events and projections independently of Godot. It is a single-writer, bounded local store, not the remote multiplayer authority.

## Format and files

The existing `demo-history-v2.json` name continues to identify the v2 magic rules. Its current **storage container version is 3**; domain protocol/schema remains 2. The manifest contains an exact-JSON payload and SHA-256 checksum. The payload pins the rules/protocol, a persistent stream identity, an optional checkpoint, immutable segment references and recent batches.

The sibling `<save-path>.history/` directory contains content-addressed history segments. A checkpoint contains state, format version, native OS/architecture and a cursor of command-batch count, event sequence and logical tick. Empty-event accepted commands advance batch count and preserve their receipts without incrementing event revision. Every 128 accepted batches, the tail moves to a segment and the checkpoint advances. `LocalAuthority::checkpoint()` can request the same boundary explicitly.

All full history remains available for duplicate results, model outcomes and decisive-breach replay. Command receipts are indexed in memory, including archived and no-op commands. `event_envelopes()` derives stable stream/sequence identity, tick, encounter, domain schema/ruleset and causation actor/command ID from accepted history. The causation actor is the command issuer, rather than necessarily the damaged or attacking entity.

## Commit and restart

A transaction first decides against the current state. Any new archive is written, synced, renamed and directory-synced before the new manifest can reference it. The manifest is written through a synced temporary file, renamed and parent-synced. Only then do the live projection and receipt index advance. A failure before manifest rename leaves the previous save authoritative. Unreferenced archives from an interrupted attempt are ignored and an identical retry can reuse them.

If directory sync fails after manifest rename, the commit may already be visible. That authority rejects further commands/checkpoints until closed and reopened, rather than overwriting an uncertain result. A retry after reopening uses the original command ID to recover its recorded outcome. OS-held file locks exclude other writers and release after process exit or death. Closing an authority also explicitly unlocks before its descriptor closes, so a descriptor briefly inherited across fork cannot extend that authority's lifetime. The `.lock` and `.pending` root-file suffixes are reserved to prevent the lock or temporary file from aliasing the history itself.

Restart verifies the raw manifest checksum, protocol/rules versions, every referenced segment's size/checksum, batch/event sequence continuity, unique command IDs and checkpoint cursor/platform. It restores the previously committed projection and re-decides only tail batches. It still reads retained prefix history for receipt lookup and learning replay; this is not a claim of constant-time or constant-memory recovery. Normal saves rewrite the bounded tail/checkpoint manifest rather than the full historical log.

## Upgrade and compatibility

Format-2 journals derive a stable stream identity from a domain-prefixed hash of their original bytes; read-only reopen and the first upgrade preserve it. They are fully re-decided on open and remain unchanged during a read-only open/audit. On the first accepted write or explicit checkpoint, the original bytes become a verbatim immutable `legacy-v2-<digest>.json` archive before the format-3 manifest replaces the save. The upgrade preserves inventory, rival memory, canonical strokes, accepted model outputs and command IDs. The archived original is also the pre-upgrade backup. Old executables reject the format-3 container; they must not be used to edit an upgraded save.

V1 magic-rule histories remain unsupported and untouched. Incompatible rules, schema, checkpoint format or native platform are rejected rather than reset. Same pinned native build/platform is the supported persistence determinism domain. Rapier uses `enhanced-determinism`; no Android/x86/WASM bit-identity claim follows from compilation or a fixed timestep. Cross-platform save migration and schema changes beyond the documented format-2 upgrade need a separate validated migration.

## Integrity and full audit

Checksums detect accidental damage; they are not signatures or an authenticated snapshot-import protocol. The fast path trusts a checksum-valid projection previously written by this backend. Do not feed remote/player-supplied checkpoints into this loader as authoritative state. This boundary permits tail-only command re-decision. An explicit audit reconstructs every batch from the initial state and compares both the saved checkpoint and current projection, without provider calls:

```sh
cargo run --locked -p state_local --example journal_audit -- '/absolute/path/to/save.json'
cargo run --locked -p state_local --example journal_audit -- '/absolute/path/to/save.json' --checkpoint
```

Close the game first. The default audit requires an existing regular history file and does not rewrite domain history; a missing/typo path fails rather than creating an empty successful audit. `--checkpoint` verifies full history, commits a checkpoint, reopens and checks the restored state. The output reports recovery cursors/counts and a stable stream ID, not credentials or camera data. Keep source-format-2 saves unmodified if you need old-format copies; after upgrade the verbatim legacy segment preserves that original history.

## Retention

The manifest plus all referenced archive bytes must fit within 64 MiB. Oversized commits fail before writing new archives or replacing readable history. Nothing is automatically deleted; unreferenced files after failed attempts are also left alone and are excluded from the referenced-data budget, so this is not a whole-directory disk quota. Keep the manifest and its history directory together, and preserve the sibling AI spool when moving a local save. Deletion/archival beyond this first-demo limit and remote catch-up remain future work.

The loader rejects missing/corrupt referenced files without overwriting the save. Do not remove a live lock file to bypass writer exclusion. `journal_audit` verifies all retained accepted outcomes; it never requests replacement model output or regenerates a past story.

## Recorded upgrade audit

[The recorded audit](../fixtures/storage/checkpoint-upgrade.json) uses clean source `0d6a645` and the existing real-model-history fixture, without inference. Two read-only audits returned the same stream ID and left the format-2 bytes unchanged. The explicit checkpoint then restored 20 batches / event sequence 43 / tick 180 from storage format 3 with zero tail batches to re-decide; full replay still matched. The verbatim original archive is 51,696 bytes and the manifest is 17,183 bytes. This is recovery-path evidence, not a general timing or memory benchmark. Nonempty tail recovery, archived/no-op receipts, pending jobs/strokes and interruption cases are covered by the checkpoint tests.
