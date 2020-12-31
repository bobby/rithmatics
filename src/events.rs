extern crate euclid;

use chrono::Utc;
use cloudevents::{Event, EventBuilder, EventBuilderV10};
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

pub fn warding_line_drawn(points: Vec<Vector2D<f32, UnknownUnit>>) -> Option<Event> {
    EventBuilderV10::new()
        .id(gen_id())
        .source("rithmatist://input-event-translator")
        .ty("line.drawn.warding")
        .time(Utc::now())
        .data("application/octet-stream+bincode", serialized_points(points))
        .build()
        .map_or(None, |event| Some(event))
}

pub fn forbiddance_line_drawn(points: Vec<Vector2D<f32, UnknownUnit>>) -> Option<Event> {
    EventBuilderV10::new()
        .id(gen_id())
        .source("rithmatist://input-event-translator")
        .ty("line.drawn.forbiddance")
        .time(Utc::now())
        .data("application/octet-stream+bincode", serialized_points(points))
        .build()
        .map_or(None, |event| Some(event))
}

pub fn vigor_line_drawn(points: Vec<Vector2D<f32, UnknownUnit>>) -> Option<Event> {
    EventBuilderV10::new()
        .id(gen_id())
        .source("rithmatist://input-event-translator")
        .ty("line.drawn.vigor")
        .time(Utc::now())
        .data("application/octet-stream+bincode", serialized_points(points))
        .build()
        .map_or(None, |event| Some(event))
}

pub fn making_line_drawn(points: Vec<Vector2D<f32, UnknownUnit>>) -> Option<Event> {
    EventBuilderV10::new()
        .id(gen_id())
        .source("rithmatist://input-event-translator")
        .ty("line.drawn.making")
        .time(Utc::now())
        .data("application/octet-stream+bincode", serialized_points(points))
        .build()
        .map_or(None, |event| Some(event))
}
