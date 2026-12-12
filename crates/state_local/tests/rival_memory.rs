use game_core::{
    dialogue::BracingAccess, geometry::circle_fixture, memory::*, simulation::*, wave::*,
};
use state_local::LocalAuthority;
fn act(a: &mut LocalAuthority, actor: Actor, command: Command) {
    a.command(actor, command).unwrap();
}
fn advance(a: &mut LocalAuthority, mut ticks: u32) {
    while ticks > 0 && a.state().phase == Phase::Dueling {
        let batch = ticks.min(120);
        act(a, Actor::System, Command::Advance { ticks: batch });
        ticks -= batch;
    }
}
fn encounter(a: &mut LocalAuthority, index: usize) {
    act(
        a,
        Actor::Player,
        Command::Draw {
            tool: Tool::CircleSimpleV1,
            points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
        },
    );
    act(a, Actor::Player, Command::StartTrainingDuel);
    if index % 3 == 2 {
        act(a, Actor::Player, Command::Concede);
        return;
    }
    for _ in 0..12 {
        if index.is_multiple_of(3) {
            act(
                a,
                Actor::Player,
                Command::Draw {
                    tool: Tool::SawWave,
                    points: wave_fixture(PLAYER_CENTER, RIVAL_CENTER, WaveKind::Saw),
                },
            );
            act(a, Actor::System, Command::Advance { ticks: 42 });
        } else {
            let wait = (a.state().next_rival_tick - a.state().tick) as u32;
            advance(a, wait);
            act(
                a,
                Actor::Rival,
                Command::RivalPlan {
                    tactic: Tactic::ProbeWeakArc,
                },
            );
            act(a, Actor::System, Command::Advance { ticks: 30 });
        }
        if a.state().phase != Phase::Dueling {
            return;
        }
    }
    panic!("fixture must finish")
}
#[test]
fn complete_archived_history_keeps_counts_and_first_learning_separate_from_latest_breach() {
    let dir = std::env::temp_dir().join(format!("rithmatics-rival-memory-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("history.json");
    let mut a = LocalAuthority::open(&path).unwrap();
    act(&mut a, Actor::Player, Command::BeginApprenticeship);
    for index in 0..16 {
        encounter(&mut a, index);
        if index == 0 {
            act(&mut a, Actor::Player, Command::StudyBreach { encounter: 1 });
        }
        act(&mut a, Actor::Player, Command::Rematch);
        let s = a.rival_memory_summary();
        assert_eq!(s.current_encounter, a.state().encounter);
        assert_eq!(s.completed_encounters, a.state().memory.encounters);
        assert_eq!(s.player_wins, a.state().memory.player_wins);
        assert_eq!(
            s.completed_encounters,
            s.player_wins + s.player_breached_losses + s.player_concessions
        );
        assert!(s.recent_outcomes.len() <= RECENT_OUTCOMES);
        if index == 2 {
            assert!(a.state().memory.last_breached_arc.is_none());
            assert_eq!(s.last_breach.as_ref().unwrap().value.encounter, 2);
            assert!(matches!(
                s.recent_outcomes.last().unwrap().value,
                RecordedOutcome::Concession { encounter: 3 }
            ));
        }
        let events: Vec<_> = a.batches().iter().flat_map(|b| &b.events).collect();
        assert_eq!(s.history_event_count, events.len() as u64);
        let learning = s.learning_event.as_ref().unwrap();
        assert!(
            matches!(events[learning.event_sequence as usize],Event::TechniqueLearned{source,..} if source==&learning.value.source)
        );
        assert_eq!(learning.value.learner, Actor::Player);
        assert_eq!(learning.value.source.encounter, 1);
        assert_eq!(learning.value.source.breached_arc, 36);
        if index == 7 {
            assert_eq!(
                (
                    s.current_encounter,
                    s.completed_encounters,
                    s.player_wins,
                    s.player_breached_losses,
                    s.player_concessions
                ),
                (9, 8, 3, 3, 2)
            );
            assert_eq!(s.last_breach.as_ref().unwrap().value.breached_arc, 5);
            assert_ne!(learning.value.source, s.last_breach.as_ref().unwrap().value);
        }
        for item in &s.recent_outcomes {
            assert!(matches!(
                events[item.event_sequence as usize],
                Event::EncounterEnded { .. } | Event::EncounterConceded
            ));
        }
    }
    assert!(a.batches().len() > 128); // Cross automatic archive/checkpoint boundary.
    let summary = a.rival_memory_summary();
    assert_eq!(
        (
            summary.current_encounter,
            summary.completed_encounters,
            summary.player_wins,
            summary.player_breached_losses,
            summary.player_concessions
        ),
        (17, 16, 6, 5, 5)
    );
    assert!(serde_json::to_vec(&summary).unwrap().len() < 3000);
    let private = serde_json::to_string(&summary).unwrap();
    for key in ["chalk", "seed", "defense", "dialogue", "pending_ai"] {
        assert!(!private.contains(key));
    }
    a.verify_history().unwrap();
    a.checkpoint().unwrap();
    drop(a);
    let a = LocalAuthority::open_existing(&path).unwrap();
    assert_eq!(a.rival_memory_summary(), summary);
    a.verify_history().unwrap();
    drop(a);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn legacy_access_concession_and_locked_learning_remain_distinct() {
    let mut a = LocalAuthority::memory();
    assert!(matches!(
        a.rival_memory_summary().diameter_bracing,
        BracingAccess::UnrestrictedLegacy
    ));
    encounter(&mut a, 2);
    act(&mut a, Actor::Player, Command::Rematch);
    let s = a.rival_memory_summary();
    assert_eq!(s.player_concessions, 1);
    assert_eq!(s.player_breached_losses, 0);
    assert!(s.last_breach.is_none());
    assert!(s.learning_event.is_none());
    act(&mut a, Actor::Player, Command::BeginApprenticeship);
    assert!(matches!(
        a.rival_memory_summary().diameter_bracing,
        BracingAccess::Locked
    ));
    assert_eq!(a.rival_memory_summary().player_concessions, 1);
}
