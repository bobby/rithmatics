//! Trusted local replay harness, not a production plugin ABI or database adapter.
use game_core::{RULESET, SCHEMA_VERSION, simulation::*};
use serde::Deserialize;
use serde_json::{Value, json};

const MAX_BYTES: usize = 1_048_576;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Trace {
    version: u32,
    ruleset: String,
    cases: Vec<Case>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    name: String,
    commands: Vec<Input>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    actor: Actor,
    command: Command,
}

pub fn run(bytes: &[u8]) -> Result<Value, String> {
    if bytes.len() > MAX_BYTES {
        return Err("input too large".into());
    }
    let trace: Trace = serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
    if trace.version != 1
        || trace.ruleset != RULESET
        || trace.cases.is_empty()
        || trace.cases.len() > 16
        || trace
            .cases
            .iter()
            .map(|case| case.commands.len())
            .sum::<usize>()
            > 128
    {
        return Err("unsupported or oversized trace".into());
    }
    let mut cases = Vec::new();
    for case in trace.cases {
        let mut state = State::default();
        let initial = state.clone();
        let mut steps = Vec::new();
        for (index, input) in case.commands.into_iter().enumerate() {
            let request = Request {
                id: index as u64 + 1,
                expected_revision: state.revision,
                actor: input.actor,
                command: input.command,
            };
            let decision = state.decide(&request);
            let result = match decision {
                Ok(events) => {
                    for event in &events {
                        state.apply(event);
                    }
                    json!({"events":events})
                }
                Err(error) => json!({"error":error.to_string()}),
            };
            steps.push(json!({"request":request,"result":result,"state":state}));
        }
        cases.push(json!({"name":case.name,"initial":initial,"steps":steps,"final":state}));
    }
    Ok(
        json!({"probe":"native-wasm-replay-v1","schema_version":SCHEMA_VERSION,"ruleset":RULESET,"cases":cases}),
    )
}

// The Node driver is the sole caller and must return exactly the allocation's pointer/length.
// Buffer sizes are bounded; input ownership transfers to evaluate, output to release.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn allocate(len: u32) -> u32 {
    if len == 0 || len as usize > MAX_BYTES {
        return 0;
    }
    Box::into_raw(vec![0u8; len as usize].into_boxed_slice()) as *mut u8 as usize as u32
}

/// # Safety
/// ptr/len must identify an unreleased buffer returned by allocate in this instance.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn evaluate(ptr: u32, len: u32) -> u64 {
    assert!(ptr != 0 && len > 0 && len as usize <= MAX_BYTES);
    let input = unsafe {
        Box::from_raw(std::ptr::slice_from_raw_parts_mut(
            ptr as usize as *mut u8,
            len as usize,
        ))
    };
    let result = run(&input).unwrap_or_else(|error| json!({"error":error}));
    let output = serde_json::to_vec(&result)
        .expect("serializable replay")
        .into_boxed_slice();
    assert!(output.len() <= 16 * 1024 * 1024);
    let length = output.len() as u64;
    let pointer = Box::into_raw(output) as *mut u8 as usize as u32;
    (length << 32) | pointer as u64
}

/// # Safety
/// ptr/len must identify an unreleased result buffer returned by evaluate.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn release(ptr: u32, len: u32) {
    unsafe {
        drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(
            ptr as usize as *mut u8,
            len as usize,
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trace_limits_and_unknown_versions_fail_before_simulation() {
        assert!(run(&vec![b' '; MAX_BYTES + 1]).is_err());
        for value in [
            json!({"version":0,"ruleset":RULESET,"cases":[{"name":"x","commands":[]}]}),
            json!({"version":1,"ruleset":RULESET,"cases":[]}),
            json!({"version":1,"ruleset":RULESET,"cases":[{"name":"x","commands":vec![json!({"actor":"Player","command":"Refill"});129]}]}),
        ] {
            assert!(run(&serde_json::to_vec(&value).unwrap()).is_err());
        }
    }
    #[test]
    fn rejected_command_preserves_state_and_following_valid_command_runs() {
        let result = run(&serde_json::to_vec(
            &json!({"version":1,"ruleset":RULESET,"cases":[{"name":"x","commands":[
            {"actor":"Rival","command":{"RivalPlan":{"tactic":"ProbeWeakArc"}}},
            {"actor":"Player","command":"BeginApprenticeship"}]}]}),
        )
        .unwrap())
        .unwrap();
        let case = &result["cases"][0];
        assert!(case["steps"][0]["result"]["error"].is_string());
        assert_eq!(case["initial"], case["steps"][0]["state"]);
        assert!(case["final"]["apprenticeship"].is_object());
    }
}
