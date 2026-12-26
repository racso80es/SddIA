use lancedb_memory_adapter::{emit_v2_json, run};
use sddia_io::read_stdin_json;
use std::process;

fn main() {
    let doc = read_stdin_json();
    match run(&doc) {
        Ok(result) => {
            let mut body = emit_v2_json(true, "ok", Some(result), None);
            body["exitCode"] = serde_json::json!(0);
            println!("{body}");
            process::exit(0);
        }
        Err(msg) => {
            let mut body = emit_v2_json(false, "lancedb-memory-adapter-failed", None, Some(&msg));
            body["exitCode"] = serde_json::json!(1);
            println!("{body}");
            process::exit(1);
        }
    }
}