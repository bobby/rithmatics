fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("Usage: wasm-replay-probe TRACE_JSON");
    let bytes = std::fs::read(path).expect("read trace");
    let result = wasm_replay_probe::run(&bytes).expect("valid trace");
    println!(
        "{}",
        serde_json::to_string(&result).expect("serializable replay")
    );
}
