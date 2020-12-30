extern crate euclid;

use chrono::Utc;
use cloudevents::{Data, Event, EventBuilder, EventBuilderV10};
use euclid::*;
use serde_json::{Map, Number, Value};
use uuid::Uuid;

type Point = Vector2D<f32, UnknownUnit>;
struct Points(Vec<Point>);

impl std::ops::Deref for Points {
    type Target = Vec<Point>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

const X: &str = "x";
const Y: &str = "y";

impl From<Points> for Value {
    fn from(points: Points) -> Self {
        Value::Array(
            points
                .iter()
                .map(|v| {
                    let mut m = Map::with_capacity(2);
                    m.insert(X.to_string(),
                             Number::from_f64(v.x.into())
                             .map_or(Value::Null, |n| Value::Number(n)));
                    m.insert(Y.to_string(),
                             Number::from_f64(v.y.into())
                             .map_or(Value::Null, |n| Value::Number(n)));
                    Value::Object(m)
                })
                .collect()
        )
    }
}

fn gen_id() -> String {
    Uuid::new_v4().to_hyphenated().to_string()
}

pub fn warding_line_drawn(points: Vec<Point>) -> Option<Event> {
    let points = Points(points);
    EventBuilderV10::new()
        .id(gen_id())
        .source("rithmatist://input-event-translator")
        .ty("line.drawn.warding")
        .time(Utc::now())
        .data("application/json", Data::Json(points.into()))
        .build()
        .map_or(None, |event| Some(event))
}

pub fn forbiddance_line_drawn(points: Vec<Point>) -> Option<Event> {
    let points = Points(points);
    EventBuilderV10::new()
        .id(gen_id())
        .source("rithmatist://input-event-translator")
        .ty("line.drawn.forbiddance")
        .time(Utc::now())
        .data("application/json", Data::Json(points.into()))
        .build()
        .map_or(None, |event| Some(event))
}

pub fn vigor_line_drawn(points: Vec<Point>) -> Option<Event> {
    let points = Points(points);
    EventBuilderV10::new()
        .id(gen_id())
        .source("rithmatist://input-event-translator")
        .ty("line.drawn.vigor")
        .time(Utc::now())
        .data("application/json", Data::Json(points.into()))
        .build()
        .map_or(None, |event| Some(event))
}

pub fn making_line_drawn(points: Vec<Point>) -> Option<Event> {
    let points = Points(points);
    EventBuilderV10::new()
        .id(gen_id())
        .source("rithmatist://input-event-translator")
        .ty("line.drawn.making")
        .time(Utc::now())
        .data("application/json", Data::Json(points.into()))
        .build()
        .map_or(None, |event| Some(event))
}
