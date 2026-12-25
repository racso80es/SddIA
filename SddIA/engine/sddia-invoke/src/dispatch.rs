use crate::inputs::resolve_payload;
use crate::nft_ready::validate_nft_ready;
use crate::{print_body_stdout, print_error_stdout};
use sddia_aduana::{
    find_repo_root, invoke_capability, CapabilityKind, InvokeCapabilityRequest,
    InvokeCapabilityResult,
};

pub trait CapabilityDispatch {
    fn invoke(&self, req: &InvokeCapabilityRequest<'_>) -> Result<InvokeCapabilityResult, String>;
}

pub struct ProductiveDispatch;

impl CapabilityDispatch for ProductiveDispatch {
    fn invoke(&self, req: &InvokeCapabilityRequest<'_>) -> Result<InvokeCapabilityResult, String> {
        invoke_capability(req)
    }
}

pub fn run_cli_with<D: CapabilityDispatch>(
    dispatch: &D,
    argv: &[String],
) -> i32 {
    match run_cli_inner(dispatch, argv) {
        Ok(code) => code,
        Err(msg) => print_error_stdout(&msg, 1),
    }
}

pub fn run_cli(argv: &[String]) -> i32 {
    run_cli_with(&ProductiveDispatch, argv)
}

fn run_cli_inner<D: CapabilityDispatch>(
    dispatch: &D,
    argv: &[String],
) -> Result<i32, String> {
    crate::ports::boot_aduana_ports();
    let cli = crate::cli::parse_cli(argv)?;
    let payload = resolve_payload(&cli, argv)?;
    let repo = find_repo_root()?;
    if matches!(cli.kind, CapabilityKind::Nft) {
        validate_nft_ready(&repo, &cli.name, &payload)?;
    }
    let policies: [String; 0] = [];
    let req = InvokeCapabilityRequest {
        repo: &repo,
        kind: cli.kind,
        name: &cli.name,
        payload: &payload,
        process_name: Some("sddia-invoke"),
        process_inputs: &payload,
        requester_policies: &policies,
        workspace_path: None,
        execution_id: None,
        prefer_wasm: !cli.prefer_native,
    };
    match dispatch.invoke(&req) {
        Ok(result) => Ok(print_body_stdout(&result.body, result.exit_code)),
        Err(msg) => Ok(print_error_stdout(&msg, 1)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sddia_aduana::{CapabilityKind, InvokeCapabilityRequest, InvokeCapabilityResult};
    use serde_json::json;
    use std::sync::Mutex;

    struct RecordingDispatch {
        pub last: Mutex<Option<(CapabilityKind, String, bool)>>,
    }

    impl RecordingDispatch {
        fn new() -> Self {
            Self {
                last: Mutex::new(None),
            }
        }
    }

    impl CapabilityDispatch for RecordingDispatch {
        fn invoke(&self, req: &InvokeCapabilityRequest<'_>) -> Result<InvokeCapabilityResult, String> {
            *self.last.lock().unwrap() = Some((req.kind, req.name.to_string(), req.prefer_wasm));
            Ok(InvokeCapabilityResult {
                exit_code: 0,
                body: json!({"success": true, "exitCode": 0}),
                toll: json!({}),
            })
        }
    }

    fn argv(parts: &[&str]) -> Vec<String> {
        std::iter::once("sddia-invoke")
            .chain(parts.iter().copied())
            .map(str::to_string)
            .collect()
    }

    #[test]
    fn maps_prefer_native_to_wasm_false() {
        let d = RecordingDispatch::new();
        let a = argv(&["--tool", "x", "--prefer-native", "--inputs", "{}"]);
        let code = run_cli_with(&d, &a);
        assert_eq!(code, 0);
        let (k, name, prefer_wasm) = d.last.lock().unwrap().clone().unwrap();
        assert_eq!(k, CapabilityKind::Tool);
        assert_eq!(name, "x");
        assert!(!prefer_wasm);
    }

    #[test]
    fn nft_invalid_slug_errors_without_dispatch() {
        let d = RecordingDispatch::new();
        let a = argv(&["--nft", "INVALID", "--inputs", "{}"]);
        let code = run_cli_with(&d, &a);
        assert_eq!(code, 1);
        assert!(d.last.lock().unwrap().is_none());
    }
}