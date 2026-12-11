//! Client-session wall-clock policy, deliberately outside deterministic combat rules.
use game_core::{
    ai::JobKind,
    simulation::{Actor, Command},
};
use state_local::{LocalAuthority, StoreError};
use std::{
    path::Path,
    time::{Duration, Instant},
};

const DIALOGUE_WAIT: Duration = Duration::from_secs(120);

#[derive(Default)]
pub(super) struct DialogueWait {
    started: Option<Instant>,
}

fn has_dialogue(authority: &LocalAuthority) -> bool {
    authority
        .state()
        .pending_ai
        .iter()
        .any(|job| matches!(job.kind, JobKind::Dialogue | JobKind::DialogueReview))
}

impl DialogueWait {
    pub(super) fn cancel(&mut self, authority: &mut LocalAuthority) -> Result<(), StoreError> {
        let jobs: Vec<_> = authority
            .state()
            .pending_ai
            .iter()
            .filter(|job| matches!(job.kind, JobKind::Dialogue | JobKind::DialogueReview))
            .map(|job| job.id)
            .collect();
        for job_id in jobs {
            authority.command(Actor::System, Command::ExpireAi { job_id })?;
        }
        self.started = None;
        Ok(())
    }

    pub(super) fn sync(
        &mut self,
        authority: &mut LocalAuthority,
        spool: &Path,
        now: Instant,
    ) -> Result<(), StoreError> {
        if has_dialogue(authority) {
            let started = *self.started.get_or_insert(now);
            if now.saturating_duration_since(started) >= DIALOGUE_WAIT {
                // Expire before consuming a ready late result. No hidden draft is displayed.
                self.cancel(authority)?;
            }
        } else {
            self.started = None;
        }
        authority.sync_ai(spool)?;
        // A review/revision created by sync retains the original chain deadline.
        if !has_dialogue(authority) {
            self.started = None;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use game_core::ai::*;
    use std::fs;

    fn queue(authority: &mut LocalAuthority) -> AiJob {
        authority
            .command(
                Actor::System,
                Command::QueueAiVersioned {
                    kind: JobKind::Dialogue,
                    prompt_version: CURRENT_REVIEWED_DIALOGUE_VERSION.into(),
                },
            )
            .unwrap();
        authority
            .state()
            .pending_ai
            .iter()
            .find(|j| j.kind == JobKind::Dialogue)
            .unwrap()
            .clone()
    }

    fn result(job: &AiJob, output: ModelOutput) -> ModelResult {
        ModelResult {
            provider_id: None,
            job_id: job.id,
            context_revision: job.observation.revision,
            prompt_version: job.prompt_version.clone(),
            model: "recorded-outage-fixture".into(),
            review_judgments: None,
            response_hash: "a".repeat(64),
            input_tokens: 1,
            output_tokens: 1,
            output,
        }
    }

    fn draft(job: &AiJob) -> ModelResult {
        let context = job.observation.dialogue_context.as_ref().unwrap();
        result(
            job,
            ModelOutput::DialogueDraft {
                observation: context.facts[0].clone(),
                lesson: context.lessons[0].id,
                text: "Draw a patient freehand circle.".into(),
            },
        )
    }

    fn deliver(spool: &Path, result: &ModelResult) {
        fs::write(
            spool.join(format!("{}.result.json", result.job_id)),
            serde_json::to_vec(result).unwrap(),
        )
        .unwrap();
    }

    #[test]
    fn absent_worker_expires_once_before_late_answer_and_survives_restart() {
        let directory = std::env::temp_dir().join(format!(
            "rithmatics-dialogue-deadline-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).unwrap();
        let path = directory.join("history.json");
        let spool = directory.join("spool");
        let mut authority = LocalAuthority::open(&path).unwrap();
        let job = queue(&mut authority);
        let mut wait = DialogueWait::default();
        let now = Instant::now();
        wait.sync(&mut authority, &spool, now).unwrap();
        wait.sync(
            &mut authority,
            &spool,
            now + DIALOGUE_WAIT - Duration::from_micros(1),
        )
        .unwrap();
        assert_eq!(authority.state().pending_ai[0].id, job.id);
        deliver(&spool, &draft(&job));
        wait.sync(&mut authority, &spool, now + DIALOGUE_WAIT)
            .unwrap();
        assert!(authority.state().pending_ai.is_empty());
        assert!(authority.state().dialogue.contains("unavailable"));
        assert!(authority.state().dialogue_source.is_none());
        assert!(spool.join(format!("{}.cancelled.json", job.id)).exists());
        assert!(!spool.join(format!("{}.request.json", job.id)).exists());
        let expected = authority.state().clone();
        wait.sync(&mut authority, &spool, now + DIALOGUE_WAIT * 2)
            .unwrap();
        assert_eq!(authority.state(), &expected);
        authority.verify_history().unwrap();
        authority.checkpoint().unwrap();
        drop(authority);
        let mut authority = LocalAuthority::open_existing(&path).unwrap();
        assert_eq!(authority.state(), &expected);
        authority.verify_history().unwrap();
        let retry = queue(&mut authority);
        assert_ne!(retry.id, job.id);
        wait.sync(&mut authority, &spool, now + DIALOGUE_WAIT * 2)
            .unwrap();
        assert_eq!(authority.state().pending_ai[0].id, retry.id);
        drop(authority);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn generation_review_and_revision_share_one_deadline() {
        let spool =
            std::env::temp_dir().join(format!("rithmatics-dialogue-chain-{}", std::process::id()));
        let _ = fs::remove_dir_all(&spool);
        let mut authority = LocalAuthority::memory();
        let job = queue(&mut authority);
        let mut wait = DialogueWait::default();
        let now = Instant::now();
        wait.sync(&mut authority, &spool, now).unwrap();
        deliver(&spool, &draft(&job));
        wait.sync(&mut authority, &spool, now + Duration::from_secs(60))
            .unwrap();
        let review = authority.state().pending_ai[0].clone();
        assert_eq!(review.kind, JobKind::DialogueReview);
        deliver(
            &spool,
            &result(
                &review,
                ModelOutput::DialogueAssessment {
                    verdict: ReviewVerdict::UnsupportedRule,
                    claim: review.proposal.as_ref().unwrap().text.clone(),
                    assessment: "Recorded rejection.".into(),
                },
            ),
        );
        wait.sync(&mut authority, &spool, now + Duration::from_secs(90))
            .unwrap();
        assert_eq!(authority.state().pending_ai[0].kind, JobKind::Dialogue);
        assert!(authority.state().pending_ai[0].revision.is_some());
        wait.sync(&mut authority, &spool, now + DIALOGUE_WAIT)
            .unwrap();
        assert!(authority.state().pending_ai.is_empty());
        assert!(authority.state().dialogue_source.is_none());
        authority.verify_history().unwrap();
        fs::remove_dir_all(spool).unwrap();
    }

    #[test]
    fn explicit_cancel_is_idempotent_and_does_not_retire_tactics() {
        use game_core::{geometry::circle_fixture, simulation::*};
        let mut authority = LocalAuthority::memory();
        authority
            .command(
                Actor::Player,
                Command::Draw {
                    tool: Tool::Circle,
                    points: circle_fixture(PLAYER_CENTER, 0.32, 0.0),
                },
            )
            .unwrap();
        authority
            .command(Actor::Player, Command::StartDuel)
            .unwrap();
        authority.drive_rival(true).unwrap();
        let tactic = authority
            .state()
            .pending_ai
            .iter()
            .find(|j| j.kind == JobKind::Tactic)
            .unwrap()
            .clone();
        queue(&mut authority);
        let mut wait = DialogueWait::default();
        wait.cancel(&mut authority).unwrap();
        assert_eq!(authority.state().pending_ai, vec![tactic]);
        let expected = authority.state().clone();
        wait.cancel(&mut authority).unwrap();
        assert_eq!(authority.state(), &expected);
        authority.verify_history().unwrap();
    }
}
