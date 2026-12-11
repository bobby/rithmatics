use game_core::{Vec2, geometry::circle_fixture, simulation::*};
use state_local::{LocalAuthority, StoreError};

fn chunk(id: u64, index: u32, points: &[Vec2], finish: bool) -> Command {
    Command::StrokeChunk {
        stroke_id: id,
        tool: Tool::Circle,
        index,
        points: points.to_vec(),
        finish,
    }
}

fn path(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "rithmatics-stream-{}-{name}.json",
        std::process::id()
    ))
}

#[test]
fn restart_resumes_exactly_and_duplicate_chunks_cannot_double_charge() {
    let path = path("restart");
    let _ = std::fs::remove_file(&path);
    let points = circle_fixture(PLAYER_CENTER, 0.32, 0.03);
    let mut authority = LocalAuthority::open(&path).unwrap();
    for (index, part) in points.chunks(31).enumerate() {
        let request = Request {
            id: authority.next_command_id(),
            expected_revision: authority.state().revision,
            actor: Actor::Player,
            command: chunk(10, index as u32, part, false),
        };
        let expected_events = authority.execute(request.clone()).unwrap();
        let state = authority.state().clone();
        drop(authority);
        authority = LocalAuthority::open(&path).unwrap();
        assert_eq!(*authority.state(), state);
        assert_eq!(authority.execute(request).unwrap(), expected_events);
        assert_eq!(*authority.state(), state);
        assert!(state.player.defense.is_none());
    }
    let next = authority
        .state()
        .pending_stroke
        .as_ref()
        .unwrap()
        .next_chunk;
    authority
        .command(Actor::Player, chunk(10, next, &[], true))
        .unwrap();
    let expected = authority.state().clone();
    assert!(expected.player.defense.is_some());
    drop(authority);
    let restored = LocalAuthority::open(&path).unwrap();
    assert_eq!(*restored.state(), expected);
    drop(restored);
    std::fs::remove_file(&path).unwrap();
    std::fs::remove_file(path.with_extension("lock")).unwrap();
}

#[test]
fn failed_chunk_write_is_free_and_retry_is_one_charge_and_one_deposition() {
    let path = path("failure");
    let _ = std::fs::remove_file(&path);
    let mut authority = LocalAuthority::open(&path).unwrap();
    authority
        .command(
            Actor::Player,
            chunk(10, 0, &[Vec2::ZERO, Vec2::X * 0.1], false),
        )
        .unwrap();
    let before = authority.state().clone();
    let bytes = std::fs::read(&path).unwrap();
    let request = Request {
        id: authority.next_command_id(),
        expected_revision: before.revision,
        actor: Actor::Player,
        command: chunk(10, 1, &[Vec2::X * 0.2], false),
    };
    std::fs::create_dir(path.with_extension("pending")).unwrap();
    assert!(matches!(
        authority.execute(request.clone()),
        Err(StoreError::Io(_))
    ));
    assert_eq!(*authority.state(), before);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    std::fs::remove_dir(path.with_extension("pending")).unwrap();
    let events = authority.execute(request.clone()).unwrap();
    let accepted = authority.state().clone();
    assert!(accepted.player.chalk < before.player.chalk);
    assert_eq!(accepted.pending_stroke.as_ref().unwrap().points.len(), 3);
    assert_eq!(authority.execute(request).unwrap(), events);
    assert_eq!(*authority.state(), accepted);
    authority
        .command(Actor::Player, Command::CancelStroke { stroke_id: 10 })
        .unwrap();
    assert_eq!(authority.state().player.chalk, accepted.player.chalk);
    assert_eq!(authority.state().last_stroke, accepted.last_stroke);
    let cancelled = authority.state().clone();
    drop(authority);
    let reopened = LocalAuthority::open(&path).unwrap();
    assert_eq!(*reopened.state(), cancelled);
    drop(reopened);
    std::fs::remove_file(&path).unwrap();
    std::fs::remove_file(path.with_extension("lock")).unwrap();
}

#[test]
fn pre_streaming_v2_journal_replays_without_rewriting_or_migration() {
    // Recorded by the reviewed pre-streaming implementation at commit 46e1dda.
    let fixture = include_bytes!("../../../fixtures/legacy-v2-journal.json");
    let path = path("legacy");
    std::fs::write(&path, fixture).unwrap();
    let mut authority = LocalAuthority::open(&path).unwrap();
    assert_eq!(authority.state().phase, Phase::Dueling);
    assert_eq!(authority.state().tick, 10);
    assert!(authority.state().player.defense.is_some());
    assert!(authority.state().pending_stroke.is_none());
    assert_eq!(std::fs::read(&path).unwrap(), fixture);
    authority
        .command(
            Actor::Player,
            chunk(100, 0, &[Vec2::ZERO, Vec2::X * 0.1], false),
        )
        .unwrap();
    let state = authority.state().clone();
    drop(authority);
    let restored = LocalAuthority::open(&path).unwrap();
    assert_eq!(*restored.state(), state);
    drop(restored);
    std::fs::remove_file(&path).unwrap();
    std::fs::remove_file(path.with_extension("lock")).unwrap();
    let mut archives = path.as_os_str().to_os_string();
    archives.push(".history");
    std::fs::remove_dir_all(std::path::PathBuf::from(archives)).unwrap();
}
