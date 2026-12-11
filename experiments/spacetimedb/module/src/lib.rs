//! Local feasibility module, not an adopted multiplayer backend.
use game_core::{
    RULESET, SCHEMA_VERSION,
    ai::next_rival_command,
    simulation::{Actor, Command, Phase, Request, State},
};
use spacetimedb::{Identity, ReducerContext, ScheduleAt, Table, ViewContext};

#[spacetimedb::table(accessor = snapshot)]
pub struct Snapshot {
    #[primary_key]
    pub owner: Identity,
    pub state_json: String,
    pub batches: u64,
    pub sequence: u64,
    pub canary: String,
}

#[spacetimedb::table(accessor = projection, public)]
pub struct Projection {
    #[primary_key]
    pub owner: Identity,
    pub revision: u64,
    pub tick: u64,
    pub phase: String,
    pub sequence: u64,
    pub batches: u64,
    pub defenses_json: String,
    pub updated_micros: i64,
}

#[spacetimedb::table(accessor = inventory)]
pub struct Inventory {
    #[primary_key]
    pub owner: Identity,
    pub chalk: u32,
    pub vitality: u32,
    pub canary: String,
}

#[spacetimedb::table(accessor = receipt)]
pub struct Receipt {
    #[primary_key]
    pub key: String,
    #[index(btree)]
    pub owner: Identity,
    pub client_id: u64,
    pub request_json: String,
    pub batch: u64,
}

#[spacetimedb::table(accessor = domain_batch)]
pub struct DomainBatch {
    #[primary_key]
    pub key: String,
    pub owner: Identity,
    pub batch: u64,
    pub request_json: String,
    pub events_json: String,
    pub first_sequence: u64,
    pub count: u32,
}

#[spacetimedb::table(accessor = domain_event)]
pub struct DomainEvent {
    #[primary_key]
    pub key: String,
    pub owner: Identity,
    pub sequence: u64,
    pub batch: u64,
    pub tick: u64,
    pub schema_version: u32,
    pub ruleset: String,
    pub event_json: String,
}

#[spacetimedb::table(accessor = clock_schedule, scheduled(simulate))]
pub struct ClockSchedule {
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: ScheduleAt,
}

#[spacetimedb::view(accessor = own_inventory, public)]
pub fn own_inventory(ctx: &ViewContext) -> Option<Inventory> {
    ctx.db.inventory().owner().find(ctx.sender())
}

#[spacetimedb::view(accessor = own_receipts, public)]
pub fn own_receipts(ctx: &ViewContext) -> Vec<Receipt> {
    ctx.db.receipt().owner().filter(ctx.sender()).collect()
}

#[spacetimedb::reducer(init)]
pub fn init(ctx: &ReducerContext) {
    ctx.db.clock_schedule().insert(ClockSchedule {
        scheduled_id: 0,
        scheduled_at: std::time::Duration::from_micros(16_667).into(),
    });
}

#[spacetimedb::reducer]
pub fn create_encounter(ctx: &ReducerContext, canary: String) -> Result<(), String> {
    if canary.len() > 64 || ctx.db.snapshot().owner().find(ctx.sender()).is_some() {
        return Err("Invalid or duplicate encounter".into());
    }
    let row = Snapshot {
        owner: ctx.sender(),
        state_json: serde_json::to_string(&State::default()).map_err(|e| e.to_string())?,
        batches: 0,
        sequence: 0,
        canary,
    };
    project(ctx, &row, &State::default())?;
    ctx.db.snapshot().insert(row);
    Ok(())
}

fn project(ctx: &ReducerContext, snapshot: &Snapshot, state: &State) -> Result<(), String> {
    let projection = Projection {
        owner: snapshot.owner,
        revision: state.revision,
        tick: state.tick,
        phase: format!("{:?}", state.phase),
        sequence: snapshot.sequence,
        batches: snapshot.batches,
        defenses_json:
            serde_json::json!({"player": state.player.defense, "rival": state.rival.defense})
                .to_string(),
        updated_micros: ctx.timestamp.to_micros_since_unix_epoch(),
    };
    let inventory = Inventory {
        owner: snapshot.owner,
        chalk: state.player.chalk,
        vitality: state.player.vitality,
        canary: snapshot.canary.clone(),
    };
    if ctx.db.projection().owner().find(snapshot.owner).is_some() {
        ctx.db.projection().owner().update(projection);
        ctx.db.inventory().owner().update(inventory);
    } else {
        ctx.db.projection().insert(projection);
        ctx.db.inventory().insert(inventory);
    }
    Ok(())
}

fn apply(
    ctx: &ReducerContext,
    owner: Identity,
    actor: Actor,
    command: Command,
) -> Result<u64, String> {
    let mut snapshot = ctx
        .db
        .snapshot()
        .owner()
        .find(owner)
        .ok_or("Unknown encounter")?;
    let mut state: State = serde_json::from_str(&snapshot.state_json).map_err(|e| e.to_string())?;
    let request = Request {
        id: snapshot.batches + 1,
        expected_revision: state.revision,
        actor,
        command,
    };
    let events = state.decide(&request).map_err(|e| e.to_string())?;
    let first_sequence = snapshot.sequence + 1;
    snapshot.batches += 1;
    for event in &events {
        state.apply(event);
        snapshot.sequence += 1;
        ctx.db.domain_event().insert(DomainEvent {
            key: format!("{owner}/{}", snapshot.sequence),
            owner,
            sequence: snapshot.sequence,
            batch: snapshot.batches,
            tick: state.tick,
            schema_version: SCHEMA_VERSION,
            ruleset: RULESET.into(),
            event_json: serde_json::to_string(event).map_err(|e| e.to_string())?,
        });
    }
    ctx.db.domain_batch().insert(DomainBatch {
        key: format!("{owner}/{}", snapshot.batches),
        owner,
        batch: snapshot.batches,
        request_json: serde_json::to_string(&request).map_err(|e| e.to_string())?,
        events_json: serde_json::to_string(&events).map_err(|e| e.to_string())?,
        first_sequence,
        count: events.len() as u32,
    });
    snapshot.state_json = serde_json::to_string(&state).map_err(|e| e.to_string())?;
    project(ctx, &snapshot, &state)?;
    let batch = snapshot.batches;
    ctx.db.snapshot().owner().update(snapshot);
    Ok(batch)
}

#[spacetimedb::reducer]
pub fn submit(
    ctx: &ReducerContext,
    owner: Identity,
    client_id: u64,
    expected_revision: u64,
    command_json: String,
    abort_after_write: bool,
) -> Result<(), String> {
    if ctx.sender() != owner || command_json.len() > 32768 {
        return Err("Unauthorized or oversized command".into());
    }
    let command: Command = serde_json::from_str(&command_json).map_err(|e| e.to_string())?;
    if !matches!(
        command,
        Command::Draw { .. }
            | Command::StrokeChunk { .. }
            | Command::CancelStroke { .. }
            | Command::StartTrainingDuel
            | Command::BeginApprenticeship
            | Command::Refill
            | Command::Rematch
            | Command::SelectTrainingLoadout { .. }
            | Command::Concede
    ) {
        return Err("Unsupported client command in this spike".into());
    }
    let fingerprint = serde_json::to_string(&(expected_revision, &command, abort_after_write))
        .map_err(|e| e.to_string())?;
    let key = format!("{owner}/{client_id}");
    if let Some(receipt) = ctx.db.receipt().key().find(&key) {
        return if receipt.request_json == fingerprint {
            Ok(())
        } else {
            Err("Command ID conflict".into())
        };
    }
    let snapshot = ctx
        .db
        .snapshot()
        .owner()
        .find(owner)
        .ok_or("Unknown encounter")?;
    let state: State = serde_json::from_str(&snapshot.state_json).map_err(|e| e.to_string())?;
    if state.revision != expected_revision {
        return Err("Stale revision".into());
    }
    let batch = apply(ctx, owner, Actor::Player, command)?;
    ctx.db.receipt().insert(Receipt {
        key,
        owner,
        client_id,
        request_json: fingerprint,
        batch,
    });
    // Explicit research-only fault injection proves DB rollback after all writes.
    if abort_after_write {
        return Err("Injected abort after writes".into());
    }
    Ok(())
}

#[spacetimedb::reducer]
pub fn set_paused(ctx: &ReducerContext, owner: Identity, paused: bool) -> Result<(), String> {
    if ctx.sender() != owner {
        return Err("Unauthorized pause".into());
    }
    apply(ctx, owner, Actor::System, Command::SetPaused { paused })?;
    Ok(())
}

#[spacetimedb::reducer]
pub fn simulate(ctx: &ReducerContext, _schedule: ClockSchedule) -> Result<(), String> {
    if !ctx.sender_auth().is_internal() {
        return Err("Scheduler only".into());
    }
    let rows: Vec<_> = ctx.db.snapshot().iter().collect();
    for row in rows {
        let state: State = serde_json::from_str(&row.state_json).map_err(|e| e.to_string())?;
        if state.phase != Phase::Dueling || state.paused {
            continue;
        }
        apply(ctx, row.owner, Actor::System, Command::Advance { ticks: 1 })?;
        let updated = ctx
            .db
            .snapshot()
            .owner()
            .find(row.owner)
            .ok_or("Missing encounter")?;
        let state: State = serde_json::from_str(&updated.state_json).map_err(|e| e.to_string())?;
        if let Some((actor, command)) = next_rival_command(&state, false) {
            apply(ctx, row.owner, actor, command)?;
        }
    }
    Ok(())
}
