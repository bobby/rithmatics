use crate::WorkerError;

// Intentionally no Debug implementation: configuration contains credentials.
pub(crate) struct Endpoint {
    pub provider_id: String,
    pub url: String,
    pub model: String,
    pub key: String,
}

#[derive(Clone, Copy)]
pub(crate) enum TacticSource {
    Typesafe,
    Chat,
}

#[derive(Clone, Copy)]
pub(crate) enum ReviewSource {
    Chat,
    Typesafe,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ChatProfile {
    Generic,
    ExperimentalSavant,
}

pub(crate) struct Config {
    pub chat: Option<Endpoint>,
    pub choice: Option<Endpoint>,
    pub tactics: TacticSource,
    pub review_model: Option<String>,
    pub json_prompt: bool,
    pub review: ReviewSource,
    pub chat_profile: ChatProfile,
}

impl Config {
    pub fn read(get: impl Fn(&str) -> Option<String>) -> Result<Self, WorkerError> {
        let endpoint = |url_name: &'static str,
                        model_name: &'static str,
                        key_name: &'static str,
                        provider_name: &'static str,
                        default_url: Option<&str>| {
            if [url_name, model_name, key_name, provider_name]
                .iter()
                .all(|name| get(name).is_none())
            {
                return Ok(None);
            }
            let required = |name: &'static str| {
                get(name)
                    .filter(|s| !s.trim().is_empty())
                    .ok_or(WorkerError::Missing(name))
            };
            let url = match get(url_name) {
                Some(url) if !url.trim().is_empty() => url,
                Some(_) => return Err(WorkerError::Missing(url_name)),
                None => default_url
                    .map(str::to_owned)
                    .ok_or(WorkerError::Missing(url_name))?,
            };
            let parsed = reqwest::Url::parse(&url).map_err(|_| WorkerError::Invalid)?;
            if (parsed.scheme() != "https"
                && !(parsed.scheme() == "http"
                    && matches!(parsed.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"))))
                || !parsed.username().is_empty()
                || parsed.password().is_some()
            {
                return Err(WorkerError::Invalid);
            }
            let provider_id = required(provider_name)?;
            if !game_core::ai::valid_provider_id(&provider_id) {
                return Err(WorkerError::Invalid);
            }
            Ok(Some(Endpoint {
                provider_id,
                url,
                model: required(model_name)?,
                key: required(key_name)?,
            }))
        };
        let chat = endpoint(
            "RITHMATICS_LLM_URL",
            "RITHMATICS_LLM_MODEL",
            "RITHMATICS_LLM_API_KEY",
            "RITHMATICS_LLM_PROVIDER_ID",
            None,
        )?;
        let choice = endpoint(
            "TYPESAFE_ENDPOINT",
            "TYPESAFE_MODEL",
            "TYPESAFE_API_KEY",
            "TYPESAFE_PROVIDER_ID",
            Some("https://api.typesafe.ai/v1/systemone"),
        )?;
        let tactics = match get("RITHMATICS_TACTIC_PROVIDER")
            .as_deref()
            .unwrap_or("typesafe")
        {
            "typesafe" => TacticSource::Typesafe,
            "chat" if chat.is_some() => TacticSource::Chat,
            "chat" => return Err(WorkerError::Missing("RITHMATICS_LLM_URL")),
            _ => return Err(WorkerError::Invalid),
        };
        if chat.is_none() && choice.is_none() {
            return Err(WorkerError::Missing("RITHMATICS_LLM_URL or TYPESAFE_MODEL"));
        }
        let json_prompt = match get("RITHMATICS_LLM_JSON_MODE")
            .as_deref()
            .unwrap_or("schema")
        {
            "schema" => false,
            "prompt" => true,
            _ => return Err(WorkerError::Invalid),
        };
        let review = match get("RITHMATICS_REVIEW_PROVIDER")
            .as_deref()
            .unwrap_or("chat")
        {
            "chat" => ReviewSource::Chat,
            "typesafe" if choice.is_some() => ReviewSource::Typesafe,
            "typesafe" => return Err(WorkerError::Missing("TYPESAFE_MODEL")),
            _ => return Err(WorkerError::Invalid),
        };
        let chat_profile = match get("RITHMATICS_LLM_PROFILE")
            .as_deref()
            .unwrap_or("generic")
        {
            "generic" => ChatProfile::Generic,
            "experimental-subq-v1"
                if chat.as_ref().is_some_and(|e| e.model == "subq-savant-1.4")
                    && get("TYPESAFE_ENDPOINT").is_some_and(|url| !url.trim().is_empty())
                    && choice.as_ref().is_some_and(|e| e.model == "subq-snap-1.3")
                    && matches!(review, ReviewSource::Typesafe)
                    && matches!(tactics, TacticSource::Typesafe)
                    && !json_prompt
                    && get("RITHMATICS_REVIEW_MODEL").is_none() =>
            {
                ChatProfile::ExperimentalSavant
            }
            _ => return Err(WorkerError::ProfileConfiguration),
        };
        Ok(Self {
            chat_profile,
            review,
            json_prompt,
            chat,
            choice,
            tactics,
            review_model: get("RITHMATICS_REVIEW_MODEL").filter(|model| !model.trim().is_empty()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn read(pairs: &[(&str, &str)]) -> Result<Config, WorkerError> {
        let values: BTreeMap<_, _> = pairs.iter().copied().collect();
        Config::read(|key| values.get(key).map(|v| v.to_string()))
    }

    #[test]
    fn local_chat_needs_no_typesafe_credentials() {
        let config = read(&[
            (
                "RITHMATICS_LLM_URL",
                "http://127.0.0.1:11434/v1/chat/completions",
            ),
            ("RITHMATICS_LLM_MODEL", "local-fixture"),
            ("RITHMATICS_LLM_API_KEY", "ignored-local"),
            ("RITHMATICS_LLM_PROVIDER_ID", "local-chat-test"),
            ("RITHMATICS_TACTIC_PROVIDER", "chat"),
        ])
        .unwrap();
        assert!(config.chat.is_some() && config.choice.is_none());
        assert!(matches!(config.tactics, TacticSource::Chat));
    }

    #[test]
    fn choice_only_needs_no_dialogue_configuration() {
        let config = read(&[
            ("TYPESAFE_MODEL", "choice-fixture"),
            ("TYPESAFE_PROVIDER_ID", "typesafe-test"),
            ("TYPESAFE_API_KEY", "test-key"),
        ])
        .unwrap();
        assert!(config.chat.is_none());
        assert_eq!(
            config.choice.unwrap().url,
            "https://api.typesafe.ai/v1/systemone"
        );
    }

    #[test]
    fn json_transport_mode_is_explicit_and_defaults_to_schema() {
        let pairs = [
            ("TYPESAFE_MODEL", "fixture"),
            ("TYPESAFE_PROVIDER_ID", "typesafe-test"),
            ("TYPESAFE_API_KEY", "fixture"),
        ];
        assert!(!read(&pairs).unwrap().json_prompt);
        for (mode, expected) in [
            ("schema", Some(false)),
            ("prompt", Some(true)),
            ("typo", None),
        ] {
            let mut configured = pairs.to_vec();
            configured.push(("RITHMATICS_LLM_JSON_MODE", mode));
            assert_eq!(
                read(&configured).ok().map(|config| config.json_prompt),
                expected
            );
        }
    }

    #[test]
    fn atomic_review_provider_is_explicit_and_needs_its_own_endpoint_configuration() {
        let pairs = [
            ("TYPESAFE_MODEL", "fixture"),
            ("TYPESAFE_PROVIDER_ID", "typesafe-test"),
            ("TYPESAFE_API_KEY", "fixture"),
        ];
        assert!(matches!(read(&pairs).unwrap().review, ReviewSource::Chat));
        let mut configured = pairs.to_vec();
        configured.push(("RITHMATICS_REVIEW_PROVIDER", "typesafe"));
        assert!(matches!(
            read(&configured).unwrap().review,
            ReviewSource::Typesafe
        ));
        assert!(read(&[("RITHMATICS_REVIEW_PROVIDER", "typesafe")]).is_err());
        configured.pop();
        configured.push(("RITHMATICS_REVIEW_PROVIDER", "typo"));
        assert!(read(&configured).is_err());
    }

    #[test]
    fn incomplete_or_unsafe_provider_configuration_is_rejected() {
        assert!(read(&[]).is_err());
        assert!(read(&[("RITHMATICS_TACTIC_PROVIDER", "chat")]).is_err());
        assert!(read(&[("TYPESAFE_MODEL", "missing-key")]).is_err());
        for url in [
            "http://example.com/provider",
            "https://user:password@example.com/provider",
            "not a URL",
        ] {
            assert!(
                read(&[
                    ("TYPESAFE_ENDPOINT", url),
                    ("TYPESAFE_MODEL", "test"),
                    ("TYPESAFE_PROVIDER_ID", "typesafe-test"),
                    ("TYPESAFE_API_KEY", "test")
                ])
                .is_err()
            );
        }
    }

    #[test]
    fn provider_identity_is_explicit_bounded_and_not_an_endpoint() {
        let chat = [
            (
                "RITHMATICS_LLM_URL",
                "http://127.0.0.1:11434/v1/chat/completions",
            ),
            ("RITHMATICS_LLM_MODEL", "fixture"),
            ("RITHMATICS_LLM_API_KEY", "test-only"),
            ("RITHMATICS_TACTIC_PROVIDER", "chat"),
        ];
        assert!(matches!(
            read(&chat),
            Err(WorkerError::Missing("RITHMATICS_LLM_PROVIDER_ID"))
        ));
        let mut configured = chat.to_vec();
        configured.push(("RITHMATICS_LLM_PROVIDER_ID", "ollama-local"));
        assert_eq!(
            read(&configured).unwrap().chat.unwrap().provider_id,
            "ollama-local"
        );
        for invalid in ["", "two words", "https://service.example", "label\n", "🦄"] {
            configured.last_mut().unwrap().1 = invalid;
            assert!(read(&configured).is_err());
        }
        let long = "x".repeat(65);
        configured.last_mut().unwrap().1 = &long;
        assert!(read(&configured).is_err());
        assert!(matches!(
            read(&[
                ("TYPESAFE_MODEL", "fixture"),
                ("TYPESAFE_API_KEY", "test-only")
            ]),
            Err(WorkerError::Missing("TYPESAFE_PROVIDER_ID"))
        ));
    }
}

#[cfg(test)]
mod experimental_profile_tests {
    use super::*;
    use std::collections::BTreeMap;
    #[test]
    fn profile_requires_pinned_pair_and_schema_based_choice_review_and_tactics() {
        let base = BTreeMap::from([
            ("RITHMATICS_LLM_URL", "http://127.0.0.1:9/chat"),
            ("RITHMATICS_LLM_MODEL", "subq-savant-1.4"),
            ("RITHMATICS_LLM_API_KEY", "mock"),
            ("RITHMATICS_LLM_PROVIDER_ID", "mock"),
            ("TYPESAFE_ENDPOINT", "http://127.0.0.1:9/choice"),
            ("TYPESAFE_MODEL", "subq-snap-1.3"),
            ("TYPESAFE_API_KEY", "mock"),
            ("TYPESAFE_PROVIDER_ID", "mock"),
            ("RITHMATICS_REVIEW_PROVIDER", "typesafe"),
            ("RITHMATICS_LLM_PROFILE", "experimental-subq-v1"),
        ]);
        assert!(
            Config::read(|k| base.get(k).map(|v| v.to_string()))
                .unwrap()
                .chat_profile
                == ChatProfile::ExperimentalSavant
        );
        let mut omitted_endpoint = base.clone();
        omitted_endpoint.remove("TYPESAFE_ENDPOINT");
        assert!(
            Config::read(|key| omitted_endpoint.get(key).map(|value| value.to_string())).is_err()
        );
        for (key, value) in [
            ("RITHMATICS_LLM_MODEL", "alias"),
            ("TYPESAFE_MODEL", "alias"),
            ("RITHMATICS_REVIEW_PROVIDER", "chat"),
            ("RITHMATICS_TACTIC_PROVIDER", "chat"),
            ("RITHMATICS_LLM_JSON_MODE", "prompt"),
            ("RITHMATICS_REVIEW_MODEL", "override"),
            ("RITHMATICS_LLM_PROFILE", "unknown"),
        ] {
            let mut pairs = base.clone();
            pairs.insert(key, value);
            assert!(Config::read(|k| pairs.get(k).map(|v| v.to_string())).is_err());
        }
    }
}
