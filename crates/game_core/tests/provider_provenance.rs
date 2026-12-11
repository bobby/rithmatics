use game_core::ai::{AiJob, ModelResult};

#[test]
fn legacy_live_results_remain_unattributed_and_new_labels_are_validated() {
    let corpus: serde_json::Value =
        serde_json::from_str(include_str!("../../../fixtures/ai/bonsai25-review-v4.json")).unwrap();
    for case in corpus["cases"].as_array().unwrap() {
        let original = &case["result"];
        let mut result: ModelResult = serde_json::from_value(original.clone()).unwrap();
        let job: AiJob = serde_json::from_value(case["job"].clone()).unwrap();
        assert_eq!(result.provider_id, None);
        assert_eq!(serde_json::to_value(&result).unwrap(), *original);
        assert!(result.valid_for(&job));
        result.provider_id = Some("prism-local".into());
        assert!(result.valid_for(&job));
        for invalid in [
            String::new(),
            "https://service.example".into(),
            "label\n".into(),
            "x".repeat(65),
        ] {
            result.provider_id = Some(invalid);
            assert!(!result.valid_for(&job));
        }
    }
}
