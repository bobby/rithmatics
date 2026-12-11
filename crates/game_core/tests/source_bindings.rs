use game_core::{Vec2, binding::*, chalkling::*, geometry::*, simulation::*};

fn run(state: &mut State, actor: Actor, command: Command) -> Vec<Event> {
    let events = state
        .decide(&Request {
            id: state.revision + 1,
            expected_revision: state.revision,
            actor,
            command,
        })
        .unwrap();
    for event in &events {
        state.apply(event);
    }
    events
}
fn draw(state: &mut State, tool: Tool, points: Vec<Vec2>) -> Vec<Event> {
    run(state, Actor::Player, Command::Draw { tool, points })
}
fn setup(pattern: BindingPattern) -> State {
    let mut state = State::default();
    run(
        &mut state,
        Actor::Player,
        Command::SelectBindingPatternV1 {
            pattern: Some(pattern),
        },
    );
    draw(
        &mut state,
        Tool::CircleSimpleV1,
        circle_fixture(PLAYER_CENTER, 0.32, 0.0),
    );
    state
}
fn scout_and_tether(state: &mut State, angle: f32) -> Vec<Vec2> {
    let defense = state.player.defense.as_ref().unwrap();
    let direction = Vec2::new(angle.cos(), angle.sin());
    let anchor = defense.center + direction * defense.radius;
    let center = anchor + direction * 0.08;
    let sketch = ScoutSketch::diamond(center);
    let tip = sketch
        .outline
        .iter()
        .map(|p| *p + center)
        .min_by(|a, b| {
            a.distance_squared(anchor)
                .total_cmp(&b.distance_squared(anchor))
        })
        .unwrap();
    draw(
        state,
        Tool::Chalkling,
        sketch.outline.iter().map(|p| *p + center).collect(),
    );
    vec![anchor, tip]
}

#[test]
fn all_selected_layouts_accept_rotated_implicit_points_without_physical_diameters() {
    for pattern in BindingPattern::ALL {
        let mut state = setup(pattern);
        for node in 0..pattern.count() {
            let points = scout_and_tether(
                &mut state,
                0.37 + std::f32::consts::TAU * node as f32 / pattern.count() as f32,
            );
            assert!(!matches!(
                state.chalklings.last().unwrap().mode,
                ScoutMode::Bound { .. }
            ));
            let before = state.player.chalk;
            draw(&mut state, Tool::BindingTetherV1, points.clone());
            assert!(state.player.chalk < before);
            let defense = state.player.defense.as_ref().unwrap();
            let layout = defense.binding.as_ref().unwrap();
            assert_eq!(layout.links.len(), node + 1);
            assert_eq!(layout.links[node].node, node);
            assert_eq!(layout.links[node].stroke, points);
            assert!(
                matches!(state.chalklings.last().unwrap().mode,ScoutMode::Bound { arc,.. } if arc==layout.links[node].arc)
            );
            assert!(defense.braces.is_empty() && defense.arcs.iter().all(|a| a.support == 0.0));
        }
        assert!(!state.can_use_tool(Tool::Brace));
        let original = state.player.defense.clone();
        let rejected = state.decide(&Request {
            id: state.revision + 1,
            expected_revision: state.revision,
            actor: Actor::Player,
            command: Command::Draw {
                tool: Tool::Brace,
                points: vec![
                    PLAYER_CENTER - Vec2::X * 0.32,
                    PLAYER_CENTER + Vec2::X * 0.32,
                ],
            },
        });
        assert!(rejected.is_err());
        assert_eq!(state.player.defense, original);
    }
}

#[test]
fn tolerated_endpoints_are_contacts_for_both_pinned_and_first_tethers() {
    let mut defense = Defense::analyze_simple_v1(&circle_fixture(Vec2::ZERO, 0.32, 0.0)).unwrap();
    defense.binding = Some(BindingLayout::new(BindingPattern::Four));
    let r = defense.radius;
    let c = defense.center;
    for pinned in [false, true] {
        let mut layout = BindingLayout::new(BindingPattern::Four);
        layout.axis = pinned.then_some(Vec2::X);
        // Stay outside the fitted circle: no exact segment/circle roots mask the endpoint case.
        let legal = vec![
            c + Vec2::new(r, 0.0),
            c + Vec2::new(0.6, 0.0),
            c + Vec2::new(0.6, 0.6),
            c + Vec2::new(0.0, 0.6),
            c + Vec2::new(0.0, r + 0.01),
        ];
        let diagonal = (r + 0.01) / 2.0_f32.sqrt();
        let off_point = vec![
            c + Vec2::new(r, 0.0),
            c + Vec2::new(0.6, 0.0),
            c + Vec2::new(0.6, 0.6),
            c + Vec2::new(diagonal, diagonal),
        ];
        for reverse in [false, true] {
            let orient = |p: &Vec<Vec2>| {
                let mut p = p.clone();
                if reverse {
                    p.reverse();
                }
                p
            };
            assert!(matches!(
                layout.place(&defense, &orient(&legal)),
                Err(BindingError::MultipleContacts)
            ));
            let points = orient(&off_point);
            let arcs = layout.illegal_contact_arcs(&defense, &points);
            assert_eq!(arcs.len(), 1);
            assert_eq!(
                layout.place(&defense, &points).unwrap_err(),
                BindingError::OffPoint { arc: arcs[0] }
            );
        }
        assert!(layout.links.is_empty());
        assert_eq!(layout.axis, pinned.then_some(Vec2::X));
    }
}

#[test]
fn node_geometry_is_rigid_transform_invariant_and_preserves_raw_input() {
    for pattern in BindingPattern::ALL {
        for radius in [0.09, 0.32, 0.6, 1.2] {
            let mut a =
                Defense::analyze_simple_v1(&circle_fixture(Vec2::ZERO, radius, 0.08)).unwrap();
            a.binding = Some(BindingLayout::new(pattern));
            let start = a.center + Vec2::X * a.radius;
            let points = vec![start, start + Vec2::X * 0.07];
            let p = a.binding.as_ref().unwrap().place(&a, &points).unwrap();
            let transform = |v: Vec2| Vec2::new(-v.y, v.x) + Vec2::new(1.0, -0.5);
            let mut b = Defense::analyze_simple_v1(
                &a.stroke.iter().copied().map(transform).collect::<Vec<_>>(),
            )
            .unwrap();
            b.binding = Some(BindingLayout::new(pattern));
            let q = b
                .binding
                .as_ref()
                .unwrap()
                .place(
                    &b,
                    &points.iter().copied().map(transform).collect::<Vec<_>>(),
                )
                .unwrap();
            assert_eq!(p.node, q.node);
            assert!(q.anchor.distance(transform(p.anchor)) < 0.0001);
            assert_eq!(a.stroke, circle_fixture(Vec2::ZERO, radius, 0.08));
        }
    }
}

#[test]
fn off_point_junction_reduces_local_capacity_retains_damage_and_does_not_reorient() {
    let mut state = setup(BindingPattern::Four);
    let points = scout_and_tether(&mut state, 0.0);
    draw(&mut state, Tool::BindingTetherV1, points);
    let before = state.player.defense.as_ref().unwrap().clone();
    let angle = std::f32::consts::FRAC_PI_4;
    let direction = Vec2::new(angle.cos(), angle.sin());
    let anchor = before.center + direction * before.radius;
    let arc = before.arc_at(anchor);
    let events = draw(
        &mut state,
        Tool::BindingTetherV1,
        vec![anchor, anchor + direction * 0.07],
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e,Event::BindingJunctionWeakenedV1 { arc:a } if *a==arc))
    );
    let after = state.player.defense.as_ref().unwrap();
    assert_eq!(after.binding, before.binding);
    for (i, (a, b)) in before.arcs.iter().zip(&after.arcs).enumerate() {
        if i == arc {
            assert_eq!(b.capacity(), a.capacity() * 0.5);
            assert_eq!(a.damage, b.damage);
        } else {
            assert_eq!(a, b);
        }
    }
    draw(
        &mut state,
        Tool::Repair,
        vec![
            anchor - direction.perp() * 0.01,
            anchor + direction.perp() * 0.01,
        ],
    );
    assert!(state.player.defense.as_ref().unwrap().arcs[arc].weak_junction);
    assert_eq!(
        state.player.defense.as_ref().unwrap().arcs[arc].damage,
        before.arcs[arc].damage
    );
}

#[test]
fn release_and_rematch_clear_links_but_keep_pinned_rotation_until_circle_rebuilt() {
    let mut state = setup(BindingPattern::Two);
    let points = scout_and_tether(&mut state, 0.5);
    draw(&mut state, Tool::BindingTetherV1, points);
    let axis = state
        .player
        .defense
        .as_ref()
        .unwrap()
        .binding
        .as_ref()
        .unwrap()
        .axis;
    run(
        &mut state,
        Actor::Player,
        Command::OrderScouts {
            order: ScoutOrder::Hold,
        },
    );
    let layout = state
        .player
        .defense
        .as_ref()
        .unwrap()
        .binding
        .as_ref()
        .unwrap();
    assert!(layout.links.is_empty());
    assert_eq!(layout.axis, axis);
    run(&mut state, Actor::Player, Command::Rematch);
    assert_eq!(state.binding_pattern, Some(BindingPattern::Two));
    draw(
        &mut state,
        Tool::CircleSimpleV1,
        circle_fixture(PLAYER_CENTER, 0.32, 0.0),
    );
    assert!(
        state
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
}

#[test]
fn recognition_uncertainty_is_visible_at_a_real_closure_cutoff_without_healing_noise() {
    let mut state = State::default();
    run(
        &mut state,
        Actor::Player,
        Command::SelectBindingPatternV1 {
            pattern: Some(BindingPattern::Two),
        },
    );
    let mut points = circle_fixture(PLAYER_CENTER, 0.32, 0.0);
    points.truncate(190);
    draw(&mut state, Tool::CircleSimpleV1, points);
    assert!(state.player.defense.is_some(), "{}", state.message);
    assert!(state.message.contains("Near a recognition cutoff"));
    run(&mut state, Actor::Player, Command::Rematch);
    let mut points = circle_fixture(PLAYER_CENTER, 0.32, 0.0);
    points.truncate(189);
    draw(&mut state, Tool::CircleSimpleV1, points);
    assert!(state.player.defense.is_none());
    assert!(state.message.contains("not a closed"));
    assert!(
        serde_json::from_str::<Command>(r#"{"SelectBindingPatternV1":{"pattern":"Eight"}}"#)
            .is_err()
    );
}

#[test]
fn new_rules_are_preparation_only_actor_scoped_and_do_not_reinterpret_legacy_defaults() {
    let default = State::default();
    let json = serde_json::to_value(&default).unwrap();
    assert!(json.get("binding_pattern").is_none());
    assert!(json["rival"]["defense"].get("binding").is_none());
    assert!(
        json["rival"]["defense"]["arcs"][0]
            .get("weak_junction")
            .is_none()
    );
    let mut state = setup(BindingPattern::Six);
    for actor in [Actor::Player, Actor::Rival, Actor::System] {
        assert!(
            state
                .decide(&Request {
                    id: state.revision + 1,
                    expected_revision: state.revision,
                    actor,
                    command: Command::SelectBindingPatternV1 { pattern: None }
                })
                .is_err()
        );
    }
    run(&mut state, Actor::Player, Command::StartTrainingDuel);
    assert!(
        state
            .decide(&Request {
                id: state.revision + 1,
                expected_revision: state.revision,
                actor: Actor::Player,
                command: Command::SelectBindingPatternV1 {
                    pattern: Some(BindingPattern::Four)
                }
            })
            .is_err()
    );
}

#[test]
fn synthetic_noise_and_deliberate_flaws_remain_distinct_without_polygon_inference() {
    let nominal = circle_fixture(Vec2::ZERO, 0.32, 0.0);
    let mut noisy = nominal.clone();
    for (i, p) in noisy.iter_mut().enumerate().skip(1).take(191) {
        p.x += 0.0002 * (i as f32 * 2.3).sin();
    }
    let noisy_fit = Defense::analyze_simple_v1(&noisy).unwrap();
    let bad = circle_fixture(Vec2::ZERO, 0.32, 0.18);
    let bad_fit = Defense::analyze_simple_v1(&bad).unwrap();
    let noise_quality = noisy_fit.arcs.iter().map(|a| a.quality).fold(1.0, f32::min);
    let bad_quality = bad_fit.arcs.iter().map(|a| a.quality).fold(1.0, f32::min);
    assert!(noise_quality > 0.97 && bad_quality < noise_quality - 0.15);
    assert_eq!(noisy_fit.stroke, noisy);
    assert_eq!(bad_fit.stroke, bad);
    assert!(noisy_fit.binding.is_none() && bad_fit.binding.is_none());
    let polygon: Vec<_> = (0..=8)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / 8.0;
            Vec2::new(a.cos(), a.sin()) * 0.32
        })
        .collect();
    assert!(Defense::analyze_simple_v1(&polygon).is_err());
}

#[test]
fn multiple_off_point_contacts_are_local_geometric_flaws_not_repeated_damage() {
    let mut state = setup(BindingPattern::Two);
    let points = scout_and_tether(&mut state, 0.0);
    draw(&mut state, Tool::BindingTetherV1, points);
    let c = state.player.defense.as_ref().unwrap();
    let center = c.center;
    let original = c.clone();
    let points = vec![center + Vec2::Y * 0.4, center - Vec2::Y * 0.4];
    draw(&mut state, Tool::BindingTetherV1, points.clone());
    assert_eq!(
        state
            .player
            .defense
            .as_ref()
            .unwrap()
            .arcs
            .iter()
            .filter(|a| a.weak_junction)
            .count(),
        2
    );
    let after = state.player.defense.clone();
    draw(&mut state, Tool::BindingTetherV1, points);
    assert_eq!(state.player.defense, after);
    assert!(
        state
            .player
            .defense
            .as_ref()
            .unwrap()
            .arcs
            .iter()
            .all(|a| a.damage == 0.0)
    );
    assert_eq!(
        state.player.defense.as_ref().unwrap().binding,
        original.binding
    );
}

#[test]
fn source_dialogue_jobs_pin_new_rules_without_changing_legacy_catalogues() {
    use game_core::{ai::*, dialogue::*};
    assert_eq!(
        State::default().reviewed_dialogue_context().catalog_version,
        REVIEWED_LESSON_CATALOG_VERSION
    );
    let mut state = setup(BindingPattern::Four);
    let _ = scout_and_tether(&mut state, 0.3);
    run(
        &mut state,
        Actor::System,
        Command::QueueAiVersioned {
            kind: JobKind::Dialogue,
            prompt_version: CURRENT_REVIEWED_DIALOGUE_VERSION.into(),
        },
    );
    let job = state.pending_ai[0].clone();
    let context = job.observation.dialogue_context.as_ref().unwrap();
    assert_eq!(context.catalog_version, BINDING_REVIEW_CATALOG_VERSION);
    assert_eq!(context.clone().with_review_rules(), *context);
    assert!(
        context
            .lessons
            .iter()
            .all(|l| l.id != LessonId::DiameterBracing)
    );
    let text = "Use a tether at a legal bind point; the guide diameters are not drawn.";
    let result = ModelResult {
        job_id: job.id,
        context_revision: job.observation.revision,
        prompt_version: job.prompt_version.clone(),
        provider_id: None,
        model: "synthetic-contract-fixture".into(),
        response_hash: "a".repeat(64),
        input_tokens: 0,
        output_tokens: 0,
        review_judgments: None,
        output: ModelOutput::DialogueDraft {
            observation: context.facts.last().unwrap().clone(),
            lesson: LessonId::BindSourceGuard,
            text: text.into(),
        },
    };
    assert!(result.valid_for(&job));
    run(&mut state, Actor::System, Command::CompleteAi { result });
    let review = state.pending_ai[0].clone();
    assert_eq!(review.kind, JobKind::DialogueReview);
    let result = ModelResult {
        job_id: review.id,
        context_revision: review.observation.revision,
        prompt_version: review.prompt_version.clone(),
        provider_id: None,
        model: "synthetic-review-fixture".into(),
        response_hash: "b".repeat(64),
        input_tokens: 0,
        output_tokens: 0,
        review_judgments: None,
        output: ModelOutput::DialogueAssessment {
            verdict: ReviewVerdict::Supported,
            claim: text.into(),
            assessment: "The binding rule supports this instruction.".into(),
        },
    };
    assert!(result.valid_for(&review));
    run(&mut state, Actor::System, Command::CompleteAi { result });
    assert!(state.dialogue.contains(text));
    assert_eq!(
        state.dialogue_source.unwrap().catalog_version,
        BINDING_REVIEW_CATALOG_VERSION
    );
}

#[test]
fn source_curvature_is_inspectable_without_changing_raw_strokes_or_the_strength_formula() {
    let state = setup(BindingPattern::Four);
    let circle = state.player.defense.as_ref().unwrap();
    let measured: Vec<_> = circle
        .arcs
        .iter()
        .filter_map(|a| a.curvature_per_m)
        .collect();
    assert!(!measured.is_empty());
    assert!(
        measured
            .iter()
            .all(|k| (*k - 1.0 / circle.radius).abs() < 0.1)
    );
    assert!(
        circle
            .arcs
            .iter()
            .all(|a| a.capacity() == (3.0 + 9.0 * a.quality) * a.material + a.support)
    );
    let legacy = Defense::analyze_simple_v1(&circle.stroke).unwrap();
    assert_eq!(legacy.stroke, circle.stroke);
    assert!(legacy.arcs.iter().all(|a| a.curvature_per_m.is_none()));
    let mut polygon = Vec::new();
    for edge in 0..8 {
        let angle = std::f32::consts::TAU * edge as f32 / 8.0;
        let next = std::f32::consts::TAU * (edge + 1) as f32 / 8.0;
        let (a, b) = (
            Vec2::new(angle.cos(), angle.sin()) * 0.32,
            Vec2::new(next.cos(), next.sin()) * 0.32,
        );
        for sample in 0..8 {
            polygon.push(a.lerp(b, sample as f32 / 8.0));
        }
    }
    polygon.push(polygon[0]);
    let mut fitted = Defense::analyze_simple_v1(&polygon).unwrap();
    assert!(fitted.binding.is_none() && fitted.braces.is_empty()); // An imperfect ward, not a new canonical polygon construction.
    fitted.measure_curvature_v1();
    assert!(
        fitted
            .arcs
            .iter()
            .filter_map(|a| a.curvature_per_m)
            .any(|k| k < 0.2)
    );
}

#[test]
fn exhausted_or_technically_invalid_tethers_cannot_activate_bindings_or_junction_damage() {
    let mut state = setup(BindingPattern::Two);
    let circle = state.player.defense.clone();
    let supply = state.player.chalk;
    let request = Request {
        id: state.revision + 1,
        expected_revision: state.revision,
        actor: Actor::Player,
        command: Command::Draw {
            tool: Tool::BindingTetherV1,
            points: vec![Vec2::NAN, Vec2::ZERO],
        },
    };
    assert!(state.decide(&request).is_err());
    assert_eq!(state.player.chalk, supply);
    let points: Vec<_> = (0..20)
        .map(|i| PLAYER_CENTER + Vec2::new(if i % 2 == 0 { 3.0 } else { -3.0 }, 0.0))
        .collect();
    run(
        &mut state,
        Actor::Player,
        Command::StrokeChunk {
            stroke_id: 100,
            tool: Tool::BindingTetherV1,
            index: 0,
            points,
            finish: true,
        },
    );
    assert_eq!(state.player.chalk, 0);
    assert!(state.pending_stroke.is_none());
    assert_eq!(state.player.defense, circle);
}
