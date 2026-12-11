//! Synthetic, loopback-only SDK probe; never writes tokens into the public report.
mod module_bindings;

use game_core::{
    Vec2,
    simulation::{Command, Event, PLAYER_CENTER, Request, State, Tool},
};
use module_bindings::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use spacetimedb_sdk::{DbContext, Identity, Table, TableWithPrimaryKey};
use std::{
    error::Error,
    fs,
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
type Signal<T> = Arc<Mutex<Option<T>>>;

fn wait<T>(conn: &DbConnection, signal: &Signal<T>) -> Result<T> {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        conn.frame_tick()?;
        if let Some(value) = signal.lock().unwrap().take() {
            return Ok(value);
        }
        if Instant::now() >= deadline {
            return Err("SDK callback timeout".into());
        }
        thread::sleep(Duration::from_millis(2));
    }
}

struct Client {
    conn: DbConnection,
    owner: Identity,
    token: String,
}
impl Client {
    fn connect(token: Option<String>) -> Result<Self> {
        let ready = Signal::default();
        let capture = ready.clone();
        let conn = DbConnection::builder()
            .with_uri("http://127.0.0.1:38743")
            .with_database_name("rithmatics-local-spike")
            .with_token(token)
            .on_connect(move |_, owner, token| {
                *capture.lock().unwrap() = Some((owner, token.to_owned()));
            })
            .build()?;
        let (owner, token) = wait(&conn, &ready)?;
        let subscribed = Signal::default();
        let success = subscribed.clone();
        let failure = subscribed.clone();
        conn.subscription_builder()
            .on_applied(move |_| {
                *success.lock().unwrap() = Some(Ok::<_, String>(()));
            })
            .on_error(move |_, e| {
                *failure.lock().unwrap() = Some(Err(e.to_string()));
            })
            .subscribe([
                "SELECT * FROM projection",
                "SELECT * FROM own_inventory",
                "SELECT * FROM own_receipts",
            ]);
        wait(&conn, &subscribed)??;
        Ok(Self { conn, owner, token })
    }
    fn projection(&self) -> Projection {
        self.conn
            .db
            .projection()
            .owner()
            .find(&self.owner)
            .expect("projection")
    }
    fn chalk(&self) -> u32 {
        self.conn
            .db
            .own_inventory()
            .iter()
            .next()
            .expect("inventory")
            .chalk
    }
    fn submit(
        &self,
        owner: Identity,
        id: u64,
        rev: u64,
        command: &Command,
        abort: bool,
    ) -> Result<bool> {
        let done = Signal::default();
        let capture = done.clone();
        self.conn.reducers.submit_then(
            owner,
            id,
            rev,
            serde_json::to_string(command)?,
            abort,
            move |_, result| {
                *capture.lock().unwrap() =
                    Some(result.map(|x| x.is_ok()).map_err(|e| e.to_string()));
            },
        )?;
        Ok(wait(&self.conn, &done)??)
    }
    fn command(&self, id: u64, command: &Command) -> Result<()> {
        if !self.submit(self.owner, id, self.projection().revision, command, false)? {
            return Err("command rejected".into());
        }
        Ok(())
    }
    fn pause(&self) -> Result<()> {
        let done = Signal::default();
        let capture = done.clone();
        self.conn
            .reducers
            .set_paused_then(self.owner, true, move |_, result| {
                *capture.lock().unwrap() =
                    Some(result.map(|x| x.is_ok()).map_err(|e| e.to_string()));
            })?;
        if !wait(&self.conn, &done)?? {
            return Err("pause rejected".into());
        }
        Ok(())
    }
}

#[derive(Serialize, Deserialize)]
struct Recovery {
    token: String,
    owner: Identity,
    chalk: u32,
    revision: u64,
    sequence: u64,
    batches: u64,
    duplicate_revision: u64,
    duplicate_command: Command,
}

fn prepare(private_path: &str) -> Result<Value> {
    let a = Client::connect(None)?;
    let b = Client::connect(None)?;
    for (client, canary) in [(&a, "private-player-a"), (&b, "private-player-b")] {
        let done = Signal::default();
        let capture = done.clone();
        client
            .conn
            .reducers
            .create_encounter_then(canary.into(), move |_, result| {
                *capture.lock().unwrap() =
                    Some(result.map(|x| x.is_ok()).map_err(|e| e.to_string()));
            })?;
        if !wait(&client.conn, &done)?? {
            return Err("create rejected".into());
        }
    }
    // Apply pending public updates on both connections before testing isolation.
    for _ in 0..30 {
        a.conn.frame_tick()?;
        b.conn.frame_tick()?;
        thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(a.conn.db.projection().count(), 2);
    assert_eq!(b.conn.db.projection().count(), 2);
    for (client, canary) in [(&a, "private-player-a"), (&b, "private-player-b")] {
        let inventory: Vec<_> = client.conn.db.own_inventory().iter().collect();
        assert_eq!(inventory.len(), 1);
        assert_eq!(inventory[0].owner, client.owner);
        assert_eq!(inventory[0].canary, canary);
        let projections: Vec<_> = client.conn.db.projection().iter().collect();
        assert!(!format!("{projections:?}").contains("private-player"));
        let rejected = Signal::default();
        let capture = rejected.clone();
        client
            .conn
            .subscription_builder()
            .on_error(move |_, _| {
                *capture.lock().unwrap() = Some(true);
            })
            .subscribe("SELECT * FROM snapshot");
        assert!(wait(&client.conn, &rejected)?);
    }
    assert!(!b.submit(
        a.owner,
        1,
        a.projection().revision,
        &Command::BeginApprenticeship,
        false
    )?);
    b.command(1, &Command::BeginApprenticeship)?;
    for _ in 0..30 {
        a.conn.frame_tick()?;
        b.conn.frame_tick()?;
        thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(b.conn.db.own_receipts().count(), 1);
    assert_eq!(a.conn.db.own_receipts().count(), 0);
    assert!(!a.submit(
        a.owner,
        1,
        a.projection().revision,
        &Command::Advance { ticks: 1 },
        false
    )?);
    a.command(1, &Command::BeginApprenticeship)?;
    let before_noop = a.projection();
    a.command(2, &Command::BeginApprenticeship)?;
    let after_noop = a.projection();
    assert_eq!(before_noop.revision, after_noop.revision);
    assert_eq!(before_noop.sequence, after_noop.sequence);
    assert_eq!(before_noop.batches + 1, after_noop.batches);

    let points: Vec<_> = (0..=192)
        .map(|i| {
            let theta = i as f32 / 192.0 * std::f32::consts::TAU;
            PLAYER_CENTER + Vec2::new(theta.cos(), theta.sin()) * 0.32
        })
        .collect();
    let command = Command::StrokeChunk {
        stroke_id: 1,
        tool: Tool::CircleSimpleV1,
        index: 0,
        points: points[..64].to_vec(),
        finish: false,
    };
    let before = a.projection();
    let chalk = a.chalk();
    let receipts = a.conn.db.own_receipts().count();
    assert!(!a.submit(a.owner, 3, before.revision, &command, true)?);
    assert_eq!(a.projection(), before);
    assert_eq!(a.chalk(), chalk);
    assert_eq!(a.conn.db.own_receipts().count(), receipts);
    assert!(a.submit(a.owner, 3, before.revision, &command, false)?);
    let charged = a.chalk();
    assert!(charged < chalk);
    let deposited = a.projection();
    assert!(a.submit(a.owner, 3, before.revision, &command, false)?);
    assert_eq!(a.chalk(), charged);
    assert_eq!(a.projection(), deposited);
    assert!(!a.submit(a.owner, 3, before.revision, &Command::Refill, false)?);
    assert!(!a.submit(a.owner, 4, before.revision, &Command::Refill, false)?);
    for (index, chunk) in points.chunks(64).enumerate().skip(1) {
        a.command(
            3 + index as u64,
            &Command::StrokeChunk {
                stroke_id: 1,
                tool: Tool::CircleSimpleV1,
                index: index as u32,
                points: chunk.to_vec(),
                finish: (index + 1) * 64 >= points.len(),
            },
        )?;
    }
    let samples = Arc::new(Mutex::new(Vec::<(u64, i64, usize)>::new()));
    let capture = samples.clone();
    let owner = a.owner;
    a.conn.db.projection().on_update(move |_, _, row| {
        if row.owner == owner {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_micros() as i64;
            let bytes = spacetimedb_sdk::__codegen::__sats::bsatn::to_vec(row)
                .unwrap()
                .len();
            capture
                .lock()
                .unwrap()
                .push((row.tick, now - row.updated_micros, bytes));
        }
    });
    a.command(10, &Command::StartTrainingDuel)?;
    let start = Instant::now();
    while a.projection().tick < 240 && start.elapsed() < Duration::from_secs(10) {
        a.conn.frame_tick()?;
        thread::sleep(Duration::from_millis(2));
    }
    a.pause()?;
    let projection = a.projection();
    assert!(a.conn.db.own_receipts().iter().all(|r| r.owner == a.owner));
    assert!(projection.tick >= 240, "scheduler failed to advance");
    let defenses: Value = serde_json::from_str(&projection.defenses_json)?;
    let damage: Vec<_> = defenses["player"]["arcs"]
        .as_array()
        .expect("arcs")
        .iter()
        .enumerate()
        .filter_map(|(arc, value)| {
            let damage = value["damage"].as_f64().expect("damage");
            (damage > 0.0).then_some((arc, damage))
        })
        .collect();
    assert_eq!(damage.len(), 1, "expected one localized rival impact");
    assert_eq!(damage[0].1, 3.0);
    let recovery = Recovery {
        token: a.token.clone(),
        owner: a.owner,
        chalk: a.chalk(),
        revision: projection.revision,
        sequence: projection.sequence,
        batches: projection.batches,
        duplicate_revision: before.revision,
        duplicate_command: command,
    };
    fs::write(private_path, serde_json::to_vec(&recovery)?)?;
    let observations = samples.lock().unwrap().clone();
    let measured_seconds = start.elapsed().as_secs_f64();
    a.conn.disconnect()?;
    b.conn.disconnect()?;
    Ok(
        json!({"phase":"prepare", "owner":a.owner.to_hex().to_string(), "checks":["two_identities", "caller_filtered_inventory", "private_subscription_denied", "foreign_command_denied", "system_command_denied", "noop_batch_retained", "post_write_abort_rollback", "duplicate_no_charge", "id_conflict_rejected", "stale_revision_rejected", "chunked_circle", "scheduled_duel", "localized_rival_impact"], "tick":projection.tick, "chalk":recovery.chalk, "player_arc_damage":damage,
        "revision":projection.revision, "sequence":projection.sequence, "batches":projection.batches,
        "elapsed_seconds":measured_seconds, "projection_observations_tick_age_micros_bsatn_bytes":observations}),
    )
}

fn recover(private_path: &str) -> Result<Value> {
    let expected: Recovery = serde_json::from_slice(&fs::read(private_path)?)?;
    let start = Instant::now();
    let a = Client::connect(Some(expected.token))?;
    let projection = a.projection();
    assert_eq!(a.owner, expected.owner);
    assert_eq!(
        (
            a.chalk(),
            projection.revision,
            projection.sequence,
            projection.batches
        ),
        (
            expected.chalk,
            expected.revision,
            expected.sequence,
            expected.batches
        )
    );
    assert!(a.submit(
        a.owner,
        3,
        expected.duplicate_revision,
        &expected.duplicate_command,
        false
    )?);
    assert_eq!(a.projection(), projection);
    assert_eq!(a.chalk(), expected.chalk);
    assert!(a.conn.db.own_receipts().iter().all(|r| r.owner == a.owner));
    let result = json!({"phase":"recover", "owner":a.owner.to_hex().to_string(), "chalk":a.chalk(), "revision":projection.revision,
        "sequence":projection.sequence,"batches":projection.batches,"connect_subscribe_seconds":start.elapsed().as_secs_f64(), "checks":["same_identity", "snapshot_cursor_inventory_match", "durable_duplicate_no_charge", "receipts_filtered"]});
    a.conn.disconnect()?;
    Ok(result)
}

fn audit(path: &str) -> Result<State> {
    let batches: Vec<(Request, Vec<Event>)> = serde_json::from_slice(&fs::read(path)?)?;
    let mut state = State::default();
    for (request, expected) in batches {
        let actual = state.decide(&request)?;
        if actual != expected {
            return Err("SpacetimeDB events differ from native re-decision".into());
        }
        for event in &actual {
            state.apply(event);
        }
    }
    Ok(state)
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 3 {
        return Err("Usage: rithmatics-db-probe prepare|recover|audit PATH".into());
    }
    let value = match args[1].as_str() {
        "prepare" => serde_json::to_string(&prepare(&args[2])?)?,
        "recover" => serde_json::to_string(&recover(&args[2])?)?,
        "audit" => serde_json::to_string(&audit(&args[2])?)?,
        _ => return Err("unknown mode".into()),
    };
    println!("{value}");
    Ok(())
}
