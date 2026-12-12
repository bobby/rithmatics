use game_core::{Vec2, ai::*, binding::BindingPattern, dialogue::*, geometry::*, simulation::*};
fn act(s: &mut State, actor: Actor, command: Command) {
    let events = s
        .decide(&Request {
            id: s.revision + 1,
            expected_revision: s.revision,
            actor,
            command,
        })
        .unwrap();
    for event in events {
        s.apply(&event)
    }
}
fn draw(s: &mut State, tool: Tool, points: Vec<Vec2>) {
    act(s, Actor::Player, Command::Draw { tool, points });
}
#[test]
fn predicted_eligible_footprint_matches_real_modular_support_overlap_and_saturation() {
    let mut s = State::default();
    draw(
        &mut s,
        Tool::CircleSimpleV1,
        circle_fixture(PLAYER_CENTER, 0.32, 0.0),
    );
    let c = s.dialogue_context_for(GROUNDED_DIALOGUE_VERSION);
    let rule = c.evidence.unwrap().diameter_brace_rule.unwrap();
    assert_eq!(
        (
            rule.eligible_arcs_per_endpoint,
            rule.eligible_arcs_per_diameter
        ),
        (3, 6)
    );
    for (index, angle) in [0.03_f32, 0.03, 0.03].into_iter().enumerate() {
        let axis = Vec2::new(angle.cos(), angle.sin()) * 0.32;
        let endpoints = [PLAYER_CENTER - axis, PLAYER_CENTER + axis];
        let defense = s.player.defense.as_ref().unwrap();
        let mut eligible: Vec<_> = endpoints
            .iter()
            .flat_map(|p| {
                rule.endpoint_neighbor_offsets.map(|offset| {
                    (defense.arc_at(*p) as i32 + i32::from(offset))
                        .rem_euclid(rule.arc_count as i32) as usize
                })
            })
            .collect();
        eligible.sort();
        eligible.dedup();
        assert_eq!(eligible.len(), rule.eligible_arcs_per_diameter);
        draw(&mut s, Tool::Brace, endpoints.to_vec());
        let arcs = &s.player.defense.as_ref().unwrap().arcs;
        for (i, arc) in arcs.iter().enumerate() {
            assert_eq!(
                arc.support,
                if eligible.contains(&i) {
                    ((index as u32 + 1) * rule.support_increment).min(rule.support_cap_per_arc)
                        as f32
                } else {
                    0.0
                }
            );
        }
    }
    let old = s.dialogue_context_for(EVIDENCE_DIALOGUE_VERSION);
    assert!(old.evidence.unwrap().diameter_brace_rule.is_none());
    assert!(
        !serde_json::to_string(&s.dialogue_context_for(EVIDENCE_DIALOGUE_VERSION))
            .unwrap()
            .contains("diameter_brace_rule")
    );
}
#[test]
fn future_rule_does_not_grant_bracing_in_binding_profile_or_change_old_catalog() {
    let mut s = State::default();
    act(
        &mut s,
        Actor::Player,
        Command::SelectBindingPatternV1 {
            pattern: Some(BindingPattern::ALL[2]),
        },
    );
    draw(
        &mut s,
        Tool::CircleSimpleV1,
        circle_fixture(PLAYER_CENTER, 0.32, 0.06),
    );
    let c = s.dialogue_context_for(GROUNDED_DIALOGUE_VERSION);
    assert_eq!(c.catalog_version, GROUNDED_CATALOG_VERSION);
    assert!(c.evidence.as_ref().unwrap().diameter_brace_rule.is_some());
    assert!(
        !c.evidence
            .unwrap()
            .player_progression
            .diameter_bracing_tool_available
    );
    assert!(!c.lessons.iter().any(|l| l.id == LessonId::DiameterBracing));
    assert!(
        c.review_invariants
            .iter()
            .any(|r| r.contains("Source-binding profiles do not allow"))
    );
    assert_eq!(
        s.dialogue_context_for(EVIDENCE_DIALOGUE_VERSION)
            .catalog_version,
        EVIDENCE_CATALOG_VERSION
    );
}
