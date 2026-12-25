pub mod cli;
pub mod dispatch;
pub mod inputs;
pub mod nft_ready;
pub mod ports;

use serde_json::Value;

/// Emite JSON de error `capsule-json-io` en stdout y devuelve el código de salida (sin `OrchestratorEnvelope`).
pub fn print_error_stdout(msg: &str, exit_code: i32) -> i32 {
    let line = serde_json::json!({
        "success": false,
        "exitCode": exit_code,
        "error": msg,
        "feedback": msg,
    });
  if let Ok(s) = serde_json::to_string(&line) {
        println!("{s}");
    }
    exit_code
}

/// Imprime el cuerpo de cápsula (una línea JSON) y devuelve `exit_code`.
pub fn print_body_stdout(body: &Value, exit_code: i32) -> i32 {
    match serde_json::to_string(body) {
        Ok(s) => println!("{s}"),
        Err(e) => return print_error_stdout(&e.to_string(), 1),
    }
    exit_code
}

pub use cli::{parse_cli, CliRequest};
pub use dispatch::{run_cli, CapabilityDispatch};