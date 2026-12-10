extern crate euclid;

use chrono::Utc;
use cloudevents::{Event, EventBuilder, EventBuilderV10};
use crate::event_store::EventStore;
use euclid::*;
use serde::{Serialize, Deserialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, PartialEq, Debug)]
struct Point {
    x: f32,
    y: f32,
}

fn gen_id() -> String {
    Uuid::new_v4().to_hyphenated().to_string()
}

fn serialized_points(points: Vec<Vector2D<f32, UnknownUnit>>) -> Vec<u8> {
    let pts: Vec<Point> = points.iter().map(|v| Point{x: v.x, y: v.y,}).collect();
    bincode::serialize(&pts).unwrap()
}

fn line_drawn(ty: &str, points: Vec<Vector2D<f32, UnknownUnit>>) -> Option<Event> {
    EventBuilderV10::new()
        .id(gen_id())
        .source("rithmatist://input-event-translator")
        .ty(ty)
        .time(Utc::now())
        .data("application/octet-stream+bincode", serialized_points(points))
        .build()
        .map_or(None, |event| Some(event))
}

pub fn warding_line_drawn(points: Vec<Vector2D<f32, UnknownUnit>>) -> Option<Event> {
    line_drawn("line.drawn.warding", points)
}

pub fn forbiddance_line_drawn(points: Vec<Vector2D<f32, UnknownUnit>>) -> Option<Event> {
    line_drawn("line.drawn.forbiddance", points)
}

pub fn vigor_line_drawn(points: Vec<Vector2D<f32, UnknownUnit>>) -> Option<Event> {
    line_drawn("line.drawn.vigor", points)
}

pub fn making_line_drawn(points: Vec<Vector2D<f32, UnknownUnit>>) -> Option<Event> {
    line_drawn("line.drawn.making", points)
}

// Event Processing

#[derive(Debug)]
struct EventProcessor {
    event_store: EventStore,
    read_model:  Arc<>,
}

impl EventProcessor {
    pub fn process(&mut self) {

    }
}
