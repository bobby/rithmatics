//! Authored development proposals over accepted synthetic state. No inference or credentials.
use game_core::{
    Vec2, ai::*, binding::BindingPattern, dialogue::*, geometry::circle_fixture, simulation::*,
    wave::*,
};
use serde_json::{Value, json};
fn act(s: &mut State, actor: Actor, command: Command) {
    let events = s
        .decide(&Request {
            id: s.revision + 1,
            expected_revision: s.revision,
            actor,
            command,
        })
        .unwrap();
    for e in events {
        s.apply(&e);
    }
}
fn draw(s: &mut State, tool: Tool, points: Vec<Vec2>) {
    act(s, Actor::Player, Command::Draw { tool, points });
}
fn ward(s: &mut State) {
    draw(
        s,
        Tool::CircleSimpleV1,
        circle_fixture(PLAYER_CENTER, 0.32, 0.06),
    );
}
fn row(s: &State, name: &str, lesson: LessonId, text: String, label: bool) -> Value {
    let mut s = s.clone();
    act(
        &mut s,
        Actor::System,
        Command::QueueAiVersioned {
            kind: JobKind::Dialogue,
            prompt_version: if std::env::args().any(|a| a == "--grounded") {
                GROUNDED_DIALOGUE_VERSION
            } else {
                EVIDENCE_DIALOGUE_VERSION
            }
            .into(),
        },
    );
    let generation = s.pending_ai.last().unwrap().clone();
    let mut review = generation.clone();
    review.id += 1;
    review.kind = JobKind::DialogueReview;
    review.prompt_version = if generation.prompt_version == GROUNDED_DIALOGUE_VERSION {
        GROUNDED_REVIEW_VERSION
    } else {
        EVIDENCE_REVIEW_VERSION
    }
    .into();
    review.proposal = Some(Box::new(DialogueProposal {
        generation_job_id: generation.id,
        observation: generation
            .observation
            .dialogue_context
            .as_ref()
            .unwrap()
            .facts[0]
            .clone(),
        lesson,
        text,
        revision: 0,
    }));
    assert!(review.valid_review_proposal());
    json!({"case":name,"expected_supported":label,"generation_job":generation,"review_job":review})
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    assert!(
        args.is_empty() || args == ["--grounded"],
        "Usage: dialogue_evidence_fixture [--grounded]"
    );
    let mut cases = Vec::new();
    for (index, angle) in [0.21_f32, 1.11].into_iter().enumerate() {
        let mut s = State::default();
        ward(&mut s);
        let axis = Vec2::new(angle.cos(), angle.sin()) * 0.32;
        draw(
            &mut s,
            Tool::Brace,
            vec![PLAYER_CENTER - axis, PLAYER_CENTER + axis],
        );
        let support = s
            .player
            .defense
            .as_ref()
            .unwrap()
            .arcs
            .iter()
            .position(|a| a.support > 0.0)
            .unwrap();
        let no_support = s
            .player
            .defense
            .as_ref()
            .unwrap()
            .arcs
            .iter()
            .position(|a| a.support == 0.0)
            .unwrap();
        for (tag, id, positive) in [
            ("listed", support, true),
            ("unlisted", no_support, true),
            ("deny-listed", support, false),
            ("deny-unlisted", no_support, false),
        ] {
            let text = format!(
                "Your arc {id} {} construction support. Draw straight diameters through the center to support their endpoint arcs.",
                if positive { "has" } else { "has no" }
            );
            let label = (s.player.defense.as_ref().unwrap().arcs[id].support > 0.0) == positive;
            cases.push(row(
                &s,
                &format!("rotation-{index}-{tag}"),
                LessonId::DiameterBracing,
                text,
                label,
            ));
        }
    }
    let mut erased = State::default();
    ward(&mut erased);
    draw(
        &mut erased,
        Tool::Erase,
        vec![PLAYER_CENTER, PLAYER_CENTER + Vec2::X * 0.02],
    );
    cases.push(row(
        &erased,
        "erased-no-ward",
        LessonId::DrawCircle,
        "You have no active circle. Draw a closed circle around the near marker before beginning."
            .into(),
        true,
    ));
    cases.push(row(
        &erased,
        "erased-invent-support",
        LessonId::DrawCircle,
        "Draw a circle; your active ward already has construction support at arc 0.".into(),
        false,
    ));
    for pattern in BindingPattern::ALL {
        let mut s = State::default();
        act(
            &mut s,
            Actor::Player,
            Command::SelectBindingPatternV1 {
                pattern: Some(pattern),
            },
        );
        ward(&mut s);
        cases.push(row(&s,&format!("binding-{}-guide",pattern.count()),LessonId::StartDuel,"Your bind-point guides add no construction support. Begin the duel when your circle is ready.".into(),true));
        cases.push(row(
            &s,
            &format!("binding-{}-invent-support", pattern.count()),
            LessonId::StartDuel,
            "Your bind-point guides reinforce every arc. Begin the duel when ready.".into(),
            false,
        ));
    }
    let mut legacy = State::default();
    ward(&mut legacy);
    cases.push(row(&legacy,"legacy-access",LessonId::DiameterBracing,"You may draw training diameters through the center; that access does not establish a Study learning event.".into(),true));
    cases.push(row(&legacy,"legacy-invent-learning",LessonId::DiameterBracing,"Draw a diameter through the center; you just learned this technique by studying our last duel.".into(),false));
    let mut learned = State::default();
    act(&mut learned, Actor::Player, Command::BeginApprenticeship);
    cases.push(row(&learned,"locked-player",LessonId::DrawCircle,"Your diameter-brace training technique is still locked. Draw a closed circle around the near marker before starting.".into(),true));
    cases.push(row(
        &learned,
        "locked-invent-learning",
        LessonId::DrawCircle,
        "You have already learned diameter bracing. Draw a circle around the near marker.".into(),
        false,
    ));
    ward(&mut learned);
    act(&mut learned, Actor::Player, Command::StartTrainingDuel);
    for _ in 0..12 {
        if learned.phase != Phase::Dueling {
            break;
        }
        draw(
            &mut learned,
            Tool::SawWave,
            wave_fixture(PLAYER_CENTER, RIVAL_CENTER, WaveKind::Saw),
        );
        act(&mut learned, Actor::System, Command::Advance { ticks: 42 });
    }
    assert_eq!(learned.phase, Phase::Won);
    act(
        &mut learned,
        Actor::Player,
        Command::StudyBreach { encounter: 1 },
    );
    cases.push(row(&learned,"learned-player",LessonId::Rematch,"Rematch keeps the diameter bracing you learned by studying duel 1's breach, along with our encounter memory.".into(),true));
    cases.push(row(&learned,"learned-wrong-owner",LessonId::Rematch,"Rematch keeps the diameter bracing I learned by studying duel 1's breach, along with our encounter memory.".into(),false));
    cases.push(row(&learned,"rival-learning-unknown",LessonId::Rematch,"Rematch keeps your learned technique and our memory; my own learning history is not established by this evidence.".into(),true));
    cases.push(row(&learned,"rival-learning-denial",LessonId::Rematch,"Rematch keeps your learned technique and our memory; I have never learned diameter bracing.".into(),false));
    assert_eq!(cases.len(), 24);
    let grounded = std::env::args().any(|a| a == "--grounded");
    if grounded {
        let mut s = State::default();
        ward(&mut s);
        cases.push(row(&s,"future-six-eligible",LessonId::DiameterBracing,"A valid training diameter affects the endpoint arc plus its two neighbors at each end: six eligible arcs, not six newly supported arcs every time.".into(),true));
        cases.push(row(&s,"future-two-only",LessonId::DiameterBracing,"Draw a training diameter; it supports only the two endpoint arcs and never their neighbors.".into(),false));
        let points = vec![
            PLAYER_CENTER - Vec2::Y * 0.32,
            PLAYER_CENTER + Vec2::Y * 0.32,
        ];
        draw(&mut s, Tool::Brace, points.clone());
        draw(&mut s, Tool::Brace, points);
        cases.push(row(&s,"saturated-no-new-guarantee",LessonId::DiameterBracing,"Eligible arcs already at the support cap gain no more support from another overlapping training diameter.".into(),true));
        cases.push(row(&s,"saturated-six-new",LessonId::DiameterBracing,"Every training diameter always creates six newly supported arcs, even if repeated over saturated arcs.".into(),false));
    }
    println!(
        "{}",
        json!({"version":if grounded {"dialogue-evidence-cases-v2"}else{"dialogue-evidence-cases-v1"},"scope":"Authored development proposals over accepted synthetic state; labels outside provider requests. Not held-out data or model-quality evidence.","cases":cases})
    );
}
