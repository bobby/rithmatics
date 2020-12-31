use crate::event_store::EventStore;
use crate::events::{warding_line_drawn, forbiddance_line_drawn, vigor_line_drawn, making_line_drawn};
use std::sync::Arc;
use gdnative::api::InputEventMouseMotion;
use gdnative::prelude::*;
use rust_fsm::*;

state_machine! {
    derive(Debug)
    Line(NotDrawing)

    NotDrawing(StartWarding)        => Warding,
    Warding(StartDrawing)           => DrawingWarding,
    DrawingWarding(StopDrawing)     => NotDrawing [WardingLine],
    Warding(StartForbiddance)       => Forbiddance,
    Warding(StartVigor)             => Vigor,
    Warding(StartMaking)            => Making,

    NotDrawing(StartForbiddance)    => Forbiddance,
    Forbiddance(StartDrawing)       => DrawingForbiddance,
    DrawingForbiddance(StopDrawing) => NotDrawing [ForbiddanceLine],
    Forbiddance(StartWarding)       => Warding,
    Forbiddance(StartVigor)         => Vigor,
    Forbiddance(StartMaking)        => Making,

    NotDrawing(StartVigor)          => Vigor,
    Vigor(StartDrawing)             => DrawingVigor,
    DrawingVigor(StopDrawing)       => NotDrawing [VigorLine],
    Vigor(StartWarding)             => Warding,
    Vigor(StartForbiddance)         => Forbiddance,
    Vigor(StartMaking)              => Making,

    NotDrawing(StartMaking)         => Making,
    Making(StartDrawing)            => DrawingMaking,
    DrawingMaking(StopDrawing)      => Making,
    Making(ExitDrawing)             => NotDrawing [MakingLine],
    Making(StartWarding)            => Warding,
    Making(StartForbiddance)        => Forbiddance,
    Making(StartVigor)              => Vigor,
}

pub struct InputEventTranslator {
    event_store:   Arc<EventStore>,
    state_machine: StateMachine<Line>,
    points:        Vec<Vector2>,
}

impl InputEventTranslator {
    pub fn new(event_store: Arc<EventStore>) -> Self {
        InputEventTranslator {
            event_store,
            state_machine: StateMachine::new(),
            points: Vec::new(),
        }
    }

    pub fn translate(&mut self, input_event: Ref<InputEvent, Shared>) {
        let machine = &mut self.state_machine;

        let event = unsafe {
            input_event.assume_safe()
        };

        let signal =
            if event.is_action_released("warding") {
                Some(LineInput::StartWarding)
            } else if event.is_action_released("forbiddance") {
                Some(LineInput::StartForbiddance)
            } else if event.is_action_released("vigor") {
                Some(LineInput::StartVigor)
            } else if event.is_action_released("making") {
                Some(LineInput::StartMaking)
            } else if event.is_action_pressed("drawing", false) {
                Some(LineInput::StartDrawing)
            } else if event.is_action_released("drawing") {
                Some(LineInput::StopDrawing)
            } else if event.is_action_released("exit_drawing") {
                Some(LineInput::ExitDrawing)
            } else {
                None
            };

        match machine.state() {
            LineState::DrawingWarding |
            LineState::DrawingForbiddance |
            LineState::DrawingVigor |
            LineState::DrawingMaking => {
                if let Some(mouse_event) = event.cast::<InputEventMouseMotion>() {
                    godot_print!("mouse motion event: {:?}", mouse_event.as_text().to_string());
                    godot_print!("point count {:?}", self.points.len());
                    self.points.push(mouse_event.position().clone());
                }
            },
            _ => (),
        }

        if let Some(signal) = signal {
            if let Some(output) = machine.consume(&signal).ok() {
                if let Some(mut event) = match output {
                    Some(LineOutput::WardingLine)     => warding_line_drawn(self.points.drain(..).collect()),
                    Some(LineOutput::ForbiddanceLine) => forbiddance_line_drawn(self.points.drain(..).collect()),
                    Some(LineOutput::VigorLine)       => vigor_line_drawn(self.points.drain(..).collect()),
                    Some(LineOutput::MakingLine)      => making_line_drawn(self.points.drain(..).collect()),
                    None => None,
                } {
                    match self.event_store.publish("rithmatics", &mut event) {
                        Ok(id) => godot_print!("event added: {:?}", id),
                        Err(e) => godot_print!("event error: {:?}", e),
                    }
                }
            }

            // TODO: temporary!
            godot_print!("new state {:?}", machine.state());
            godot_print!("input event: {:?}", event.as_text().to_string());
        }
    }
}
