use game_core::{Vec2, binding::*, chalkling::*, geometry::*, simulation::*};
use state_local::LocalAuthority;
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        static ID: AtomicU64 = AtomicU64::new(0);
        let p = std::env::temp_dir().join(format!(
            "rithmatics-source-bindings-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn save(&self) -> PathBuf {
        self.0.join("history.json")
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn command(a: &mut LocalAuthority, actor: Actor, c: Command) -> Vec<Event> {
    a.command(actor, c).unwrap()
}
fn draw(a: &mut LocalAuthority, tool: Tool, points: Vec<Vec2>) -> Vec<Event> {
    command(a, Actor::Player, Command::Draw { tool, points })
}
fn setup(a: &mut LocalAuthority) {
    command(
        a,
        Actor::Player,
        Command::SelectBindingPatternV1 {
            pattern: Some(BindingPattern::Two),
        },
    );
    draw(
        a,
        Tool::CircleSimpleV1,
        circle_fixture(PLAYER_CENTER, 0.32, 0.0),
    );
}
fn create_scout(a: &mut LocalAuthority, anchor: Vec2, center: Vec2) -> Vec<Vec2> {
    let sketch = ScoutSketch::diamond(center);
    let points: Vec<_> = sketch.outline.iter().map(|p| center + *p).collect();
    let tip = *points
        .iter()
        .min_by(|x, y| {
            x.distance_squared(anchor)
                .total_cmp(&y.distance_squared(anchor))
        })
        .unwrap();
    draw(a, Tool::Chalkling, points);
    vec![anchor, tip]
}
fn advance(a: &mut LocalAuthority, target: u64) {
    while a.state().tick < target {
        let n = (target - a.state().tick).min(120) as u32;
        command(a, Actor::System, Command::Advance { ticks: n });
    }
}

#[test]
fn streamed_tether_cancellation_and_checkpoint_replay_preserve_chalk_and_node_identity() {
    let d = Directory::new();
    let mut a = LocalAuthority::open(d.save()).unwrap();
    setup(&mut a);
    let circle = a.state().player.defense.as_ref().unwrap();
    let anchor = circle.center + Vec2::X * circle.radius;
    let points = create_scout(&mut a, anchor, anchor + Vec2::X * 0.08);
    let stroke = a.state().revision + 10;
    command(
        &mut a,
        Actor::Player,
        Command::StrokeChunk {
            stroke_id: stroke,
            tool: Tool::BindingTetherV1,
            index: 0,
            points: vec![points[0], points[0].lerp(points[1], 0.5)],
            finish: false,
        },
    );
    let paid = a.state().player.chalk;
    assert!(
        a.state()
            .player
            .defense
            .as_ref()
            .unwrap()
            .binding
            .as_ref()
            .unwrap()
            .axis
            .is_none()
    );
    a.checkpoint().unwrap();
    drop(a);
    let mut a = LocalAuthority::open_existing(d.save()).unwrap();
    command(
        &mut a,
        Actor::Player,
        Command::CancelStroke { stroke_id: stroke },
    );
    assert_eq!(a.state().player.chalk, paid);
    assert!(
        a.state()
            .player
            .defense
            .as_ref()
            .unwrap()
            .binding
            .as_ref()
            .unwrap()
            .links
            .is_empty()
    );
    let request = Request {
        id: a.next_command_id(),
        expected_revision: a.state().revision,
        actor: Actor::Player,
        command: Command::StrokeChunk {
            stroke_id: stroke + 100,
            tool: Tool::BindingTetherV1,
            index: 0,
            points,
            finish: true,
        },
    };
    let events = a.execute(request.clone()).unwrap();
    let expected = a.state().clone();
    let link = expected
        .player
        .defense
        .as_ref()
        .unwrap()
        .binding
        .as_ref()
        .unwrap()
        .links[0]
        .clone();
    assert_eq!(a.execute(request.clone()).unwrap(), events);
    assert_eq!(*a.state(), expected);
    a.checkpoint().unwrap();
    a.verify_history().unwrap();
    drop(a);
    let mut a = LocalAuthority::open_existing(d.save()).unwrap();
    assert_eq!(*a.state(), expected);
    assert_eq!(a.execute(request).unwrap(), events);
    assert_eq!(
        a.state()
            .player
            .defense
            .as_ref()
            .unwrap()
            .binding
            .as_ref()
            .unwrap()
            .links[0],
        link
    );
    a.verify_history().unwrap();
}

#[test]
fn new_bound_guard_intercepts_an_actual_wave_without_teleporting_and_unlinks_when_destroyed() {
    let mut a = LocalAuthority::memory();
    setup(&mut a);
    let circle = a.state().player.defense.as_ref().unwrap();
    let arc = a.state().rival_observation().player_weak_arc.unwrap();
    let anchor = circle.point_on_arc(arc);
    let center = anchor + (RIVAL_CENTER - anchor).normalize() * 0.09;
    let points = create_scout(&mut a, anchor, center);
    let before = a.state().chalklings[0].position_at(a.state().tick);
    draw(&mut a, Tool::BindingTetherV1, points);
    assert_eq!(a.state().chalklings[0].position_at(a.state().tick), before);
    assert!(matches!(
        a.state().chalklings[0].mode,
        ScoutMode::Bound { .. }
    ));
    command(&mut a, Actor::Player, Command::StartTrainingDuel);
    advance(&mut a, 180);
    command(
        &mut a,
        Actor::Rival,
        Command::RivalPlan {
            tactic: Tactic::ProbeWeakArc,
        },
    );
    advance(&mut a, 210);
    assert!(
        a.state()
            .player
            .defense
            .as_ref()
            .unwrap()
            .arcs
            .iter()
            .all(|arc| arc.damage == 0.0)
    );
    assert!(a.state().chalklings.is_empty());
    let binding = a
        .state()
        .player
        .defense
        .as_ref()
        .unwrap()
        .binding
        .as_ref()
        .unwrap();
    assert!(binding.axis.is_some() && binding.links.is_empty());
    a.verify_history().unwrap();
}

#[test]
fn off_point_junction_can_breach_an_already_damaged_arc_and_review_explains_capacity_loss() {
    let d = Directory::new();
    let mut a = LocalAuthority::open(d.save()).unwrap();
    setup(&mut a);
    let c = a.state().player.defense.as_ref().unwrap();
    let anchor = c.center + Vec2::X * c.radius;
    let points = create_scout(&mut a, anchor, anchor + Vec2::X * 0.08);
    draw(&mut a, Tool::BindingTetherV1, points);
    command(&mut a, Actor::Player, Command::StartTrainingDuel);
    for _ in 0..2 {
        let due = a.state().next_rival_tick;
        advance(&mut a, due);
        command(
            &mut a,
            Actor::Rival,
            Command::RivalPlan {
                tactic: Tactic::ProbeWeakArc,
            },
        );
        advance(&mut a, due + 30);
    }
    assert_eq!(a.state().phase, Phase::Dueling);
    let circle = a.state().player.defense.as_ref().unwrap();
    let arc = circle
        .arcs
        .iter()
        .position(|arc| arc.damage >= 6.0)
        .unwrap();
    let before = circle.clone();
    let start = circle.point_on_arc(arc);
    let direction = (start - circle.center).normalize();
    let request = Request {
        id: a.next_command_id(),
        expected_revision: a.state().revision,
        actor: Actor::Player,
        command: Command::Draw {
            tool: Tool::BindingTetherV1,
            points: vec![start, start + direction * 0.07],
        },
    };
    let events = a.execute(request.clone()).unwrap();
    assert_eq!(a.state().phase, Phase::Lost);
    let review = a.last_breach_review().unwrap();
    assert_eq!(review.cause, "junction");
    assert_eq!(review.arc, arc);
    let after = a.state().player.defense.as_ref().unwrap();
    assert_eq!(after.arcs[arc].damage, before.arcs[arc].damage);
    assert_eq!(
        after.arcs[arc].capacity(),
        before.arcs[arc].capacity() * 0.5
    );
    for i in 0..ARC_COUNT {
        if i != arc {
            assert_eq!(before.arcs[i], after.arcs[i]);
        }
    }
    let expected = a.state().clone();
    let chalk = expected.player.chalk;
    a.checkpoint().unwrap();
    drop(a);
    let mut a = LocalAuthority::open_existing(d.save()).unwrap();
    assert_eq!(a.execute(request).unwrap(), events);
    assert_eq!(a.state().player.chalk, chalk);
    assert_eq!(*a.state(), expected);
    assert_eq!(a.last_breach_review().unwrap().cause, "junction");
    a.verify_history().unwrap();
}
