mod dialogue_wait;
mod model_worker;

use game_core::ai::{CURRENT_REVIEWED_DIALOGUE_VERSION, JobKind};
use game_core::binding::BindingPattern;
use game_core::chalk::TrainingLoadout;
use game_core::chalkling::{ScoutMode, ScoutOrder};
use game_core::training::{self, Stage, TrainingCommand};
use game_core::{Vec2, Vec3, drawing::*, simulation::*};
use godot::classes::{INode, Node};
use godot::prelude::*;
use state_local::LocalAuthority;
use std::path::PathBuf;

struct RithmaticsExtension;

// SAFETY: Godot owns the extension lifecycle; engine objects never enter the core.
#[gdextension]
unsafe impl ExtensionLibrary for RithmaticsExtension {}

#[derive(GodotClass)]
#[class(base=Node)]
struct RithmaticsGame {
    authority: LocalAuthority,
    model_worker: model_worker::ModelWorker,
    drawing: FingerDrawing,
    ai_spool: Option<PathBuf>,
    ai_enabled: bool,
    campaign_dialogue: bool,
    rival_conversation: bool,
    ai_sync_failed: bool,
    dialogue_wait: dialogue_wait::DialogueWait,
    base: Base<Node>,
}

#[godot_api]
impl INode for RithmaticsGame {
    fn exit_tree(&mut self) {
        self.model_worker.stop();
    }
    fn init(base: Base<Node>) -> Self {
        Self {
            authority: LocalAuthority::memory(),
            model_worker: model_worker::ModelWorker::default(),
            drawing: FingerDrawing::default(),
            ai_spool: None,
            ai_enabled: false,
            campaign_dialogue: false,
            rival_conversation: false,
            ai_sync_failed: false,
            dialogue_wait: dialogue_wait::DialogueWait::default(),
            base,
        }
    }
}

#[godot_api]
impl RithmaticsGame {
    #[func]
    fn open_journal(&mut self, path: GString) -> GString {
        match LocalAuthority::open(path.to_string()) {
            Ok(mut authority) => {
                // New saves enroll through an accepted command; old histories stay unrestricted.
                if authority.batches().is_empty()
                    && let Err(error) =
                        authority.command(Actor::Player, Command::BeginApprenticeship)
                {
                    return error.to_string().as_str().into();
                }
                // A restarted client cannot claim continuity with the old tracked contact.
                if let Some(stroke) = &authority.state().pending_stroke {
                    let id = stroke.id;
                    if let Err(error) =
                        authority.command(Actor::Player, Command::CancelStroke { stroke_id: id })
                    {
                        return error.to_string().as_str().into();
                    }
                }
                if !self.ai_enabled
                    && let Some(job) = authority
                        .state()
                        .pending_ai
                        .iter()
                        .find(|j| j.kind == JobKind::Tactic)
                {
                    let job_id = job.id;
                    if let Err(error) =
                        authority.command(Actor::System, Command::ExpireAi { job_id })
                    {
                        return error.to_string().as_str().into();
                    }
                }
                self.authority = authority;
                self.ai_sync_failed = false;
                self.dialogue_wait = dialogue_wait::DialogueWait::default();
                self.ai_spool = Some(PathBuf::from(path.to_string()).with_extension("ai"));
                self.poll_ai()
            }
            Err(error) => error.to_string().as_str().into(),
        }
    }

    /// A separate save profile pins training rules without reinterpreting old duels.
    #[func]
    fn open_training_journal(&mut self, path: GString) -> GString {
        let error = self.open_journal(path);
        if !error.is_empty() {
            return error;
        }
        let error = self.enable_training();
        if !error.is_empty() {
            return error;
        }
        if self.authority.state().training.as_ref().is_some_and(|t| {
            matches!(
                t.stage,
                Stage::Preparation | Stage::PlayerTurn | Stage::RivalTurn | Stage::Resolution
            )
        }) {
            return self.dispatch(Actor::System, Command::SetPaused { paused: true });
        }
        GString::new()
    }

    #[func]
    fn enable_training(&mut self) -> GString {
        self.dispatch(Actor::Player, Command::TrainingV1(TrainingCommand::Enable))
    }

    #[func]
    fn start_model_worker(&mut self, executable: GString, config: GString) -> GString {
        let Some(spool) = &self.ai_spool else {
            return "Open a durable save before starting the model worker.".into();
        };
        match self.model_worker.start(std::path::Path::new(&executable.to_string()), std::path::Path::new(&config.to_string()), spool) {
            Ok(()) => GString::new(),
            Err(_) => "Cannot start the bundled model worker. Check the app installation or close another session.".into(),
        }
    }

    #[func]
    fn model_worker_status_json(&mut self) -> GString {
        self.model_worker.poll().to_string().as_str().into()
    }

    #[func]
    fn snapshot_json(&self) -> GString {
        serde_json::to_string(&render_view(self.authority.state()))
            .expect("finite validated state")
            .as_str()
            .into()
    }

    #[func]
    fn breach_review_json(&self) -> GString {
        if self.authority.state().phase == Phase::Dueling {
            return "{}".into();
        }
        let Some(review) = self.authority.last_breach_review() else {
            return "{}".into();
        };
        let mut value = serde_json::to_value(&review).expect("finite replay state");
        value["before"] = render_view(&review.before);
        value["after"] = render_view(&review.after);
        serde_json::to_string(&value)
            .expect("finite replay view")
            .as_str()
            .into()
    }

    #[func]
    fn observation_json(&self) -> GString {
        serde_json::to_string(&self.authority.state().rival_observation())
            .unwrap_or_default()
            .as_str()
            .into()
    }

    #[func]
    fn draw_stroke(&mut self, tool: i32, points: PackedVector2Array) -> GString {
        let Some(tool) = tool_from_id(tool) else {
            return "Unknown drawing tool".into();
        };
        self.dispatch(
            Actor::Player,
            Command::Draw {
                tool,
                points: points
                    .as_slice()
                    .iter()
                    .map(|p| Vec2::new(p.x, p.y))
                    .collect(),
            },
        )
    }

    /// New points only: the authority carries the previous endpoint between chunks.
    #[func]
    fn append_stroke(&mut self, tool: i32, points: PackedVector2Array, finish: bool) -> GString {
        let Some(tool) = tool_from_id(tool) else {
            return "Unknown drawing tool".into();
        };
        let (stroke_id, index) = self
            .authority
            .state()
            .pending_stroke
            .as_ref()
            .map_or((self.authority.state().revision + 1, 0), |s| {
                (s.id, s.next_chunk)
            });
        self.dispatch(
            Actor::Player,
            Command::StrokeChunk {
                stroke_id,
                tool,
                index,
                points: points
                    .as_slice()
                    .iter()
                    .map(|p| Vec2::new(p.x, p.y))
                    .collect(),
                finish,
            },
        )
    }

    #[func]
    fn cancel_stroke(&mut self) -> GString {
        let Some(stroke) = &self.authority.state().pending_stroke else {
            return GString::new();
        };
        let stroke_id = stroke.id;
        self.dispatch(Actor::Player, Command::CancelStroke { stroke_id })
    }

    /// Normalized, surface-local tracking data; raw camera/anchor handles never cross the boundary.
    #[func]
    fn finger_sample(
        &mut self,
        position: Vector3,
        time_us: i64,
        frame_id: i64,
        tracked: bool,
        engaged: bool,
    ) -> VarDictionary {
        let mut result = VarDictionary::new();
        if time_us < 0 || frame_id < 0 {
            return result;
        }
        let sample = FingerSample {
            position: Vec3::new(position.x, position.y, position.z),
            time_us: time_us as u64,
            frame_id: frame_id as u64,
            tracked,
            engaged,
        };
        match self.drawing.sample(sample, Surface::tabletop()) {
            DrawingUpdate::Point {
                point,
                begins_stroke,
            } => {
                result.set("point", Vector2::new(point.x, point.y));
                result.set("begins", begins_stroke);
            }
            DrawingUpdate::Lifted => {
                result.set("lifted", true);
            }
            DrawingUpdate::Interrupted => {
                result.set("lifted", true);
                result.set("cancelled", true);
            }
            DrawingUpdate::Ignored => {}
        }
        result
    }

    #[func]
    fn select_training_loadout(&mut self, index: i32) -> GString {
        let Some(loadout) = usize::try_from(index)
            .ok()
            .and_then(|index| TrainingLoadout::PRESETS.get(index))
            .copied()
        else {
            return "Unknown training chalk loadout.".into();
        };
        self.dispatch(Actor::Player, Command::SelectTrainingLoadout { loadout })
    }

    #[func]
    fn select_binding_pattern(&mut self, index: i32) -> GString {
        let pattern = match index {
            0 => None,
            1 => Some(BindingPattern::Two),
            2 => Some(BindingPattern::Four),
            3 => Some(BindingPattern::Six),
            _ => return "Unknown circle binding pattern.".into(),
        };
        self.dispatch(Actor::Player, Command::SelectBindingPatternV1 { pattern })
    }

    #[func]
    fn set_campaign_dialogue(&mut self, enabled: bool) {
        self.campaign_dialogue = enabled;
    }

    #[func]
    fn set_rival_conversation(&mut self, enabled: bool) {
        self.rival_conversation = enabled;
    }

    #[func]
    fn action(&mut self, action: GString) -> GString {
        let action = action.to_string();
        if self.authority.state().training.is_some() {
            let command = match action.as_str() {
                "begin" | "rematch" => Some(TrainingCommand::StartPreparation { seconds: 30 }),
                "practice" => Some(TrainingCommand::Practice),
                "end_turn" => Some(TrainingCommand::EndTurn),
                _ => None,
            };
            if let Some(command) = command {
                return self.dispatch(Actor::Player, Command::TrainingV1(command));
            }
        }
        match action.as_str() {
            "enroll" => self.dispatch(Actor::Player, Command::BeginApprenticeship),
            "study_breach" => {
                let Some(source) = self
                    .authority
                    .state()
                    .apprenticeship
                    .as_ref()
                    .and_then(|progress| progress.available_breach.as_ref())
                else {
                    return "Finish a breach duel before studying this technique.".into();
                };
                let encounter = source.encounter;
                self.dispatch(Actor::Player, Command::StudyBreach { encounter })
            }
            "begin" => self.dispatch(Actor::Player, Command::StartTrainingDuel),
            "rematch" => self.dispatch(Actor::Player, Command::Rematch),
            "refill" => self.dispatch(Actor::Player, Command::Refill),
            "pause" => self.dispatch(Actor::System, Command::SetPaused { paused: true }),
            "resume" => self.dispatch(Actor::System, Command::SetPaused { paused: false }),
            "concede" => self.dispatch(Actor::Player, Command::Concede),
            "scouts_attack" => self.dispatch(
                Actor::Player,
                Command::OrderScouts {
                    order: ScoutOrder::Attack,
                },
            ),
            "scouts_hold" => self.dispatch(
                Actor::Player,
                Command::OrderScouts {
                    order: ScoutOrder::Hold,
                },
            ),
            "cancel_sera" => match self.dialogue_wait.cancel(&mut self.authority) {
                Ok(()) => self.poll_ai(),
                Err(error) => error.to_string().as_str().into(),
            },
            "ask_sera" if self.rival_conversation => {
                let memory = Box::new(self.authority.rival_memory_summary());
                self.dispatch(Actor::System, Command::QueueRivalConversationV1 { memory })
            }
            "ask_sera" if self.campaign_dialogue => {
                let memory = Box::new(self.authority.rival_memory_summary());
                self.dispatch(Actor::System, Command::QueueCampaignDialogue { memory })
            }
            "ask_sera" => self.dispatch(
                Actor::System,
                Command::QueueAiVersioned {
                    kind: JobKind::Dialogue,
                    prompt_version: CURRENT_REVIEWED_DIALOGUE_VERSION.into(),
                },
            ),
            _ => "Unknown action".into(),
        }
    }

    #[func]
    fn prepare_training(&mut self, seconds: i32) -> GString {
        if !(5..=120).contains(&seconds) {
            return "Preparation must be 5..120 seconds.".into();
        }
        self.dispatch(
            Actor::Player,
            Command::TrainingV1(TrainingCommand::StartPreparation {
                seconds: seconds as u32,
            }),
        )
    }

    #[func]
    fn tool_available(&self, tool: i32) -> bool {
        tool_from_id(tool)
            .is_some_and(|tool| training::tool_available(self.authority.state(), tool))
    }

    #[func]
    fn advance(&mut self, ticks: i32) -> GString {
        if !(1..=120).contains(&ticks) {
            return "Tick batch must be 1..120".into();
        }
        self.dispatch(
            Actor::System,
            if self.authority.state().training.is_some() {
                Command::TrainingV1(TrainingCommand::Advance {
                    ticks: ticks as u32,
                })
            } else {
                Command::Advance {
                    ticks: ticks as u32,
                }
            },
        )
    }

    #[func]
    fn rival_turn(&mut self) -> GString {
        let models = self.ai_enabled && self.ai_spool.is_some();
        if models {
            let error = self.poll_ai();
            if !error.is_empty() {
                return error;
            }
        }
        match self.authority.drive_rival(models) {
            Ok(events) if !events.is_empty() => self.poll_ai(),
            Ok(_) => GString::new(),
            Err(error) => error.to_string().as_str().into(),
        }
    }

    #[func]
    fn set_ai_enabled(&mut self, enabled: bool) -> GString {
        if !enabled
            && let Some(job) = self
                .authority
                .state()
                .pending_ai
                .iter()
                .find(|j| j.kind == JobKind::Tactic)
        {
            let job_id = job.id;
            let error = self.dispatch(Actor::System, Command::ExpireAi { job_id });
            if !error.is_empty() {
                return error;
            }
        }
        self.ai_enabled = enabled;
        GString::new()
    }

    #[func]
    fn poll_ai(&mut self) -> GString {
        let Some(path) = &self.ai_spool else {
            return GString::new();
        };
        match self
            .dialogue_wait
            .sync(&mut self.authority, path, std::time::Instant::now())
        {
            Ok(_) => GString::new(),
            Err(error) => {
                self.ai_sync_failed = true;
                error.to_string().as_str().into()
            }
        }
    }

    #[func]
    fn ai_sync_failed(&self) -> bool {
        self.ai_sync_failed
    }
}

impl RithmaticsGame {
    fn dispatch(&mut self, actor: Actor, command: Command) -> GString {
        let synchronize = matches!(
            command,
            Command::QueueAi { .. }
                | Command::QueueAiVersioned { .. }
                | Command::QueueCampaignDialogue { .. }
                | Command::QueueRivalConversationV1 { .. }
                | Command::ExpireAi { .. }
                | Command::Rematch
                | Command::TrainingV1(_)
        );
        match self.authority.command(actor, command) {
            Ok(_) => {
                if synchronize {
                    let error = self.poll_ai();
                    if !error.is_empty() {
                        return format!("Command accepted, but AI transport failed: {error}")
                            .as_str()
                            .into();
                    }
                }
                GString::new()
            }
            Err(error) => error.to_string().as_str().into(),
        }
    }
}

fn tool_from_id(id: i32) -> Option<Tool> {
    Some(match id {
        0 => Tool::CircleSimpleV1,
        1 => Tool::Brace,
        2 => Tool::Repair,
        3 => Tool::RoundWave,
        4 => Tool::SawWave,
        5 => Tool::Chalkling,
        6 => Tool::Erase,
        7 => Tool::BindingTetherV1,
        _ => return None,
    })
}

fn render_view(state: &State) -> serde_json::Value {
    let mut view = serde_json::to_value(state).expect("finite validated state");
    let selected = TrainingLoadout::PRESETS
        .iter()
        .position(|loadout| Some(*loadout) == state.training_loadout)
        .unwrap_or(0);
    view["loadout_menu"] = serde_json::json!({
        "labels": TrainingLoadout::PRESETS.map(TrainingLoadout::label),
        "selected": selected,
        "can_select": state.can_select_loadout(),
        "capacity": state.training_chalk_capacity(),
    });
    view["binding_menu"] = serde_json::json!({
        "selected":state.binding_pattern.map_or(0,|p|BindingPattern::ALL.iter().position(|other|*other==p).expect("supported pattern")+1),
        "can_select":state.can_select_loadout(),
    });
    for (actor, fighter) in [("player", &state.player), ("rival", &state.rival)] {
        if let Some(defense) = &fighter.defense {
            if let Some(layout) = &defense.binding {
                view[actor]["defense"]["binding"]["guide_points"] =
                    serde_json::json!(layout.nodes(defense));
                view[actor]["defense"]["stroke_arcs"] = serde_json::json!(
                    defense
                        .stroke
                        .windows(2)
                        .map(|p| defense.arc_at((p[0] + p[1]) * 0.5))
                        .collect::<Vec<_>>()
                );
            }
            for (index, arc) in defense.arcs.iter().enumerate() {
                view[actor]["defense"]["arcs"][index]["capacity"] =
                    serde_json::json!(arc.capacity());
                view[actor]["defense"]["arcs"][index]["remaining"] =
                    serde_json::json!(arc.remaining());
            }
        }
    }
    for (index, scout) in state.chalklings.iter().enumerate() {
        view["chalklings"][index]["position"] = serde_json::json!(scout.position_at(state.tick));
        if let ScoutMode::Bound { arc, .. } = scout.mode {
            let defense = match scout.owner {
                Actor::Player => &state.player.defense,
                _ => &state.rival.defense,
            };
            if let Some(defense) = defense {
                let source = defense
                    .binding
                    .as_ref()
                    .and_then(|layout| layout.links.iter().find(|link| link.scout_id == scout.id));
                view["chalklings"][index]["anchor"] = serde_json::json!(
                    source.map_or_else(|| defense.point_on_arc(arc), |link| link.anchor)
                );
                if source.is_some() {
                    view["chalklings"][index]["source_tether"] = serde_json::json!(true);
                }
            }
        }
    }
    view
}
