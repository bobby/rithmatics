//! Real worker/HTTP/local-history integration with fake loopback responses only.
use game_core::{ai::*, geometry::circle_fixture, simulation::*};
use serde_json::json;
use state_local::LocalAuthority;
use std::{
    fs,
    io::{Read, Write},
    net::TcpListener,
    process::Command as Process,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

#[test]
fn configured_http_provider_is_recorded_once_and_survives_audit_and_restart() {
    for chat in [true, false] {
        let root = std::env::temp_dir().join(format!(
            "rithmatics-provider-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&root).unwrap();
        let path = root.join("history.json");
        let spool = root.join("history.ai");
        let mut a = LocalAuthority::open(&path).unwrap();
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
                prompt_version: CURRENT_COUNTERPLAY_PROMPT_VERSION.into(),
            },
        ] {
            let actor = if matches!(command, Command::Draw { .. } | Command::StartTrainingDuel) {
                Actor::Player
            } else {
                Actor::System
            };
            a.command(actor, command).unwrap();
        }
        let job = a.state().pending_ai[0].clone();
        a.sync_ai(&spool).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/model", listener.local_addr().unwrap());
        listener.set_nonblocking(true).unwrap();
        let serving = thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(10);
            let (mut stream, _) = loop {
                match listener.accept() {
                    Ok(value) => break value,
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        assert!(
                            Instant::now() < deadline,
                            "worker never reached mock endpoint"
                        );
                        thread::sleep(Duration::from_millis(5));
                    }
                    Err(error) => panic!("mock accept failed: {error}"),
                }
            };
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut bytes = Vec::new();
            loop {
                let mut buffer = [0; 1024];
                let count = stream.read(&mut buffer).unwrap();
                assert!(count > 0, "incomplete request");
                bytes.extend_from_slice(&buffer[..count]);
                assert!(bytes.len() < 40000);
                if let Some(header_end) = bytes.windows(4).position(|w| w == b"\r\n\r\n") {
                    let headers = String::from_utf8_lossy(&bytes[..header_end]);
                    let length: usize = headers
                        .lines()
                        .find_map(|line| {
                            line.to_ascii_lowercase()
                                .strip_prefix("content-length:")
                                .map(|n| n.trim().parse().unwrap())
                        })
                        .unwrap();
                    if bytes.len() >= header_end + 4 + length {
                        break;
                    }
                }
            }
            let response = if chat {
                json!({"model":"fixture-model","provider_id":"spoofed-response-label","choices":[{"message":{"content":"{\"tactic\":\"PressureBrace\"}"}}],"usage":{"prompt_tokens":100,"completion_tokens":8}})
            } else {
                json!({"model":"fixture-model","provider_id":"spoofed-response-label","answers":{"tactic":{"type":"choice","choice":"PressureBrace","confidence":0.8,"probabilities":{"ProbeWeakArc":0.1,"PressureBrace":0.8,"SendChalkling":0.1}}},"usage":{"input_tokens":100,"output_tokens":8}})
            }.to_string();
            write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",response.len(),response).unwrap();
            bytes
        });
        let provider_id = if chat { "ollama-test" } else { "typesafe-test" };
        let mut worker = Process::new(env!("CARGO_BIN_EXE_ai_worker"));
        worker.env_clear().args(["--once", spool.to_str().unwrap()]);
        if chat {
            worker
                .env("RITHMATICS_TACTIC_PROVIDER", "chat")
                .env("RITHMATICS_LLM_URL", &url)
                .env("RITHMATICS_LLM_MODEL", "fixture-model")
                .env("RITHMATICS_LLM_API_KEY", "test-only-secret")
                .env("RITHMATICS_LLM_PROVIDER_ID", provider_id);
        } else {
            worker
                .env("TYPESAFE_ENDPOINT", &url)
                .env("TYPESAFE_MODEL", "fixture-model")
                .env("TYPESAFE_API_KEY", "test-only-secret")
                .env("TYPESAFE_PROVIDER_ID", provider_id);
        }
        let output = worker.output().unwrap();
        assert!(
            output.status.success(),
            "worker failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let request = serving.join().unwrap();
        let split = request.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
        assert!(!String::from_utf8_lossy(&request[split..]).contains("test-only-secret"));
        let result: ModelResult = serde_json::from_slice(
            &fs::read(spool.join(format!("{}.result.json", job.id))).unwrap(),
        )
        .unwrap();
        assert_eq!(result.provider_id.as_deref(), Some(provider_id));
        assert!(result.valid_for(&job));
        let json = serde_json::to_string(&result).unwrap();
        assert!(!json.contains("test-only-secret") && !json.contains(&url));
        a.sync_ai(&spool).unwrap();
        assert_eq!(a.state().rival.chalk, INITIAL_CHALK - 600);
        let expected = a.state().clone();
        assert!(
            a.command(Actor::System, Command::CompleteAi { result })
                .is_err()
        );
        assert_eq!(a.state(), &expected);
        assert!(worker.output().unwrap().status.success());
        let budget: serde_json::Value =
            serde_json::from_slice(&fs::read(spool.join("budget.json")).unwrap()).unwrap();
        assert_eq!(budget["calls"], 1);
        a.checkpoint().unwrap();
        a.verify_history().unwrap();
        drop(a);
        let reopened = LocalAuthority::open_existing(&path).unwrap();
        reopened.verify_history().unwrap();
        assert_eq!(reopened.state(), &expected);
        let completed = reopened
            .batches()
            .iter()
            .flat_map(|b| &b.events)
            .find_map(|event| match event {
                Event::AiCompleted { result } => Some(result),
                _ => None,
            })
            .unwrap();
        assert_eq!(completed.provider_id.as_deref(), Some(provider_id));
        drop(reopened);
        fs::remove_dir_all(root).unwrap();
    }
}
