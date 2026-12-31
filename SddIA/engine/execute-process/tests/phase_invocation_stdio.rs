//! Tests de resolución `phase_invocations` → stdin JSON (AUT-368).

use execute_process::core::repo::find_repo_root;
use execute_process::engine::phase_invocation_stdio::resolve_invocation_payload;
use serde_json::json;
use std::fs;
use std::io::Write;
use std::path::Path;

fn write_md(root: &Path, rel: &str, body: &str) {
    let p = root.join(rel);
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    let mut f = fs::File::create(p).unwrap();
    f.write_all(body.as_bytes()).unwrap();
}

fn seed_cumulo(root: &Path) {
    write_md(
        root,
        "SddIA/core/cumulo.paths.json",
        r#"{"directories":{"process":"SddIA/process"}}"#,
    );
}

#[test]
fn resolves_stdin_json_for_phase() {
    let td = tempfile::tempdir().unwrap();
    let root = td.path();
    seed_cumulo(root);
    write_md(
        root,
        "SddIA/process/demo-audit.md",
        r#"---
name: demo-audit
uuid: "11111111-1111-4111-8111-111111111111"
version: "1.0.0"
contract: process-contract v1.4.0
context: quality-assurance
phase_invocations:
  - phase_name: Snap
    invocations:
      - capsule: tool:sddia-audit-kit
        stdin_json:
          meta:
            schemaVersion: "2.0"
            entityKind: tool
            entityId: sddia-audit-kit
          request:
            op: snapshot
phases:
  - name: Snap
    id: snap
---
"#,
    );
    let payload = resolve_invocation_payload(
        root,
        "demo-audit",
        "Snap",
        "tool:sddia-audit-kit",
        &json!({}),
        &json!({}),
    )
    .unwrap()
    .expect("payload");
    assert_eq!(payload["request"]["op"], json!("snapshot"));
}

#[test]
fn nested_stdin_spec_resolves_persist_request() {
    let td = tempfile::tempdir().unwrap();
    let root = td.path();
    seed_cumulo(root);
    write_md(
        root,
        "SddIA/process/demo-persist.md",
        r#"---
name: demo-persist
uuid: "22222222-2222-4222-8222-222222222222"
version: "1.0.0"
contract: process-contract v1.4.0
context: quality-assurance
phase_invocations:
  - phase_name: Persist report
    invocations:
      - capsule: tool:sddia-audit-kit
        stdin_spec:
          meta:
            schemaVersion: "2.0"
            entityKind: tool
            entityId: sddia-audit-kit
          request:
            op: persist
            execution_id:
              from_process_input: execution_id
            narrative_md:
              from_process_input: narrative_md
            payload:
              from_process_input: audit_report_payload
            producer:
              agent: system-deep-audit
              execution_id:
                from_process_input: execution_id
phases:
  - name: Persist report
    id: persist
---
"#,
    );
    let inputs = json!({
        "execution_id": "e1",
        "narrative_md": "md",
        "audit_report_payload": { "schema": "x" }
    });
    let built = resolve_invocation_payload(
        root,
        "demo-persist",
        "Persist report",
        "tool:sddia-audit-kit",
        &inputs,
        &json!({}),
    )
    .unwrap()
    .expect("payload");
    assert_eq!(built["request"]["execution_id"], json!("e1"));
    assert_eq!(built["request"]["narrative_md"], json!("md"));
    assert_eq!(built["request"]["producer"]["execution_id"], json!("e1"));
    assert_eq!(built["request"]["payload"], json!({ "schema": "x" }));
}

#[test]
fn aut368_real_processes_share_as_of_from_state() {
    let root = find_repo_root().expect("repo");
    let state = json!({
        "as_of_utc": "2026-12-31T12:00:00Z",
        "workspace_path": ".SddIA/workspaces/demo/ws1"
    });
    let inputs = json!({
        "execution_id": "e1",
        "narrative_md": "stub",
        "audit_report_payload": {"schema": "stub"}
    });
    for (process, snap_phase, persist_phase) in [
        (
            "wave-zero-probe",
            "Deterministic snapshot",
            "Persist report",
        ),
        (
            "system-deep-audit",
            "Deterministic snapshot",
            "Persist report",
        ),
    ] {
        let snap = resolve_invocation_payload(
            &root,
            process,
            snap_phase,
            "tool:sddia-audit-kit",
            &inputs,
            &state,
        )
        .unwrap()
        .expect("snapshot stdin");
        assert_eq!(
            snap["request"]["as_of"],
            json!("2026-12-31T12:00:00Z"),
            "{process} snapshot"
        );
        let persist = resolve_invocation_payload(
            &root,
            process,
            persist_phase,
            "tool:sddia-audit-kit",
            &inputs,
            &state,
        )
        .unwrap()
        .expect("persist stdin");
        assert_eq!(
            persist["request"]["as_of"],
            json!("2026-12-31T12:00:00Z"),
            "{process} persist"
        );
    }
}

#[test]
fn aut368_or_workspace_file_loads_artifacts() {
    let td = tempfile::tempdir().unwrap();
    let root = td.path();
    seed_cumulo(root);
    let ws_rel = ".SddIA/workspaces/p/ws";
    let ws = root.join(ws_rel);
    fs::create_dir_all(&ws).unwrap();
    fs::write(ws.join("narrative.md"), "# narrative").unwrap();
    fs::write(
        ws.join("audit_report_payload.json"),
        r#"{"schema":"audit"}"#,
    )
    .unwrap();
    write_md(
        root,
        "SddIA/process/demo-chain.md",
        r#"---
name: demo-chain
uuid: "33333333-3333-4333-8333-333333333333"
version: "1.0.0"
contract: process-contract v1.4.0
context: quality-assurance
phase_invocations:
  - phase_name: Persist report
    invocations:
      - capsule: tool:sddia-audit-kit
        stdin_spec:
          request:
            payload:
              from_process_input: audit_report_payload
              or_workspace_file: audit_report_payload.json
            narrative_md:
              from_process_input: narrative_md
              or_workspace_file: narrative.md
phases:
  - name: Persist report
    id: persist
---
"#,
    );
    let state = json!({"workspace_path": ws_rel});
    let built = resolve_invocation_payload(
        root,
        "demo-chain",
        "Persist report",
        "tool:sddia-audit-kit",
        &json!({}),
        &state,
    )
    .unwrap()
    .expect("payload");
    assert_eq!(built["request"]["narrative_md"], json!("# narrative"));
    assert_eq!(built["request"]["payload"], json!({"schema": "audit"}));
}

#[test]
fn aut368_process_input_precedence_over_workspace_file() {
    let td = tempfile::tempdir().unwrap();
    let root = td.path();
    seed_cumulo(root);
    let ws_rel = ".SddIA/workspaces/p/ws";
    fs::create_dir_all(root.join(ws_rel)).unwrap();
    fs::write(root.join(ws_rel).join("narrative.md"), "from-disk").unwrap();
    write_md(
        root,
        "SddIA/process/demo-prec.md",
        r#"---
name: demo-prec
uuid: "44444444-4444-4444-8444-444444444444"
version: "1.0.0"
contract: process-contract v1.4.0
context: quality-assurance
phase_invocations:
  - phase_name: Persist report
    invocations:
      - capsule: tool:sddia-audit-kit
        stdin_spec:
          request:
            narrative_md:
              from_process_input: narrative_md
              or_workspace_file: narrative.md
phases:
  - name: Persist report
    id: persist
---
"#,
    );
    let built = resolve_invocation_payload(
        root,
        "demo-prec",
        "Persist report",
        "tool:sddia-audit-kit",
        &json!({"narrative_md": "from-input"}),
        &json!({"workspace_path": ws_rel}),
    )
    .unwrap()
    .expect("payload");
    assert_eq!(built["request"]["narrative_md"], json!("from-input"));
}

#[test]
fn aut368_or_workspace_file_errors() {
    let td = tempfile::tempdir().unwrap();
    let root = td.path();
    seed_cumulo(root);
    write_md(
        root,
        "SddIA/process/demo-err.md",
        r#"---
name: demo-err
uuid: "55555555-5555-4555-8555-555555555555"
version: "1.0.0"
contract: process-contract v1.4.0
context: quality-assurance
phase_invocations:
  - phase_name: Persist report
    invocations:
      - capsule: tool:sddia-audit-kit
        stdin_spec:
          request:
            narrative_md:
              from_process_input: narrative_md
              or_workspace_file: narrative.md
phases:
  - name: Persist report
    id: persist
---
"#,
    );
    let state = json!({"workspace_path": ".SddIA/workspaces/x/missing"});
    let err = resolve_invocation_payload(
        root,
        "demo-err",
        "Persist report",
        "tool:sddia-audit-kit",
        &json!({}),
        &state,
    )
    .unwrap_err();
    assert!(err.contains("PHASE2_ARTIFACT_MISSING"), "{err}");

    write_md(
        root,
        "SddIA/process/demo-bad-name.md",
        r#"---
name: demo-bad-name
uuid: "66666666-6666-4666-8666-666666666666"
version: "1.0.0"
contract: process-contract v1.4.0
context: quality-assurance
phase_invocations:
  - phase_name: Persist report
    invocations:
      - capsule: tool:sddia-audit-kit
        stdin_spec:
          request:
            narrative_md:
              from_process_input: narrative_md
              or_workspace_file: "../evil.md"
phases:
  - name: Persist report
    id: persist
---
"#,
    );
    let err2 = resolve_invocation_payload(
        root,
        "demo-bad-name",
        "Persist report",
        "tool:sddia-audit-kit",
        &json!({}),
        &json!({"workspace_path": ".SddIA/ws"}),
    )
    .unwrap_err();
    assert!(err2.contains("nombre inválido"), "{err2}");

    let ws_rel = ".SddIA/workspaces/p/ws";
    fs::create_dir_all(root.join(ws_rel)).unwrap();
    fs::write(root.join(ws_rel).join("audit_report_payload.json"), "not-json").unwrap();
    write_md(
        root,
        "SddIA/process/demo-bad-json.md",
        r#"---
name: demo-bad-json
uuid: "77777777-7777-4777-8777-777777777777"
version: "1.0.0"
contract: process-contract v1.4.0
context: quality-assurance
phase_invocations:
  - phase_name: Persist report
    invocations:
      - capsule: tool:sddia-audit-kit
        stdin_spec:
          request:
            payload:
              from_process_input: audit_report_payload
              or_workspace_file: audit_report_payload.json
phases:
  - name: Persist report
    id: persist
---
"#,
    );
    let err3 = resolve_invocation_payload(
        root,
        "demo-bad-json",
        "Persist report",
        "tool:sddia-audit-kit",
        &json!({}),
        &json!({"workspace_path": ws_rel}),
    )
    .unwrap_err();
    assert!(err3.contains("workspace JSON inválido"), "{err3}");
}
