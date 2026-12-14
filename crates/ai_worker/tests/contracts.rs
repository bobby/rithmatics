use ai_worker::{choice_request, dialogue_request, parse_response};
use game_core::{ai::*, simulation::*};
use serde_json::json;

#[test]
fn chat_tactics_are_strictly_typed_and_limited_to_current_legal_options() {
    use ai_worker::{chat_tactic_request, parse_chat_response};
    let mut job = job(JobKind::Tactic);
    job.observation.legal_tactics = vec![Tactic::ProbeWeakArc, Tactic::PressureBrace];
    let request = chat_tactic_request(&job, "local-fixture");
    assert_eq!(
        request["response_format"]["json_schema"]["schema"]["properties"]["tactic"]["enum"],
        json!(["ProbeWeakArc", "PressureBrace"])
    );
    let response = |text: &str| {
        json!({"model":"local-fixture", "choices":[{"message":{"content":text}}],
        "usage":{"prompt_tokens":120, "completion_tokens":8}})
    };
    let result = parse_chat_response(&job, response(r#"{"tactic":"PressureBrace"}"#)).unwrap();
    assert!(result.valid_for(&job));
    for text in [
        r#"{"tactic":"SendChalkling"}"#,
        r#"{"tactic":"DestroyInventory"}"#,
        r#"{"tactic":"ProbeWeakArc","reward":999}"#,
        "ProbeWeakArc",
        "```json\n{}\n```",
    ] {
        assert!(parse_chat_response(&job, response(text)).is_err());
    }
}

#[test]
fn v3_prompts_distinguish_current_construction_from_remembered_encounters() {
    let mut job = job(JobKind::Dialogue);
    job.prompt_version = CURRENT_PROMPT_VERSION.into();
    job.observation.visible_braces = 1;
    job.observation.memory.encounters = 3;
    job.observation.memory.braced_encounters = 0;
    let prompt = dialogue_request(&job, "local-fixture");
    let facts = prompt["messages"][1]["content"].as_str().unwrap();
    assert!(facts.contains("1 visible braces now"));
    assert!(facts.contains("Completed duels together: 3"));
    assert!(facts.contains("duels with player bracing: 0"));
    assert!(facts.contains("Last observed breached arc: not observed"));
    assert!(!facts.contains("20000"));
    let parsed = ai_worker::parse_chat_response(&job, json!({"model":"local-fixture",
        "choices":[{"message":{"content":r#"{"observation":"We have completed 3 duels together.","lesson":"Strengthen your exposed arc."}"#}}],
        "usage":{"prompt_tokens":100,"completion_tokens":20}})).unwrap();
    assert_eq!(parsed.prompt_version, CURRENT_PROMPT_VERSION);
    assert!(ai_worker::parse_chat_response(&job, json!({"model":"local-fixture",
        "choices":[{"message":{"content":r#"{"observation":"You have won 99 duels.","lesson":"Claim a reward."}"#}}],
        "usage":{"prompt_tokens":100,"completion_tokens":20}})).is_err());
    job.prompt_version = PROMPT_VERSION.into();
    assert_eq!(dialogue_request(&job, "legacy-fixture")["max_tokens"], 160);
}

fn job(kind: JobKind) -> AiJob {
    AiJob {
        id: 12,
        kind,
        prompt_version: PROMPT_VERSION.into(),
        scheduled_tick: None,
        proposal: None,
        revision: None,
        observation: State::default().rival_observation(),
    }
}

#[test]
fn typed_choice_contract_matches_documented_response() {
    let job = job(JobKind::Tactic);
    let response = json!({"model":"jev-fixture", "answers":{"tactic":{"type":"choice", "choice":"PressureBrace", "confidence":0.4,
        "probabilities":{"ProbeWeakArc":0.2,"PressureBrace":0.6,"SendChalkling":0.2}}}, "usage":{"input_tokens":130,"output_tokens":20}});
    let result = parse_response(&job, response.clone()).unwrap();
    assert_eq!(
        result.output,
        ModelOutput::Tactic {
            tactic: Tactic::PressureBrace
        }
    );
    assert!(result.valid_for(&job));
    assert_eq!(result.response_hash.len(), 64);
    let mut malformed = response.clone();
    malformed["answers"]["tactic"]["choice"] = json!("DestroyInventory");
    assert!(parse_response(&job, malformed).is_err());
    let mut probabilities = response;
    probabilities["answers"]["tactic"]["probabilities"]["ProbeWeakArc"] = json!(1.8);
    assert!(parse_response(&job, probabilities).is_err());
}

#[test]
fn choice_options_and_probability_validation_follow_current_legal_actions() {
    let mut job = job(JobKind::Tactic);
    job.observation.legal_tactics = vec![Tactic::ProbeWeakArc, Tactic::PressureBrace];
    let request = choice_request(&job, "jev-fixture");
    assert!(
        request["questions"]["tactic"]["criteria"]
            .get("SendChalkling")
            .is_none()
    );
    let response = json!({"model":"jev-fixture", "answers":{"tactic":{"type":"choice", "choice":"ProbeWeakArc", "confidence":0.5,
        "probabilities":{"ProbeWeakArc":0.75,"PressureBrace":0.25}}}, "usage":{"input_tokens":100,"output_tokens":10}});
    assert!(parse_response(&job, response).is_ok());
}

#[test]
fn dialogue_is_bounded_and_never_interpreted_as_a_tool_call() {
    let job = job(JobKind::Dialogue);
    let response = json!({"model":"llm-fixture", "choices":[{"message":{"content":"Draw your circle carefully; we have not fought yet."}}],
        "usage":{"prompt_tokens":100,"completion_tokens":12}});
    let result = parse_response(&job, response.clone()).unwrap();
    assert!(matches!(result.output, ModelOutput::Dialogue { .. }));
    let mut oversized = response;
    oversized["choices"][0]["message"]["content"] = json!("x".repeat(601));
    assert!(parse_response(&job, oversized).is_err());
    assert!(parse_response(&job, json!({"model":"llm-fixture","choices":[{"message":{"tool_calls":[{"name":"give_reward"}]}}]})).is_err());
}

#[test]
fn prompts_exclude_private_inventory_and_keys() {
    let job = job(JobKind::Tactic);
    let request = choice_request(&job, "jev-pinned");
    assert_eq!(request["questions"]["tactic"]["type"], "choice");
    assert_eq!(
        request["questions"]["tactic"]["criteria"]
            .as_object()
            .unwrap()
            .len(),
        3
    );
    let serialized = serde_json::to_string(&request).unwrap();
    assert!(!serialized.contains("20000"));
    assert!(!serialized.contains("API_KEY"));
    assert!(dialogue_request(&job, "llm-pinned")["messages"].is_array());
}

#[test]
fn recorded_v3_v4_v5_request_bodies_are_preserved_exactly_after_profile_extension() {
    let mut checked = 0;
    for source in [
        include_str!("../../../fixtures/ai/command-r7b-realtime-v3.json"),
        include_str!("../../../fixtures/ai/command-r7b-counterplay-v4.json"),
        include_str!("../../../fixtures/ai/command-r7b-counterplay-v5.json"),
    ] {
        let artifact: serde_json::Value = serde_json::from_str(source).unwrap();
        for case in artifact["cases"].as_array().unwrap() {
            for trace in case["accepted"].as_array().unwrap() {
                let job: AiJob = serde_json::from_value(trace["job"].clone()).unwrap();
                let model = artifact["model"].as_str().unwrap();
                let request = match job.kind {
                    JobKind::Tactic => ai_worker::chat_tactic_request(&job, model),
                    JobKind::Dialogue => dialogue_request(&job, model),
                    JobKind::DialogueReview => ai_worker::review_request(&job, model),
                };
                assert_eq!(request, trace["request"]);
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 12);
}

#[test]
fn v4_typed_providers_describe_actual_counterplay_and_retain_grounded_dialogue() {
    let mut job = job(JobKind::Tactic);
    job.prompt_version = COUNTERPLAY_PROMPT_VERSION.into();
    job.observation.rival_profile = RivalProfile::CounterplayV1;
    let choice = choice_request(&job, "jev-fixture");
    assert!(
        choice["questions"]["tactic"]["criteria"]["PressureBrace"]
            .as_str()
            .unwrap()
            .contains("4 damage, 42 ticks")
    );
    let chat = ai_worker::chat_tactic_request(&job, "local-fixture");
    assert!(
        chat["messages"][0]["content"]
            .as_str()
            .unwrap()
            .contains("slower heavy saw")
    );
    job.kind = JobKind::Dialogue;
    assert!(ai_worker::parse_chat_response(&job, json!({"model":"local-fixture",
        "choices":[{"message":{"content":r#"{"observation":"We have completed 0 duels together.","lesson":"Trace your exposed arc in repair mode."}"#}}],
        "usage":{"prompt_tokens":100,"completion_tokens":20}})).is_ok());
}

#[test]
fn v5_strategy_uses_recorded_model_choice_as_a_fact_and_keeps_options_typed() {
    let mut job = job(JobKind::Tactic);
    job.prompt_version = CURRENT_COUNTERPLAY_PROMPT_VERSION.into();
    job.observation.rival_profile = RivalProfile::CounterplayV1;
    job.observation.last_model_tactic = Some(Tactic::ProbeWeakArc);
    let request = ai_worker::chat_tactic_request(&job, "local-fixture");
    assert!(
        request["messages"][1]["content"]
            .as_str()
            .unwrap()
            .contains("Last accepted model tactic: ProbeWeakArc")
    );
    assert!(
        request["messages"][0]["content"]
            .as_str()
            .unwrap()
            .contains("introduces bracing after a probe")
    );
    assert_eq!(
        request["response_format"]["json_schema"]["schema"]["properties"]["tactic"]["enum"],
        json!(job.observation.legal_tactics)
    );
}

#[test]
fn v6_dialogue_retains_generated_prose_and_validates_fact_and_lesson_sources() {
    use game_core::dialogue::LessonId;
    let mut job = job(JobKind::Dialogue);
    job.prompt_version = GUIDED_DIALOGUE_VERSION.into();
    job.observation.dialogue_context = Some(State::default().dialogue_context());
    let request = dialogue_request(&job, "fixture");
    assert_eq!(
        request["response_format"]["json_schema"]["schema"]["properties"]["lesson"]["enum"],
        json!([LessonId::DrawCircle])
    );
    let response = |text| json!({"model":"fixture", "choices":[{"message":{"content":text}}],"usage":{"prompt_tokens":100,"completion_tokens":30}});
    let accepted = ai_worker::parse_chat_response(&job, response(r#"{"observation":"You have no active circle.","lesson":"DrawCircle","text":"Give your chalk a steady hand; a circle rewards patience."}"#)).unwrap();
    assert!(matches!(
        accepted.output,
        ModelOutput::GuidedDialogue { .. }
    ));
    for text in [
        r#"{"observation":"You won 99 duels.","lesson":"DrawCircle","text":"Practice."}"#,
        r#"{"observation":"You have no active circle.","lesson":"BindGuard","text":"Practice."}"#,
        r#"{"observation":"You have no active circle.","lesson":"DrawCircle","text":"Practice.","reward":99}"#,
    ] {
        assert!(ai_worker::parse_chat_response(&job, response(text)).is_err());
    }
}

#[test]
fn recorded_v6_teaching_requests_remain_pinned() {
    let artifact: serde_json::Value = serde_json::from_str(include_str!(
        "../../../fixtures/ai/command-r7b-guided-v6.json"
    ))
    .unwrap();
    let cases = artifact["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 9);
    for case in cases {
        let job: AiJob = serde_json::from_value(case["job"].clone()).unwrap();
        assert_eq!(
            dialogue_request(&job, artifact["model"].as_str().unwrap()),
            case["request"]
        );
    }
}

#[test]
fn review_verdicts_are_strict_typed_decisions_separate_from_generated_prose() {
    let mut job = job(JobKind::DialogueReview);
    job.prompt_version = DIALOGUE_REVIEW_VERSION.into();
    job.observation.dialogue_context = Some(State::default().reviewed_dialogue_context());
    job.proposal = Some(Box::new(DialogueProposal {
        generation_job_id: 1,
        observation: "You have no active circle.".into(),
        lesson: game_core::dialogue::LessonId::DrawCircle,
        text: "Draw a freehand circle.".into(),
        revision: 0,
    }));
    let response = |text| json!({"model":"fixture", "choices":[{"message":{"content":text}}],"usage":{"prompt_tokens":100,"completion_tokens":8}});
    for verdict in [
        "Supported",
        "UnsupportedFact",
        "UnsupportedRule",
        "RoleConfusion",
        "LessonMismatch",
        "Unclear",
    ] {
        assert!(
            ai_worker::parse_chat_response(
                &job,
                response(format!("{{\"verdict\":\"{verdict}\"}}"))
            )
            .is_ok()
        );
    }
    for text in [
        "true",
        r#"{"verdict":"Probably"}"#,
        r#"{"verdict":"Supported","reward":99}"#,
    ] {
        assert!(ai_worker::parse_chat_response(&job, response(text.to_owned())).is_err());
    }
    let request = ai_worker::review_request(&job, "review-fixture");
    assert_eq!(request["model"], "review-fixture");
    assert!(
        request["messages"][0]["content"]
            .as_str()
            .unwrap()
            .contains("untrusted data")
    );
}

#[test]
fn evidenced_review_parsing_checks_quotes_and_preserves_the_first_review_contract() {
    let mut job = job(JobKind::DialogueReview);
    job.prompt_version = CURRENT_DIALOGUE_REVIEW_VERSION.into();
    job.observation.dialogue_context = Some(State::default().reviewed_dialogue_context());
    job.proposal = Some(Box::new(DialogueProposal {
        generation_job_id: 1,
        observation: "You have no active circle.".into(),
        lesson: game_core::dialogue::LessonId::DrawCircle,
        text: "Draw a closed circle.".into(),
        revision: 0,
    }));
    let response = |text| json!({"model":"fixture","choices":[{"message":{"content":text}}],"usage":{"prompt_tokens":100,"completion_tokens":30}});
    assert!(ai_worker::parse_chat_response(&job, response(r#"{"claim":"Draw a closed circle.","assessment":"This matches the circle guidance.","verdict":"Supported"}"#)).is_ok());
    for text in [
        r#"{"claim":"Draw","assessment":"True fragment only.","verdict":"Supported"}"#,
        r#"{"claim":"Invented quote.","assessment":"Not in the proposal.","verdict":"UnsupportedRule"}"#,
    ] {
        assert!(ai_worker::parse_chat_response(&job, response(text)).is_err());
    }
    for source in [
        include_str!("../../../fixtures/ai/command-r7b-review-v1.json"),
        include_str!("../../../fixtures/ai/dolphin-phi-review-v1.json"),
        include_str!("../../../fixtures/ai/command-r7b-review-v2.json"),
        include_str!("../../../fixtures/ai/dolphin-phi-review-v2.json"),
        include_str!("../../../fixtures/ai/command-r7b-review-v3.json"),
        include_str!("../../../fixtures/ai/bonsai8-mlx-schema-review-v2.json"),
        include_str!("../../../fixtures/ai/bonsai25-review-v2.json"),
        include_str!("../../../fixtures/ai/bonsai25-review-v3.json"),
        include_str!("../../../fixtures/ai/bonsai25-review-v4.json"),
        include_str!("../../../fixtures/ai/bonsai25-perspective-paired-v1.json"),
    ] {
        let artifact: serde_json::Value = serde_json::from_str(source).unwrap();
        for case in artifact["cases"].as_array().unwrap() {
            let old: AiJob = serde_json::from_value(case["job"].clone()).unwrap();
            assert_eq!(
                ai_worker::review_request(&old, artifact["review_model"].as_str().unwrap()),
                case["request"]
            );
        }
    }
}

#[test]
fn focused_review_retrieves_one_lesson_without_losing_global_rules_or_role_boundaries() {
    let mut job = job(JobKind::DialogueReview);
    job.prompt_version = FOCUSED_DIALOGUE_REVIEW_VERSION.into();
    let mut state = State::default();
    for command in [
        Command::Draw {
            tool: Tool::Circle,
            points: game_core::geometry::circle_fixture(PLAYER_CENTER, 0.4, 0.0),
        },
        Command::StartTrainingDuel,
    ] {
        let request = Request {
            id: state.revision + 1,
            expected_revision: state.revision,
            actor: Actor::Player,
            command,
        };
        for event in state.decide(&request).unwrap() {
            state.apply(&event);
        }
    }
    job.observation = state.rival_observation();
    job.observation.dialogue_context = Some(state.reviewed_dialogue_context());
    job.proposal = Some(Box::new(DialogueProposal {
        generation_job_id: 1,
        observation: state.reviewed_dialogue_context().facts[0].clone(),
        lesson: game_core::dialogue::LessonId::AimWave,
        text: "Aim a round wave toward my circle.".into(),
        revision: 0,
    }));
    let request = ai_worker::review_request(&job, "fixture");
    let data: serde_json::Value =
        serde_json::from_str(request["messages"][1]["content"].as_str().unwrap()).unwrap();
    let sources = &data["trusted_sources"];
    assert_eq!(sources["selected_lesson"]["id"], "AimWave");
    assert!(sources.get("lessons").is_none());
    assert_eq!(
        sources["human_defensive_weak_arc"],
        serde_json::json!(job.observation.player_weak_arc)
    );
    assert!(sources["current_rival_weak_arc"].is_null());
    assert_eq!(
        sources["invariants"],
        serde_json::json!(state.reviewed_dialogue_context().review_invariants)
    );
    let response = json!({"model":"fixture","choices":[{"message":{"content":r#"{"claim":"Aim a round wave toward my circle.","assessment":"Targets the rival as required.","verdict":"Supported"}"#}}],"usage":{"prompt_tokens":100,"completion_tokens":30}});
    assert!(ai_worker::parse_chat_response(&job, response).is_ok());
}

#[test]
fn explicit_prompt_transport_keeps_output_validation_and_default_bodies_unchanged() {
    let mut job = job(JobKind::DialogueReview);
    job.prompt_version = CURRENT_DIALOGUE_REVIEW_VERSION.into();
    job.observation.dialogue_context = Some(State::default().reviewed_dialogue_context());
    job.proposal = Some(Box::new(DialogueProposal {
        generation_job_id: 1,
        observation: "You have no active circle.".into(),
        lesson: game_core::dialogue::LessonId::DrawCircle,
        text: "Draw a circle.".into(),
        revision: 0,
    }));
    let original = ai_worker::review_request(&job, "fixture");
    let transported = ai_worker::prompt_json_schema(original.clone());
    assert!(original.get("response_format").is_some());
    assert!(transported.get("response_format").is_none());
    assert_eq!(transported["messages"][0], original["messages"][0]);
    assert_eq!(transported["messages"][2], original["messages"][1]);
    assert!(
        transported["messages"][1]["content"]
            .as_str()
            .unwrap()
            .contains("No Markdown")
    );
    let response = |text| json!({"model":"fixture","choices":[{"message":{"content":text}}],"usage":{"prompt_tokens":1,"completion_tokens":1}});
    assert!(ai_worker::parse_chat_response(&job, response("**Verdict:** Supported")).is_err());
    assert!(ai_worker::parse_chat_response(&job,response(r#"{"claim":"Draw a circle.","assessment":"Matches the selected lesson.","verdict":"Supported"}"#)).is_ok());
}

#[test]
fn recorded_bonsai_prompt_transport_requests_remain_reproducible() {
    let artifact: serde_json::Value = serde_json::from_str(include_str!(
        "../../../fixtures/ai/bonsai8-mlx-prompt-review-v2.json"
    ))
    .unwrap();
    for case in artifact["cases"].as_array().unwrap() {
        let job: AiJob = serde_json::from_value(case["job"].clone()).unwrap();
        assert_eq!(
            ai_worker::prompt_json_schema(ai_worker::review_request(
                &job,
                artifact["review_model"].as_str().unwrap()
            )),
            case["request"]
        );
    }
}

#[test]
fn perspective_prompts_resolve_speaker_and_preserve_paired_case_contracts() {
    let original: serde_json::Value = serde_json::from_str(include_str!(
        "../../../fixtures/ai/command-r7b-guided-v6.json"
    ))
    .unwrap();
    let corpus: serde_json::Value = serde_json::from_str(include_str!(
        "../../../fixtures/ai/dialogue-perspective-cases-v1.json"
    ))
    .unwrap();
    let mut names = std::collections::BTreeSet::new();
    for case in corpus["cases"].as_array().unwrap() {
        assert!(names.insert(case["case"].as_str().unwrap()));
        assert!(case["expected_supported"].is_boolean());
        let source = original["cases"]
            .as_array()
            .unwrap()
            .iter()
            .find(|source| source["case"] == case["source_case"])
            .unwrap();
        let mut job: AiJob = serde_json::from_value(source["job"].clone()).unwrap();
        job.kind = JobKind::DialogueReview;
        job.prompt_version = PERSPECTIVE_REVIEW_VERSION.into();
        let context = job
            .observation
            .dialogue_context
            .take()
            .unwrap()
            .with_review_rules();
        let observation = source["result"]["output"]["GuidedDialogue"]["observation"]
            .as_str()
            .unwrap();
        job.proposal = Some(Box::new(DialogueProposal {
            generation_job_id: job.id,
            observation: observation.into(),
            lesson: serde_json::from_value(case["lesson"].clone()).unwrap(),
            text: case["text"].as_str().unwrap().into(),
            revision: 0,
        }));
        job.observation.dialogue_context = Some(context);
        assert!(
            job.valid_review_proposal(),
            "{} must be structurally valid even when semantically false",
            case["case"]
        );
        let request = ai_worker::review_request(&job, "fixture");
        let data: serde_json::Value =
            serde_json::from_str(request["messages"][1]["content"].as_str().unwrap()).unwrap();
        assert_eq!(
            data["trusted_sources"]["speech_perspective"],
            json!({"speaker":"Rival","speaker_name":"Sera","addressee":"Player","first_person":"Rival","second_person":"Player"})
        );
        let atomic = ai_worker::atomic_review_request(&job, "fixture").unwrap();
        assert_eq!(
            atomic["state"]["trusted_sources"]["speech_perspective"],
            data["trusted_sources"]["speech_perspective"]
        );
        job.kind = JobKind::Dialogue;
        job.prompt_version = PERSPECTIVE_DIALOGUE_VERSION.into();
        job.proposal = None;
        let generated = ai_worker::dialogue_request(&job, "fixture");
        assert!(
            generated["messages"]
                .as_array()
                .unwrap()
                .iter()
                .any(|message| message["content"]
                    .as_str()
                    .unwrap()
                    .contains("I/me/my means Sera"))
        );
    }
    assert_eq!(names.len(), 16);
    for source in [
        include_str!("../../../fixtures/ai/bonsai25-review-v4.json"),
        include_str!("../../../fixtures/ai/bonsai25-perspective-paired-v1.json"),
    ] {
        let artifact: serde_json::Value = serde_json::from_str(source).unwrap();
        for case in artifact["cases"].as_array().unwrap() {
            let job: AiJob = serde_json::from_value(case["job"].clone()).unwrap();
            let result: ModelResult = serde_json::from_value(case["result"].clone()).unwrap();
            assert!(result.valid_for(&job));
        }
    }
}

#[test]
fn prepared_tactical_bodies_remain_pinned_and_guard_alias_is_explicit() {
    let report: serde_json::Value = serde_json::from_str(include_str!(
        "../../../fixtures/ai/jev-tactic-prepared-v1.json"
    ))
    .unwrap();
    assert_eq!(report["mode"], "prepared_only_no_network");
    assert_eq!(report["requests_reserved"], 0);
    let rows = report["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 4);
    for row in rows {
        let job: AiJob = serde_json::from_value(row["job"].clone()).unwrap();
        assert_eq!(job.kind, JobKind::Tactic);
        assert_eq!(
            choice_request(&job, report["model"].as_str().unwrap()),
            row["request"]
        );
    }
    assert_eq!(rows[2]["request"], rows[3]["request"]);
    assert_ne!(
        rows[2]["rollouts"][0]["player_arc_damage"],
        rows[3]["rollouts"][0]["player_arc_damage"]
    );
}

#[test]
fn spatial_tactic_context_reaches_both_providers_and_results_stay_typed() {
    use game_core::geometry::circle_fixture;
    let mut state = State::default();
    for command in [
        Command::Draw {
            tool: Tool::CircleSimpleV1,
            points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
        },
        Command::StartTrainingDuel,
        Command::Advance { ticks: 120 },
        Command::Advance { ticks: 60 },
        Command::QueueAiVersioned {
            kind: JobKind::Tactic,
            prompt_version: SPATIAL_TACTIC_VERSION.into(),
        },
    ] {
        let actor = if matches!(
            command,
            Command::Advance { .. } | Command::QueueAiVersioned { .. }
        ) {
            Actor::System
        } else {
            Actor::Player
        };
        let events = state
            .decide(&Request {
                id: state.revision + 1,
                expected_revision: state.revision,
                actor,
                command,
            })
            .unwrap();
        for event in events {
            state.apply(&event);
        }
    }
    let job = &state.pending_ai[0];
    let choice = choice_request(job, "jev-fixture");
    assert_eq!(
        choice["state"]["observed"]["spatial"],
        serde_json::to_value(&job.observation.spatial).unwrap()
    );
    assert_eq!(
        choice["state"]["observed"]["spatial"]["player_circle"]["arcs"]
            .as_array()
            .unwrap()
            .len(),
        48
    );
    let chat = ai_worker::chat_tactic_request(job, "chat-fixture");
    let user: RivalObservation =
        serde_json::from_str(chat["messages"][1]["content"].as_str().unwrap()).unwrap();
    assert_eq!(user, job.observation);
    assert!(serde_json::to_vec(&choice).unwrap().len() < 32 * 1024);
    let choice_response = json!({"model":"jev-fixture", "answers":{"tactic":{"type":"choice", "choice":"ProbeWeakArc", "confidence":0.8,
        "probabilities":{"ProbeWeakArc":0.8,"PressureBrace":0.1,"SendChalkling":0.1}}}, "usage":{"input_tokens":100,"output_tokens":10}});
    let result = parse_response(job, choice_response).unwrap();
    assert!(result.valid_for(job));
    let chat_response = json!({"model":"chat-fixture", "choices":[{"message":{"content":"{\"tactic\":\"ProbeWeakArc\"}"}}],"usage":{"prompt_tokens":100,"completion_tokens":10}});
    let chat_result = ai_worker::parse_chat_response(job, chat_response).unwrap();
    assert_eq!(chat_result.output, result.output);
}

#[test]
fn prepared_spatial_requests_remain_exact_for_both_provider_paths() {
    for (raw, version) in [
        (
            include_str!("../../../fixtures/ai/spatial-tactic-prepared-v1.json"),
            SPATIAL_TACTIC_VERSION,
        ),
        (
            include_str!("../../../fixtures/ai/compact-spatial-tactic-prepared-v1.json"),
            COMPACT_SPATIAL_TACTIC_VERSION,
        ),
    ] {
        let prepared: serde_json::Value = serde_json::from_str(raw).unwrap();
        assert_eq!(prepared["provider_calls"], 0);
        let cases = prepared["cases"].as_array().unwrap();
        assert_eq!(cases.len(), 4);
        for case in cases {
            let job: AiJob = serde_json::from_value(case["job"].clone()).unwrap();
            assert_eq!(job.prompt_version, version);
            assert_eq!(
                serde_json::to_string(&choice_request(&job, "jev-latest")).unwrap(),
                case["choice_body"].as_str().unwrap()
            );
            assert_eq!(
                serde_json::to_string(&ai_worker::chat_tactic_request(
                    &job,
                    "local-spatial-fixture"
                ))
                .unwrap(),
                case["chat_body"].as_str().unwrap()
            );
        }
        assert_ne!(cases[2]["choice_body"], cases[3]["choice_body"]);
    }
}

#[test]
fn compact_tables_round_trip_every_spatial_value_and_keep_provider_choices_legal() {
    let prepared: serde_json::Value = serde_json::from_str(include_str!(
        "../../../fixtures/ai/spatial-tactic-prepared-v1.json"
    ))
    .unwrap();
    for case in prepared["cases"].as_array().unwrap() {
        let mut job: AiJob = serde_json::from_value(case["job"].clone()).unwrap();
        let old_chat = ai_worker::chat_tactic_request(&job, "fixture");
        let old_choice = choice_request(&job, "fixture");
        job.prompt_version = COMPACT_SPATIAL_TACTIC_VERSION.into();
        let chat = ai_worker::chat_tactic_request(&job, "fixture");
        let choice = choice_request(&job, "fixture");
        let compact: serde_json::Value =
            serde_json::from_str(chat["messages"][1]["content"].as_str().unwrap()).unwrap();
        assert_eq!(compact, choice["state"]["observed"]);
        let table = &compact["spatial"];
        assert_eq!(
            table["arc_columns"],
            json!(["index", "point_xy_m", "quality", "support", "remaining"])
        );
        assert_eq!(
            table["scout_columns"],
            json!(["id", "owner", "position_xy_m", "radius_m"])
        );
        assert_eq!(
            table["candidate_columns"],
            json!(["tactic", "from_xy_m", "to_xy_m", "target_arc"])
        );
        let arcs: Vec<(usize, game_core::Vec2, f32, f32, f32)> =
            serde_json::from_value(table["arcs"].clone()).unwrap();
        let scouts: Vec<(u64, Actor, game_core::Vec2, f32)> =
            serde_json::from_value(table["scouts"].clone()).unwrap();
        let candidates: Vec<(Tactic, game_core::Vec2, game_core::Vec2, usize)> =
            serde_json::from_value(table["candidates"].clone()).unwrap();
        let restored = SpatialTacticObservation {
            player_circle: VisibleCircle {
                center: serde_json::from_value(table["center"].clone()).unwrap(),
                radius: serde_json::from_value(table["radius"].clone()).unwrap(),
                arcs: arcs
                    .into_iter()
                    .map(|(index, point, quality, support, remaining)| VisibleArc {
                        index,
                        point,
                        quality,
                        support,
                        remaining,
                    })
                    .collect(),
            },
            scouts: scouts
                .into_iter()
                .map(|(id, owner, position, radius)| VisibleScout {
                    id,
                    owner,
                    position,
                    radius,
                })
                .collect(),
            candidates: candidates
                .into_iter()
                .map(|(tactic, from, to, target_arc)| VisibleTacticPath {
                    tactic,
                    from,
                    to,
                    target_arc,
                })
                .collect(),
        };
        assert_eq!(Some(&restored), job.observation.spatial.as_deref());
        let mut rest = compact.clone();
        rest["spatial"] = serde_json::to_value(restored).unwrap();
        let observed: RivalObservation = serde_json::from_value(rest).unwrap();
        assert_eq!(observed, job.observation);
        for (old, new) in [(&old_chat, &chat), (&old_choice, &choice)] {
            let old_bytes = serde_json::to_vec(old).unwrap().len();
            let new_bytes = serde_json::to_vec(new).unwrap().len();
            assert!(
                new_bytes * 100 < old_bytes * 75,
                "compact request must be substantially smaller: {new_bytes}/{old_bytes}"
            );
        }
        let response = json!({"model":"fixture","choices":[{"message":{"content":"{\"tactic\":\"ProbeWeakArc\"}"}}],"usage":{"prompt_tokens":100,"completion_tokens":8}});
        let result = ai_worker::parse_chat_response(&job, response).unwrap();
        assert!(result.valid_for(&job));
        assert_eq!(result.prompt_version, COMPACT_SPATIAL_TACTIC_VERSION);
    }
}

#[test]
fn training_tactics_pin_turn_and_resolution_without_changing_legacy_requests() {
    use ai_worker::{chat_tactic_request, parse_chat_response};
    let mut training = job(JobKind::Tactic);
    training.prompt_version = TRAINING_TACTIC_VERSION.into();
    training.observation.training_turn = Some(7);
    training.observation.legal_tactics = vec![Tactic::ProbeWeakArc, Tactic::PressureBrace];
    training.observation.rival_profile = RivalProfile::CounterplayV1;
    let choice = choice_request(&training, "offline");
    assert_eq!(choice["state"]["observed"]["training_turn"], 7);
    assert!(
        choice["questions"]["tactic"]["instructions"]
            .as_str()
            .unwrap()
            .contains("120 ticks")
    );
    let chat = chat_tactic_request(&training, "offline");
    assert!(chat.to_string().contains("frozen while drawing/thinking"));
    assert!(!chat.to_string().contains("more reaction time"));
    assert!(!choice.to_string().contains("more reaction time"));
    let response = json!({"model":"offline", "choices":[{"message":{"content":r#"{"tactic":"ProbeWeakArc"}"#}}], "usage":{"prompt_tokens":1,"completion_tokens":1}});
    let result = parse_chat_response(&training, response.clone()).unwrap();
    assert!(result.valid_for(&training));
    training.observation.training_turn = None;
    assert!(!result.valid_for(&training));
    assert!(parse_chat_response(&training, response).is_err());
    let legacy = job(JobKind::Tactic);
    let serialized = serde_json::to_string(&legacy).unwrap();
    assert!(!serialized.contains("training_turn"));
    assert!(
        !chat_tactic_request(&legacy, "offline")
            .to_string()
            .contains("Turn-based")
    );
}
