//! Proposed memory narration, separate from accepted state and teaching-job authority.
use crate::WorkerError;
use game_core::memory::RivalMemorySummary;
use serde_json::{Value, json};

/// Counters and learning sources are supplied by Rust; the model produces prose only.
/// Transport/provider overrides remain outside this formatter. Not a native job/default.
pub fn memory_request(summary: &RivalMemorySummary, model: &str) -> Value {
    json!({"model":model,"temperature":0.3,"max_tokens":256,
        "messages":[{"role":"system","content":"You are Sera (Rival), addressing Player. I/me/my refers to Rival; you/your to Player. Use only the accepted_memory_summary. It already computes counts; do not recount events or return replacement state. Completed encounters include distinct breached losses and concessions. last_breach is the most recent breach, NOT the learning source. Only learning_event and diameter_bracing.Learned establish Player's accepted Study source; absent learning_event never establishes Sera learning. UnrestrictedLegacy is access without an observed Study reward. Source references are zero-based positions in one accepted stream, not duel numbers. recent_outcomes is a bounded selection, not all history. Sera's own learning history is unknown. Give a fresh short in-character reply; avoid unsupported causal links, abilities or promises. Return only reply."},
            {"role":"user","content":serde_json::to_string(&json!({"accepted_memory_summary":summary})).expect("serializable memory")}],
        "response_format":{"type":"json_schema","json_schema":{"name":"accepted_memory_reply_v1","strict":true,"schema":{"type":"object","properties":{"reply":{"type":"string","minLength":1,"maxLength":240}},"required":["reply"],"additionalProperties":false}}}})
}

/// Structural parsing is not a semantic truth check and commits no domain changes.
pub fn parse_memory_reply(response: &Value) -> Result<String, WorkerError> {
    let choice = response["choices"]
        .as_array()
        .and_then(|c| c.first())
        .ok_or(WorkerError::Invalid)?;
    if choice["finish_reason"] != "stop"
        || choice["message"]
            .get("refusal")
            .is_some_and(|v| !v.is_null() && v != "")
    {
        return Err(WorkerError::Invalid);
    }
    let output: Value = serde_json::from_str(
        choice["message"]["content"]
            .as_str()
            .ok_or(WorkerError::Invalid)?,
    )
    .map_err(|_| WorkerError::Invalid)?;
    let fields = output.as_object().ok_or(WorkerError::Invalid)?;
    let reply = fields
        .get("reply")
        .and_then(Value::as_str)
        .ok_or(WorkerError::Invalid)?;
    if fields.len() != 1
        || reply.trim().is_empty()
        || reply.chars().count() > 240
        || reply.chars().any(char::is_control)
    {
        return Err(WorkerError::Invalid);
    }
    Ok(reply.into())
}
