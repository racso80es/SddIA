use sddia_io::SddiaResponse;
use serde_json::{json, Value};

pub fn outer_error_string(data: &Value) -> String {
    match data.get("errorSummary") {
        Some(Value::String(s)) => s.clone(),
        _ => "git exited with non-zero status".to_string(),
    }
}

pub fn envelope(data: Value, git_exit: i32) -> SddiaResponse<Value> {
    let inner_success = git_exit == 0;
    let mut inner = json!({
        "success": inner_success,
        "exitCode": git_exit,
        "data": data
    });
    if !inner_success {
        inner["error"] = data
            .get("errorSummary")
            .cloned()
            .unwrap_or(json!("git exited with non-zero status"));
        let msg = outer_error_string(&data);
        return SddiaResponse {
            success: false,
            exit_code: git_exit,
            feedback: Some(msg.clone()),
            result: Some(inner),
            error: Some(msg),
        };
    }
    SddiaResponse {
        success: true,
        exit_code: 0,
        feedback: None,
        result: Some(inner),
        error: None,
    }
}

pub fn os_exit_code(git_exit: i32) -> i32 {
    if git_exit == 0 {
        0
    } else if (1..=255).contains(&git_exit) {
        git_exit
    } else {
        1
    }
}

pub fn finish_ok(data: Value, git_exit: i32) -> ! {
    let response = envelope(data, git_exit);
    let os = os_exit_code(git_exit);
    match serde_json::to_string(&response) {
        Ok(line) => {
            println!("{line}");
            std::process::exit(os);
        }
        Err(_) => std::process::exit(1),
    }
}

#[cfg(test)]
mod tests {
    use super::{envelope, os_exit_code, outer_error_string};
    use serde_json::json;

    #[test]
    fn envelope_success_preserves_inner() {
        let data = json!({"gitStdout": "", "gitStderr": "", "errorSummary": null});
        let resp = envelope(data.clone(), 0);
        assert!(resp.success);
        assert_eq!(resp.exit_code, 0);
        assert!(resp.error.is_none());
        let inner = resp.result.as_ref().unwrap();
        assert_eq!(inner["success"], json!(true));
        assert_eq!(inner["exitCode"], json!(0));
        assert_eq!(inner["data"], data);
    }

    #[test]
    fn envelope_failure_uses_error_summary_string() {
        let data = json!({
            "gitStdout": "",
            "gitStderr": "fatal: bad ref",
            "errorSummary": "fatal: bad ref"
        });
        let resp = envelope(data.clone(), 1);
        assert!(!resp.success);
        assert_eq!(resp.exit_code, 1);
        assert_eq!(resp.error.as_deref(), Some("fatal: bad ref"));
        assert_eq!(resp.feedback.as_deref(), Some("fatal: bad ref"));
        let inner = resp.result.as_ref().unwrap();
        assert_eq!(inner["success"], json!(false));
        assert_eq!(inner["error"], json!("fatal: bad ref"));
    }

    #[test]
    fn envelope_failure_null_error_summary_fallback() {
        let data = json!({"gitStdout": "", "gitStderr": "x", "errorSummary": null});
        let resp = envelope(data, 2);
        assert!(!resp.success);
        assert_eq!(resp.error.as_deref(), Some("git exited with non-zero status"));
        assert_eq!(outer_error_string(&json!({"errorSummary": null})), "git exited with non-zero status");
    }

    #[test]
    fn os_exit_code_maps_out_of_range_to_one() {
        assert_eq!(os_exit_code(0), 0);
        assert_eq!(os_exit_code(128), 128);
        assert_eq!(os_exit_code(256), 1);
        assert_eq!(os_exit_code(-1), 1);
    }
}
