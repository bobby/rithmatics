# SpacetimeDB 2.18.0 feasibility

Decision for #13: **defer adoption for the first playable demo**. Keep the
independently playable local event-sourced authority. SpacetimeDB remains a
credible candidate for the later remote-authority/PvP milestone: actual local
module, transaction, view and recovery checks passed. The spike is not a
production backend or evidence of remote multiplayer readiness.

## Tested scope

The [isolated experiment](../experiments/spacetimedb/README.md) pins the official
module crate, Rust client SDK, CLI and standalone server to 2.18.0. It builds
the existing `game_core` into `wasm32-unknown-unknown` and a native SDK client
with Rust 1.99.0 on macOS ARM64. Neither the core nor Godot adapter takes a new
dependency. The server is bound only to 127.0.0.1; no cloud account, deployment,
global installation or model call is required.

One synthetic scripted duel targeting at least 240 ticks uses a 193-point freehand-style circle in
four ordered chunks. Two distinct identities subscribe to public projections
and caller-filtered private views. These checks exercise the actual database:

- Accepted chunks atomically update inventory, snapshot, domain batches/events
  and command receipts. Retrying a receipt does not spend chalk again.
- A deliberate error after all writes rolls back the charged chunk and its
  receipt. Conflicting IDs, stale revisions, forged system commands and foreign
  ownership are rejected. The expected circle costs 2,011 of 20,000 chalk.
- Successful no-op commands retain their batch/receipt although event revision
  does not advance. The main stream has 250 batches, 264 events, one no-op and
  seven client receipts; the second identity has its own batch/receipt.
- Caller-filtered inventory and receipt views return the caller's rows. A raw
  subscription to private snapshots is rejected. Public projections contain
  visible defenses/cursors, not inventory, canaries or hidden scout routes.
- The scheduler advances real core commands and a scripted rival. Accepted
  history must include a rival plan and actual localized player arc damage. Explicit
  history is exported by the database owner; native Rust re-decides every
  request, compares emitted events and rebuilds the exact final snapshot.
- Explicit SDK disconnect/reconnect and graceful server stop/restart retain
  identity, chalk, snapshots, domain history and receipts. A post-restart retry
  still does not charge twice. Paused encounters stay paused after restart.

The Rust view API required an indexed owner filter for receipt access; an
unindexed `.iter()` scan did not compile. No core incompatibility remained in
the tested module. These results cover this fixture, SDK and host, not arbitrary
core commands or cross-platform determinism.

## Measurements and limits

The [clean d80f570 run](../fixtures/platforms/spacetimedb-local-feasibility-v1.json)
delivered 243 projection updates, reaching 241 ticks before pause and verifying
a real rival wave dealt 3 damage to player arc 9. Each newly
delivered projection row encoded to **23,352 BSATN bytes**, about **5.67 MB** in
new rows over the duel. This excludes old-row deletes, protocol envelopes,
receipts and compression, so it is not measured wire bandwidth. Full JSON
defenses are rewritten on each tick; this prototype also widens f32 coordinates
through a JSON Value, inflating decimal text. Neither serializer choice nor
projection size is an inherent SpacetimeDB requirement; replication needs compact geometry,
change-based projections and a measured update rate before a mobile trial.

That run took about 4.02 s to reach 241 ticks plus pause, with median/p95
same-host projection age about 18.5/23.7 ms (maximum 29.1 ms). Explicit reconnect
took about 17 ms; server restart through subscribed recovery took about 0.72 s. These are single
debug-build loopback observations, including local scheduling/processing. A
nominal 60 Hz schedule is not proof of 60 Hz under load or a headset latency
budget. The retained report records its own measurements and source/artifact
hashes; use it rather than extrapolating these single-run numbers.

No remote network, mobile SDK integration, many-encounter load, automatic SDK
reconnect, abrupt crash, power loss or storage fault was tested. Recovery here
means a graceful stop with the same database files and JWT signing keys. The
128 MiB page-pool setting is a configured limit, not measured total RAM. File
sizes include runtime allocation/metadata and are not a per-duel storage price;
the runner distinguishes logical size and allocated blocks. CPU/RAM operating
cost and cloud pricing have not been measured. Local runs incur no hosted bill.

## History and deployment implications

SpacetimeDB's commit log recovers its database; it is not the application's
domain history. This module separately stores accepted requests, empty command
batches, ordered events, schema/rules versions, current snapshots and receipts.
All are updated in the reducer transaction. Replaying those explicit tables
through native core code is the evidence for application replay.

The spike never prunes. Tick-by-tick commands/events and JSON snapshots make
growth and write amplification concerns, not solved policies. Production needs
per-encounter partitioning, authenticated history catch-up, checkpoint/cursor
consistency, immutable archive export/verification, bounded hot retention and
durable idempotency after archival. Do not delete old receipts with old events
and thereby enable a replayed purchase or chalk charge.

Version 2.18.0's [server license](https://github.com/clockworklabs/SpacetimeDB/blob/v2.18.0/LICENSE.txt)
is Business Source License 1.1, explicitly not an open-source license. Its
additional production grant is limited to one production instance and excludes
the defined commercial Database Service offering. The file lists a 2031-12-07
change date and an AGPLv3-with-linking-exception change license; its full terms
govern applicability. This is not permission to deploy a replicated production
fleet. The pinned module and Rust SDK crates carry Apache 2.0 license files
([module](https://github.com/clockworklabs/SpacetimeDB/blob/v2.18.0/crates/bindings/LICENSE),
[SDK](https://github.com/clockworklabs/SpacetimeDB/blob/v2.18.0/sdks/rust/LICENSE)).
Review the applicable terms and hosting quote before production deployment.

## Dynamic plugins

**Nested WASM execution is not established.** Inspection of the pinned
[bindings](https://github.com/clockworklabs/SpacetimeDB/blob/v2.18.0/crates/bindings/src/lib.rs)
and [host ABI](https://github.com/clockworklabs/SpacetimeDB/blob/v2.18.0/crates/bindings-sys/src/lib.rs)
did not identify a supported API to instantiate a second user-supplied WASM
module. Compiling this game's authority as WASM demonstrates only the outer
module host. No plugin interpreter or generated code was installed or executed.

An embedded pure-Rust interpreter might be possible, but compatibility,
instruction/memory budgets, determinism and database transaction cost are
unmeasured. Do not make it a requirement of this backend. Prefer a separate
bounded plugin worker that returns typed proposals for authoritative core
validation, or a versioned declarative rule format. Both remain proposals.

## Next decision

Before selecting SpacetimeDB for PvP, measure compact projection traffic,
multi-encounter simulation throughput, crash recovery and automatic reconnect;
specify match visibility, public/private AI data and history retention; check
deployment licensing and operating cost. Keep plugin execution outside the
database unless an independent bounded-host experiment proves the needed
capabilities. No change to the first demo's local-authority contract follows
from this evaluation.
