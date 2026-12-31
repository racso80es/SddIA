//! AUT-375 — integración forja factory (Vía A, excluido walkdir_rs P7).

use execute_process::core::resolver::{resolve_event_contract, resolve_process_path};

mod common;
use execute_process::forges::common::{canon_json_sorted, resolve_lifecycle_operation};
use execute_process::forges::factory::*;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

fn forge_lab_scope() -> common::BackendGuard {
    common::parallel_mock_scope()
}

fn fixture_cumulo(repo: &Path, domain_roots: &[&str]) {
    let core = repo.join("SddIA/core");
    fs::create_dir_all(&core).unwrap();
    let roots_json: Value = domain_roots.iter().map(|s| json!(s)).collect();
    let cfg = json!({
        "version": "1.6.0",
        "directories": {
            "process": "SddIA/process",
            "process_domain_roots": roots_json
        }
    });
    fs::write(
        core.join("cumulo.paths.json"),
        serde_json::to_string_pretty(&cfg).unwrap(),
    )
    .unwrap();
}

fn write_index(path: &Path) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(
        path,
        "| Name | UUID | Versión | Context | Aliases | Descripción |\n|------|------|---------|---------|---------|-------------|\n",
    )
    .unwrap();
}

fn write_minimal_process(dir: &Path, name: &str) {
    fs::create_dir_all(dir).unwrap();
    fs::write(
        dir.join(format!("{name}.md")),
        format!(
            "---\nname: \"{name}\"\nuuid: \"00000000-0000-4000-8000-000000000099\"\nversion: \"1.0.0\"\nphases: []\n---\n# {name}\n"
        ),
    )
    .unwrap();
}

#[test]
fn tool_forge_hash_signature_deterministic_with_lab_sha256() {
    let _scope = forge_lab_scope();
    std::env::set_var("SDDIA_FORGE_LAB_SHA256", "abc123deadbeef");
    std::env::set_var("SDDIA_FORGE_LAB_UUID", "11111111-1111-4111-8111-111111111111");
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        fs::create_dir_all(repo.join(".SddIA/tools")).unwrap();
        fs::write(
            repo.join(".SddIA/tools/index.md"),
            "| Archivo fuente | uuid | name | version | contract | context | Capabilities |\n|----------------|------|------|---------|------------|---------|--------------|\n",
    )
    .unwrap();

    let inputs = json!({
        "entity_class": "tool",
        "tool_name": "forge-parity-lab",
        "scope": "local",
        "execution_logic": "lab",
        "lifecycle_operation": "create",
    });
    let out = run_tool_forge(repo, &inputs).expect("forge");
    assert_eq!(
        out.get("handoff_hash_signature_new"),
        Some(&json!("sha256:abc123deadbeef"))
    );
    let body = fs::read_to_string(repo.join(".SddIA/tools/forge-parity-lab.md")).unwrap();
    assert!(body.contains("sha256:abc123deadbeef"));
    std::env::remove_var("SDDIA_FORGE_LAB_SHA256");
    std::env::remove_var("SDDIA_FORGE_LAB_UUID");
}

#[test]
fn update_existing_tool_without_patch_is_error() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/tools")).unwrap();
        let md = repo.join("SddIA/tools/keep-me.md");
        fs::write(
            &md,
            r#"---
uuid: "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee"
name: "keep-me"
version: "1.0.0"
hash_signature: "sha256:abc"
---
body
"#,
    )
    .unwrap();
    let err = run_tool_forge(
        repo,
        &json!({
            "tool_name": "keep-me",
            "lifecycle_operation": "update",
        }),
    )
    .expect_err("update sin parche");
    assert!(err.contains("sin parche reconocido"));
    let body = fs::read_to_string(&md).unwrap();
    assert!(body.contains("eeeeeeeeeeee"));
}

#[test]
fn update_existing_skill_without_patch_is_error() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/skills")).unwrap();
        let md = repo.join("SddIA/skills/keep-skill.md");
        fs::write(
            &md,
            r#"---
uuid: "bbbbbbbb-cccc-4ddd-8eee-ffffffffffff"
name: "keep-skill"
version: "1.0.0"
hash_signature: "sha256:def"
---
body
"#,
    )
    .unwrap();
    let err = run_skill_forge(
        repo,
        &json!({
            "skill_name": "keep-skill",
            "lifecycle_operation": "update",
        }),
    )
    .expect_err("update sin parche");
    assert!(err.contains("sin parche reconocido"));
    let body = fs::read_to_string(&md).unwrap();
    assert!(body.contains("ffffffffffff"));
}

#[test]
fn tool_forge_canon_matches_python_shape() {
    let canon = json!({"tool_name": "x", "tool_context": "ecosystem-evolution", "scope": "local"});
    assert_eq!(
        canon_json_sorted(&canon),
        r#"{"scope":"local","tool_context":"ecosystem-evolution","tool_name":"x"}"#
    );
}

#[test]
fn process_forge_update_with_phases_adds_requires_capability_preserves_inputs() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        fixture_cumulo(repo, &[]);
        let process_dir = repo.join("SddIA/process");
        fs::create_dir_all(&process_dir).unwrap();
        fs::write(
            repo.join("SddIA/process/index.md"),
            "| Name | UUID | Versión | Context | Aliases | Descripción |\n|------|------|---------|---------|---------|-------------|\n| di-patch-lab | aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee | 1.0.0 | ecosystem-evolution | — | lab |\n",
    )
    .unwrap();
    let md = process_dir.join("di-patch-lab.md");
    fs::write(
        &md,
            r#"---
uuid: "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee"
name: "di-patch-lab"
version: "1.0.0"
contract: "process-contract v1.4.0"
context: "ecosystem-evolution"
hash_signature: sha256:deadbeef
inputs:
  - "foo": "bar"
outputs:
  - "baz": "qux"
phases:
  - name: "Forja"
    intent: "escribir"
    delegates_to:
      - "skill:filesystem-manager"
  - name: "Indexación"
    intent: "índice"
    delegates_to:
      - "skill:filesystem-manager"
      - "agent:cumulo"
phase_invocations:
  - phase_name: "Forja"
    invocations: []
---

# di-patch-lab

cuerpo preservado
"#,
    )
    .unwrap();

    let phases = json!([
        {
            "name": "Forja",
                "intent": "escribir",
                "requires_capability": [{
                    "id": "fs:persist",
                "contract": "fs.persist",
                "version": ">=1.0.0"
            }],
                "delegates_to": ["action:crypto-broker"]
            },
            {
                "name": "Indexación",
            "intent": "índice",
            "requires_capability": [{
                "id": "fs:persist",
                "contract": "fs.persist",
                "version": ">=1.0.0"
            }],
            "delegates_to": ["agent:cumulo"]
        }
    ]);
    let inputs = json!({
        "process_name": "di-patch-lab",
        "lifecycle_operation": "update",
        "process_phases": phases,
        "process_version": "1.0.1",
    });
    let out = run_process_forge(repo, &inputs).expect("update forge");
    assert_eq!(out["handoff_version"], json!("1.0.1"));
    assert_eq!(
        out["handoff_entity_uuid"],
        json!("aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee")
    );
    assert!(out["handoff_hash_signature_new"]
        .as_str()
        .unwrap_or("")
        .starts_with("sha256:"));
    assert_eq!(out["resolved_process_root"], json!("SddIA/process"));
    assert_eq!(out["process_jurisdiction_applied"], json!("core"));

    let body = fs::read_to_string(&md).unwrap();
    assert!(body.contains("requires_capability"));
    assert!(body.contains("fs:persist"));
    assert!(body.contains("cuerpo preservado"));
    assert!(body.contains("phase_invocations"));
    assert!(body.contains("inputs:"));
    assert!(body.contains("outputs:"));
    assert!(body.contains("foo"));
        assert!(!body.contains("skill:filesystem-manager"));
        assert!(body.contains("1.0.1"));

        let idx = fs::read_to_string(repo.join("SddIA/process/index.md")).unwrap();
        assert!(idx.contains("| di-patch-lab |") && idx.contains("1.0.1"));
    }

    #[test]
    fn process_forge_update_without_phases_remains_hash_only() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        fixture_cumulo(repo, &[]);
        let process_dir = repo.join("SddIA/process");
        fs::create_dir_all(&process_dir).unwrap();
        let md = process_dir.join("hash-only-lab.md");
        fs::write(
            &md,
            r#"---
uuid: "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb"
name: "hash-only-lab"
version: "2.0.0"
contract: "process-contract v1.4.0"
context: "ecosystem-evolution"
hash_signature: sha256:1111111111111111111111111111111111111111111111111111111111111111
phases:
  - name: "A"
intent: "x"
delegates_to:
  - "agent:cumulo"
---

# hash-only-lab
"#,
    )
    .unwrap();
    let before = fs::read_to_string(&md).unwrap();
    let err_empty = run_process_forge(
        repo,
        &json!({
            "process_name": "hash-only-lab",
            "lifecycle_operation": "update",
        }),
    )
    .unwrap_err();
    assert!(err_empty.contains("sin campo de mutación reconocido"), "{err_empty}");

    let out = run_process_forge(
        repo,
        &json!({
            "process_name": "hash-only-lab",
            "lifecycle_operation": "update",
            "hash_refresh_only": true,
        }),
    )
    .expect("hash-only");
    assert_eq!(out["handoff_version"], json!("2.0.0"));
    let after = fs::read_to_string(&md).unwrap();
    assert!(after.contains("name: \"hash-only-lab\"") || after.contains("name: hash-only-lab"));
    assert!(after.contains("intent: \"x\"") || after.contains("intent: x"));
    // version unchanged
    assert!(after.contains("2.0.0"));
    assert_ne!(before, after); // hash_signature refreshed
}

#[test]
fn process_forge_body_replacement_seals_phases_hash_not_artifact_hash() {
    use execute_process::forges::common::parse_frontmatter;
    use execute_process::forges::common::sha256_phases_integrity;
    use sha2::{Digest, Sha256};

    fn artifact_hash_without_signature_line(raw: &str) -> String {
        let stripped = raw
            .lines()
            .filter(|l| !l.trim_start().starts_with("hash_signature:"))
            .collect::<Vec<_>>()
            .join("\n");
        format!("sha256:{:x}", Sha256::digest(stripped.as_bytes()))
    }

        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        fixture_cumulo(repo, &[]);
        let process_dir = repo.join("SddIA/process");
        fs::create_dir_all(&process_dir).unwrap();
        let md = process_dir.join("body-repl-lab.md");
        fs::write(
            &md,
            r#"---
uuid: "cccccccc-cccc-4ccc-8ccc-cccccccccccc"
name: "body-repl-lab"
version: "1.0.0"
contract: "process-contract v1.4.0"
context: "ecosystem-evolution"
hash_signature: "sha256:old"
phases:
  - name: "Fase"
intent: "intent original"
delegates_to:
  - "agent:tekton"
---

# body-repl-lab

NOTA_BACKFILL
"#,
    )
    .unwrap();

    let out = run_process_forge(
        repo,
        &json!({
            "process_name": "body-repl-lab",
            "lifecycle_operation": "update",
            "markdown_body_replacements": [{
                "from": "NOTA_BACKFILL",
                "to": "backfill-manifest.json documentado en cuerpo."
            }]
        }),
    )
    .expect("forge");

    let text = fs::read_to_string(&md).unwrap();
    assert!(text.contains("backfill-manifest.json documentado en cuerpo."));
    let fm = parse_frontmatter(&md).expect("fm");
    let phases = fm.get("phases").expect("phases");
    let expected = sha256_phases_integrity(phases);
    let stored = fm.get("hash_signature").and_then(|v| v.as_str()).unwrap();
    assert_eq!(stored, expected.as_str());
    assert_eq!(out["handoff_hash_signature_new"].as_str().unwrap(), expected);
    let artifact_hash = artifact_hash_without_signature_line(&text);
    assert_ne!(stored, artifact_hash.as_str());
}

#[test]
fn ac_juris_domain_flag_writes_domain_root() {
    let _scope = forge_lab_scope();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let domain = "SddIA/library/codexes/codex-software-engineering/process";
        fixture_cumulo(repo, &[domain]);
        write_index(&repo.join("SddIA/process/index.md"));
        write_index(&repo.join(domain).join("index.md"));
        std::env::set_var("SDDIA_FORGE_LAB_UUID", "cccccccc-cccc-4ccc-8ccc-cccccccccccc");
        std::env::set_var("SDDIA_FORGE_LAB_SHA256", "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd");

        let out = run_process_forge(
            repo,
            &json!({
                "process_name": "lab-domain-juris",
            "process_jurisdiction": "domain",
            "process_description": "alta domain",
            "lifecycle_operation": "create",
        }),
    )
    .expect("domain forge");

    assert_eq!(out["process_jurisdiction_applied"], json!("domain"));
    assert_eq!(out["resolved_process_root"], json!(domain));
    assert!(repo.join(domain).join("lab-domain-juris.md").is_file());
    assert!(!repo.join("SddIA/process/lab-domain-juris.md").exists());
    let core_idx = fs::read_to_string(repo.join("SddIA/process/index.md")).unwrap();
    assert!(!core_idx.contains("lab-domain-juris"));
    let dom_idx = fs::read_to_string(repo.join(domain).join("index.md")).unwrap();
    assert!(dom_idx.contains("lab-domain-juris"));
    // AC-RESOLVE-COMPAT: post-alta domain
    let resolved = resolve_process_path(repo, "lab-domain-juris").unwrap();
    assert!(resolved.ends_with("lab-domain-juris.md"));
    assert!(resolved.to_string_lossy().contains("codex-software-engineering"));

    std::env::remove_var("SDDIA_FORGE_LAB_UUID");
    std::env::remove_var("SDDIA_FORGE_LAB_SHA256");
}

#[test]
fn ac_juris_default_non_membership_writes_core() {
    let _scope = forge_lab_scope();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let domain = "SddIA/library/codexes/codex-software-engineering/process";
        fixture_cumulo(repo, &[domain]);
        write_index(&repo.join("SddIA/process/index.md"));
        fs::create_dir_all(repo.join(domain)).unwrap();
        std::env::set_var("SDDIA_FORGE_LAB_UUID", "dddddddd-dddd-4ddd-8ddd-dddddddddddd");
        std::env::set_var("SDDIA_FORGE_LAB_SHA256", "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee");

        let out = run_process_forge(
            repo,
            &json!({
                "process_name": "lab-core-default",
            "process_description": "alta core",
            "lifecycle_operation": "create",
        }),
    )
    .expect("core forge");

    assert_eq!(out["process_jurisdiction_applied"], json!("core"));
    assert_eq!(out["resolved_process_root"], json!("SddIA/process"));
    assert!(repo.join("SddIA/process/lab-core-default.md").is_file());
    assert!(!repo.join(domain).join("lab-core-default.md").exists());

    std::env::remove_var("SDDIA_FORGE_LAB_UUID");
    std::env::remove_var("SDDIA_FORGE_LAB_SHA256");
}

#[test]
fn ac_uniq_packing_name_blocks_core_create() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let domain = "SddIA/library/codexes/codex-software-engineering/process";
        fixture_cumulo(repo, &[domain]);
        write_minimal_process(&repo.join(domain), "feature");
        write_index(&repo.join("SddIA/process/index.md"));

        let err = run_process_forge(
            repo,
            &json!({
                "process_name": "feature",
            "process_jurisdiction": "core",
            "lifecycle_operation": "create",
        }),
    )
    .expect_err("must abort L-UNIQ-MULTI");
    assert!(err.contains("L-UNIQ-MULTI"), "got {err}");
    assert!(!repo.join("SddIA/process/feature.md").exists());
}

#[test]
fn ev_aud_003_create_persists_requested_phases_not_stub() {
    let _scope = forge_lab_scope();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        fixture_cumulo(repo, &[]);
        write_index(&repo.join("SddIA/process/index.md"));
        std::env::set_var("SDDIA_FORGE_LAB_UUID", "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa");
        std::env::remove_var("SDDIA_FORGE_LAB_SHA256");

        let phases = json!([
            {"id": "validacion_inputs", "name": "Validación de inputs", "intent": "comprobar contrato"},
            {"id": "forja_archivo", "name": "Forja del archivo", "intent": "persistir fases"}
        ]);
        let out = run_process_forge(
            repo,
            &json!({
                "process_name": "lab-full-contract",
            "process_description": "EV-AUD-003",
            "lifecycle_operation": "create",
            "process_phases": phases,
            "workspace_template": ".SddIA/workspaces/{process_name}/{execution_id}/",
            "process_inputs": [{"process_name": "kebab"}],
            "process_outputs": [{"artifact_process_md": "path"}],
        }),
    )
    .expect("create full contract");

    let md = repo.join("SddIA/process/lab-full-contract.md");
    let body = fs::read_to_string(&md).unwrap();
    assert!(body.contains("Validación de inputs"), "got:\n{body}");
    assert!(body.contains("Forja del archivo"), "got:\n{body}");
    assert!(!body.contains("Fase inicial"), "stub leaked:\n{body}");
    assert!(body.contains("workspace_template:"));
    assert!(body.contains("inputs:"));
    assert!(body.contains("outputs:"));
    assert!(out["handoff_hash_signature_new"]
        .as_str()
        .unwrap_or("")
        .starts_with("sha256:"));
    assert_ne!(
        out["handoff_hash_signature_new"].as_str().unwrap_or(""),
        "sha256:pending"
    );
    execute_process::engine::verify_process_integrity::verify(repo)
        .unwrap_or_else(|e| panic!("integrity: {e:?}"));
    let idx = fs::read_to_string(repo.join("SddIA/process/index.md")).unwrap();
    assert!(idx.contains("aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa"));
    assert!(idx.contains("lab-full-contract"));
    assert!(idx.contains("EV-AUD-003"));

    let again = run_process_forge(
        repo,
        &json!({
            "process_name": "lab-full-contract",
            "lifecycle_operation": "create",
            "process_phases": phases,
        }),
    )
    .expect("idempotent create");
    assert_eq!(again.get("idempotent"), Some(&json!(true)));

    std::env::remove_var("SDDIA_FORGE_LAB_UUID");
}

#[test]
fn ev_aud_003_evolution_audit_fixture_recreates_without_stub() {
    let _scope = forge_lab_scope();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        fixture_cumulo(repo, &[]);
        write_index(&repo.join("SddIA/process/index.md"));
        std::env::set_var("SDDIA_FORGE_LAB_UUID", "8f4b09da-e277-4fc2-9890-8a363fa8a96f");
        std::env::remove_var("SDDIA_FORGE_LAB_SHA256");

        let phases = json!([
            {
                "id": "inventario_normalizado",
            "name": "Inventario normalizado",
            "intent": "Resolver evolution_root_ref vía Cúmulo",
            "delegates_to": ["agent:cumulo", "agent:argos"]
        },
        {
            "id": "clasificacion_relevancia",
            "name": "Clasificación de relevancia",
            "intent": "Asignar R1-R5",
            "delegates_to": ["agent:argos"]
        },
        {
            "id": "validacion_material",
            "name": "Validación material",
            "intent": "Contrastar evidencia vigente",
            "delegates_to": ["agent:argos"]
        },
        {
            "id": "persistencia_oficial",
            "name": "Persistencia oficial",
            "intent": "Persistir informe",
            "requires_capability": [{
                "id": "fs:persist",
                "contract": "fs.persist",
                "version": ">=1.0.0"
            }]
        },
        {
            "id": "protocolo_acero",
            "name": "Protocolo de Acero",
            "intent": "Revisar contradicciones",
            "delegates_to": ["agent:argos"]
        }
    ]);
    let out = run_process_forge(
        repo,
        &json!({
            "process_name": "evolution-audit",
            "process_description": "Auditoría periódica del registro evolution",
            "process_context": ["quality-assurance", "filesystem-ops"],
            "process_version": "1.0.0",
            "process_contract_version": "1.4.0",
            "lifecycle_operation": "create",
            "workspace_template": ".SddIA/workspaces/{process_name}/{execution_id}/",
            "process_inputs": [
                {"audit_date": "Fecha ISO de corte de la auditoría"},
                {"mode": "Enum estricto: full | since_last"}
            ],
            "process_outputs": [
                {"audit_report_path": "Informe oficial versionado"}
            ],
            "process_phases": phases,
        }),
    )
    .expect("evolution-audit fixture");

    let body = fs::read_to_string(repo.join("SddIA/process/evolution-audit.md")).unwrap();
    assert!(body.contains("Inventario normalizado"));
    assert!(body.contains("Protocolo de Acero"));
    assert!(body.contains("fs:persist"));
    assert!(body.contains("quality-assurance"));
    assert!(!body.contains("Fase inicial"));
    execute_process::engine::verify_process_integrity::verify(repo)
        .unwrap_or_else(|e| panic!("evolution-audit integrity: {e:?}"));
    let idx = fs::read_to_string(repo.join("SddIA/process/index.md")).unwrap();
    assert!(idx.contains("8f4b09da-e277-4fc2-9890-8a363fa8a96f"));
    assert!(idx.contains("quality-assurance, filesystem-ops"));
    assert_eq!(
        out["handoff_entity_uuid"],
        json!("8f4b09da-e277-4fc2-9890-8a363fa8a96f")
    );

    std::env::remove_var("SDDIA_FORGE_LAB_UUID");
}

#[test]
fn ev_aud_003_create_fail_closed_deletes_artifact_if_index_write_fails() {
    let _scope = forge_lab_scope();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        fixture_cumulo(repo, &[]);
        write_index(&repo.join("SddIA/process/index.md"));
        std::env::set_var("SDDIA_FORGE_LAB_UUID", "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb");
        std::env::remove_var("SDDIA_FORGE_LAB_SHA256");

        let idx = repo.join("SddIA/process/index.md");
        let mut perms = fs::metadata(&idx).unwrap().permissions();
        perms.set_readonly(true);
        fs::set_permissions(&idx, perms).unwrap();

        let err = run_process_forge(
            repo,
            &json!({
                "process_name": "lab-fail-closed",
            "process_description": "EV-AUD-003 fail-closed",
            "lifecycle_operation": "create",
            "process_phases": [{"name": "Solo", "intent": "borrar si índice falla"}],
        }),
    )
    .expect_err("index write must fail");
    assert!(!err.is_empty(), "got {err}");
    assert!(
        !repo.join("SddIA/process/lab-fail-closed.md").exists(),
        "artefacto huérfano"
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut restore = fs::metadata(&idx).unwrap().permissions();
        restore.set_mode(0o644);
        let _ = fs::set_permissions(&idx, restore);
    }
    #[cfg(not(unix))]
    {
        let mut restore = fs::metadata(&idx).unwrap().permissions();
        restore.set_readonly(false);
        let _ = fs::set_permissions(&idx, restore);
    }
    std::env::remove_var("SDDIA_FORGE_LAB_UUID");
}

#[test]
fn resolve_event_contract_prefers_codex_delivery_committed() {
    let repo = execute_process::core::repo::find_repo_root().expect("repo");
    let path = resolve_event_contract(&repo, "delivery-committed").expect("resolve");
    let s = path.to_string_lossy();
    assert!(
        s.contains("codex-software-engineering"),
        "expected codex path, got {s}"
    );
}

#[test]
fn hash_refresh_delivery_committed_targets_codex() {
    let repo = execute_process::core::repo::find_repo_root().expect("repo");
    let stray = repo.join("SddIA/events/domain/delivery-committed.md");
    let _ = fs::remove_file(&stray);
    let codex = repo.join(
        "SddIA/library/codexes/codex-software-engineering/events/delivery-committed.md",
    );
    assert!(codex.is_file(), "missing codex delivery-committed");
    let out = run_event_forge(
        &repo,
        &json!({
            "entity_class": "event",
            "lifecycle_operation": "update",
            "event_name": "delivery-committed",
            "event_family": "domain",
            "hash_refresh_only": true,
        }),
    )
    .expect("hash refresh");
    assert_eq!(
        out.get("handoff_entity_uuid").and_then(|v| v.as_str()),
        Some("b1c2d3e4-f5a6-4b7c-8d9e-0a1b2c3d4e5f")
    );
    let fm = execute_process::forges::common::parse_frontmatter(&codex).expect("fm");
    assert!(fm.get("hash_signature").is_some());
}

#[test]
fn event_hash_refresh_update_on_repo_work_initiated() {
    let repo = execute_process::core::repo::find_repo_root().expect("repo");
    let path = repo.join("SddIA/events/domain/work-initiated.md");
    assert!(path.is_file(), "missing {}", path.display());
    let out = run_event_forge(
        &repo,
        &json!({
            "entity_class": "event",
            "lifecycle_operation": "update",
            "event_name": "work-initiated",
            "event_family": "domain",
            "hash_refresh_only": true,
        }),
    )
    .expect("hash refresh");
    assert!(out.get("handoff_entity_uuid").is_some());
}

#[test]
fn ac_uniq_alias_cross_root_aborts() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let domain = "SddIA/library/codexes/codex-software-engineering/process";
        fixture_cumulo(repo, &[domain]);
        fs::create_dir_all(repo.join(domain)).unwrap();
        fs::write(
            repo.join(domain).join("packed-alias.md"),
            "---\nname: \"packed-alias\"\naliases:\n  - \"ghost-alias\"\nuuid: \"00000000-0000-4000-8000-000000000077\"\nversion: \"1.0.0\"\nphases: []\n---\n# packed-alias\n",
    )
    .unwrap();
    write_index(&repo.join("SddIA/process/index.md"));

    let err = run_process_forge(
        repo,
        &json!({
            "process_name": "ghost-alias",
            "lifecycle_operation": "create",
        }),
    )
    .expect_err("alias cross-root");
    assert!(err.contains("L-UNIQ-MULTI"), "got {err}");
}

#[test]
fn ac_smoke_domain_no_core_executable() {
    // AC-SMOKE: alta domain no deja artefacto bajo SddIA/process/
    let _scope = forge_lab_scope();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let domain = "SddIA/library/codexes/codex-software-engineering/process";
        fixture_cumulo(repo, &[domain]);
        write_index(&repo.join("SddIA/process/index.md"));
        write_index(&repo.join(domain).join("index.md"));
        std::env::set_var("SDDIA_FORGE_LAB_UUID", "eeeeeeee-eeee-4eee-8eee-eeeeeeeeeeee");
        std::env::set_var("SDDIA_FORGE_LAB_SHA256", "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff");

        run_process_forge(
            repo,
            &json!({
                "process_name": "smoke-software-lab",
            "process_jurisdiction": "domain",
            "lifecycle_operation": "create",
        }),
    )
    .expect("smoke");

    assert!(!repo.join("SddIA/process/smoke-software-lab.md").exists());
    assert!(repo.join(domain).join("smoke-software-lab.md").is_file());
    let core_idx = fs::read_to_string(repo.join("SddIA/process/index.md")).unwrap();
    assert!(!core_idx.contains("smoke-software-lab"));

    std::env::remove_var("SDDIA_FORGE_LAB_UUID");
    std::env::remove_var("SDDIA_FORGE_LAB_SHA256");
}

#[test]
fn run_norm_forge_emits_dependencies_and_hard_constraints() {
    let _scope = forge_lab_scope();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        fixture_cumulo(repo, &[]);
        let norms_dir = repo.join("SddIA/library/norms");
        fs::create_dir_all(&norms_dir).unwrap();
        fs::write(
            norms_dir.join("index.md"),
            "| Archivo fuente | uuid | name | version | scope | category |\n|----------------|------|------|---------|-------|----------|\n",
    )
    .unwrap();
    std::env::set_var("SDDIA_FORGE_LAB_UUID", "f0b8ce4a-2f79-4516-bee0-acfe0d25bd58");
    std::env::set_var(
        "SDDIA_FORGE_LAB_SHA256",
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    );

    run_norm_forge(
        repo,
        &json!({
            "tactical_norm_name": "lab-norm",
            "tactical_norm_version": "1.0.0",
            "tactical_norm_friction": "Directriz de prueba.",
            "tactical_norm_hard_constraints": "- Prohibido X.",
            "tactical_norm_dependencies": ["4c448c82-de41-460f-b24f-82a84fa5ed69"],
            "lifecycle_operation": "create",
        }),
    )
    .expect("norm forge");

    let norm_file = norms_dir.join("lab-norm.md");
    let norm_path = if norm_file.is_file() {
        norm_file
    } else {
        repo.join("SddIA/norms/lab-norm.md")
    };
    let body = fs::read_to_string(&norm_path).unwrap();
    assert!(body.contains("dependencies:"));
    assert!(body.contains("4c448c82-de41-460f-b24f-82a84fa5ed69"));
    assert!(body.contains("## Directriz Core"));
    assert!(body.contains("## Restricciones Duras (Aduana de Fricción)"));
    assert!(body.contains("- Prohibido X."));

    std::env::remove_var("SDDIA_FORGE_LAB_UUID");
    std::env::remove_var("SDDIA_FORGE_LAB_SHA256");
}

#[test]
fn cognitive_role_index_does_not_add_a_row() {
    let dir = std::env::temp_dir().join(format!("eda-redb-06-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("SddIA/agents")).unwrap();
    fs::write(
        dir.join("SddIA/agents/cerbero.md"),
        "---\nuuid: \"u\"\nname: \"cerbero\"\nversion: \"1.0.0\"\nallowed_policies:\n  - \"knowledge-management\"\nllm_profile:\n  tier: \"none\"\n---\n\n# Agente\n",
    )
    .unwrap();
    let index = dir.join("SddIA/agents/index.md");
    fs::write(
        &index,
        "# x\n\n| Archivo fuente | uuid | name | version | contract | Allowed policies |\n|----------------|------|------|---------|----------|------------------|\n| `cerbero.md` | `u` | cerbero | 1.0.0 | agents-contract v1.0.0 | `knowledge-management` |\n",
    )
    .unwrap();
    let before = fs::read_to_string(&index)
        .unwrap()
        .lines()
        .filter(|l| l.contains("`cerbero.md`"))
        .count();
    run_agent_forge(
        &dir,
        &json!({
            "agent_name": "cerbero",
            "lifecycle_operation": "update",
            "cognitive_role_descriptor": "Peaje RBAC determinista",
        }),
    )
        .expect("descriptor");
        let text = fs::read_to_string(dir.join("SddIA/agents/cerbero.md")).unwrap();
        assert!(text.contains("cognitive_role_descriptor: \"Peaje RBAC determinista\""));
        assert!(text.contains("tier: \"none\""));
        assert!(text.contains("knowledge-management"));
        let index_text = fs::read_to_string(&index).unwrap();
        let after = index_text
            .lines()
            .filter(|l| l.contains("`cerbero.md`"))
            .count();
        assert_eq!(before, after);
        assert!(index_text.contains("Cognitive role"));
        assert!(index_text.contains("Peaje RBAC determinista"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn catalog_cognitive_roles_match_the_contract() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let contract = fs::read_to_string(repo.join("SddIA/agents/agents-contract.md")).unwrap();
        assert!(contract.contains("contract_version: \"1.3.0\""));
        let index = fs::read_to_string(repo.join("SddIA/agents/index.md")).unwrap();
        let rows = index
            .lines()
            .filter(|l| l.trim_start().starts_with('|') && l.contains(".md`"))
            .count();
        assert_eq!(rows, 7);
        assert!(!index.to_lowercase().contains("aiua"));
        assert!(!index.to_lowercase().contains("aiúa"));
        for (name, tier, desc) in [
            ("cerbero", "none", "Peaje RBAC determinista"),
            ("cumulo", "none", "SSOT de topología e índices"),
            ("radamanto", "none", "Actuario de umbrales sobre telemetría"),
            ("argos", "medium", "Juez de artefactos; síntesis solo tras evidencia de cápsulas"),
            ("tekton", "low", "Ejecución táctica según especificación"),
            ("dedalo", "high", "Diseño de especificación y blueprint de proceso"),
            ("mayeuta", "high", "Estabilización de requisitos y auditoría Kaizen de fracturas"),
        ] {
            let body = fs::read_to_string(repo.join(format!("SddIA/agents/{name}.md"))).unwrap();
            let delims = body.lines().filter(|l| l.trim() == "---").count();
            assert_eq!(delims, 2, "{name}");
            assert!(body.contains(&format!("cognitive_role_descriptor: \"{desc}\"")), "{name}");
            assert!(body.contains(&format!("tier: \"{tier}\"")), "{name}");
            assert!(index.contains(desc), "{name}");
        }
        let constitution = fs::read_to_string(repo.join("SddIA/CONSTITUTION_CORE.md")).unwrap();
        assert!(constitution.contains("Filtro C (Necesidad)"));
        assert!(constitution.contains("Filtro A (Lógica)"));
        assert!(constitution.contains("Filtro B (Esencia)"));
        assert!(constitution.contains("Protocolo de Acero"));
        assert!(constitution.contains("Cicatriz Rúnica"));
    }

    #[test]
    fn operation_alias_and_precedence_with_lifecycle_operation() {
        assert_eq!(
            resolve_lifecycle_operation(&json!({"operation": "update"}), "create"),
            "update"
    );
    assert_eq!(
        resolve_lifecycle_operation(
            &json!({"lifecycle_operation": "update", "operation": "create"}),
            "create"
        ),
        "update"
    );
    assert_eq!(resolve_lifecycle_operation(&json!({}), "create"), "create");
}

#[test]
fn update_without_recognized_mutation_fails_loud_and_hash_refresh_succeeds() {
    let _g = common::parallel_mock_scope();
    let td = tempfile::tempdir().unwrap();
    let dir = td.path().to_path_buf();
    fs::create_dir_all(dir.join("SddIA/core")).unwrap();
    fs::create_dir_all(dir.join("SddIA/process")).unwrap();
    fs::create_dir_all(dir.join("SddIA/events/domain")).unwrap();
    fs::create_dir_all(dir.join("SddIA/suites")).unwrap();
    fs::create_dir_all(dir.join("SddIA/tools")).unwrap();
    fs::write(
        dir.join("SddIA/core/cumulo.paths.json"),
        r#"{"directories":{"process":"SddIA/process","process_domain_roots":[]}}"#,
    )
    .unwrap();

    let proc_md = "---\nuuid: \"u-proc\"\nname: demo-proc\nversion: \"1.0.0\"\ncontext:\n- ecosystem-evolution\nhash_signature: sha256:0000\nphases:\n- name: Paso 1\n  intent: hacer algo\n---\n\n# demo-proc\n";
    fs::write(dir.join("SddIA/process/demo-proc.md"), proc_md).unwrap();

    let err_proc = run_process_forge(
        &dir,
        &json!({"process_name": "demo-proc", "operation": "update"}),
    )
    .unwrap_err();
    assert!(err_proc.contains("sin campo de mutación reconocido"), "{err_proc}");

    let ok_refresh = run_process_forge(
        &dir,
        &json!({
            "process_name": "demo-proc",
            "operation": "update",
            "hash_refresh_only": true,
        }),
    )
    .expect("hash_refresh_only debe contar como mutación reconocida (D-E3)");
    assert_eq!(ok_refresh["handoff_entity_uuid"], json!("u-proc"));
    assert!(ok_refresh.get("idempotent").is_none());

    fs::write(
        dir.join("SddIA/events/domain/demo-evt.md"),
        "---\nuuid: \"u-evt\"\nname: demo-evt\nversion: \"1.0.0\"\nevent_type: Demo_Evt\nevent_family: domain\nhash_signature: sha256:0000\n---\n\n# Demo\n",
    )
    .unwrap();
    let err_evt = run_event_forge(
        &dir,
        &json!({"event_name": "demo-evt", "event_family": "domain", "operation": "update"}),
    )
    .unwrap_err();
    assert!(err_evt.contains("sin campo de mutación reconocido"), "{err_evt}");

    fs::write(
        dir.join("SddIA/suites/demo-suite.md"),
        "---\nuuid: \"u-suite\"\nname: demo-suite\nversion: \"1.0.0\"\nhash_signature: sha256:0000\n---\n\n# Demo\n",
    )
    .unwrap();
    let err_suite = run_suite_forge(
        &dir,
        &json!({"suite_name": "demo-suite", "operation": "update"}),
    )
    .unwrap_err();
    assert!(err_suite.contains("sin campo de mutación reconocido"), "{err_suite}");

    fs::write(
        dir.join("SddIA/tools/demo-tool.md"),
        "---\nuuid: \"u-tool\"\nname: demo-tool\nversion: \"1.0.0\"\nhash_signature: sha256:0000\n---\n\n# Demo\n",
    )
    .unwrap();
    let err_tool = run_tool_forge(
        &dir,
        &json!({"tool_name": "demo-tool", "operation": "update"}),
    )
    .unwrap_err();
    assert!(err_tool.contains("sin parche reconocido"), "{err_tool}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn meta_contract_update_via_markdown_body_replacements() {
    let _g = common::parallel_mock_scope();
    let td = tempfile::tempdir().unwrap();
    let dir = td.path().to_path_buf();
    fs::create_dir_all(dir.join("SddIA/events")).unwrap();
    fs::create_dir_all(dir.join("SddIA/process")).unwrap();
    fs::create_dir_all(dir.join("SddIA/norms")).unwrap();

    fs::write(
        dir.join("SddIA/events/events-contract.md"),
        "---\ncontract_version: \"2.0.0\"\nentity_type: \"event\"\n---\n\n# Eventos\n\nTexto original.\n",
    )
    .unwrap();
    fs::write(
        dir.join("SddIA/process/process-contract.md"),
        "---\ncontract_version: \"1.5.0\"\nentity_type: \"process\"\n---\n\n# Procesos\n\nRegla vieja.\n",
    )
    .unwrap();
    fs::write(
        dir.join("SddIA/norms/knowledge-contract.md"),
        "---\ncontract_version: \"1.0.0\"\nentity_type: \"norm\"\n---\n\n# Knowledge\n\nBase.\n",
    )
    .unwrap();

    // events-contract sin event_family y usando alias operation
    let ev = materialize_by_inputs(
        &dir,
        &json!({
            "entity_class": "event",
            "event_name": "events-contract",
            "operation": "update",
            "markdown_body_replacements": [{"from": "Texto original.", "to": "Texto actualizado."}],
        }),
    )
    .expect("events-contract update");
    assert_eq!(ev["skip_domain_seal"], json!(true));
    assert_ne!(ev["handoff_hash_signature_old"], ev["handoff_hash_signature_new"]);
    assert!(fs::read_to_string(dir.join("SddIA/events/events-contract.md"))
        .unwrap()
        .contains("Texto actualizado."));

    // process-contract
    let pr = materialize_by_inputs(
        &dir,
        &json!({
            "entity_class": "process",
            "process_name": "process-contract",
            "lifecycle_operation": "update",
            "markdown_body_replacements": [{"from": "Regla vieja.", "to": "Regla nueva."}],
        }),
    )
    .expect("process-contract update");
    assert_eq!(pr["skip_domain_seal"], json!(true));
    assert_ne!(pr["handoff_hash_signature_old"], pr["handoff_hash_signature_new"]);
    assert!(fs::read_to_string(dir.join("SddIA/process/process-contract.md"))
        .unwrap()
        .contains("Regla nueva."));

    // knowledge-contract
    let kn = materialize_by_inputs(
        &dir,
        &json!({
            "entity_class": "norm",
            "tactical_norm_name": "knowledge-contract",
            "lifecycle_operation": "update",
            "markdown_body_replacements": [{"from": "Base.", "to": "Base v2."}],
        }),
    )
    .expect("knowledge-contract update");
    assert_eq!(kn["skip_domain_seal"], json!(true));
    assert_ne!(kn["handoff_hash_signature_old"], kn["handoff_hash_signature_new"]);

    let _ = fs::remove_dir_all(&dir);
}


#[cfg(test)]
/// Regresiones AUT-131 (KA-FORGE-1..5).
mod aut131_forge_rollback_tests {
    use super::*;


const ACTION: &str = "---\nuuid: \"11111111-1111-4111-8111-111111111111\"\nname: \"demo\"\nversion: \"1.0.0\"\ncontract: \"actions-contract v1.3.0\"\ncontext: \"filesystem-ops\"\ncapabilities:\n  - \"demo_cap\"\ninputs:\n  - \"path\": \"Ruta objetivo\"\noutputs: []\nhash_signature: \"sha256:00\"\n---\n\n## Propósito\n\nPurga demo.\n\n## Límites\n\nSolo /tmp.\n";

const INDEX: &str = "## Catálogo\n\n| Name | UUID | Versión | Context | Descripción | Capabilities |\n|------|------|---------|---------|-------------|--------------|\n| demo | `11111111-1111-4111-8111-111111111111` | 1.0.0 | filesystem-ops | Purga demo. | `demo_cap` |\n\n## Integridad (última pasada)\n\nok\n";

fn action_repo() -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("SddIA/actions");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("demo.md"), ACTION).unwrap();
    fs::write(dir.join("index.md"), INDEX).unwrap();
    tmp
}

#[test]
fn resolve_meta_contract_path_via_cumulo_contracts_basename() {
    let td = tempfile::tempdir().unwrap();
    let dir = td.path().to_path_buf();
    let nested = dir.join("SddIA/library/norms/capability-contracts");
    fs::create_dir_all(&nested).unwrap();
    fs::create_dir_all(dir.join("SddIA/core")).unwrap();
    let contract_rel = "SddIA/library/norms/capability-contracts/capability-contracts-contract.md";
    fs::write(
        dir.join(contract_rel),
        "---\nname: \"capability-contracts-contract\"\nversion: \"1.0.0\"\nnature: \"contract\"\n---\n\n# Contrato\n\nactualmente `2.0.0`.\n",
    )
    .unwrap();
    fs::write(
        dir.join("SddIA/core/cumulo.paths.json"),
        serde_json::json!({
            "contracts": {
                "capability_contracts": contract_rel
            }
        })
        .to_string(),
    )
    .unwrap();

    let resolved = resolve_meta_contract_path(&dir, Some("norms"), "capability-contracts-contract")
        .expect("nested meta-contract via cumulo contracts.*");
    assert_eq!(resolved, dir.join(contract_rel));

    let out = update_meta_contract_artifact(
        &dir,
        Some("norms"),
        "capability-contracts-contract",
        &json!({
            "markdown_body_replacements": [
                {"from": "actualmente `2.0.0`", "to": "actualmente `2.1.0`"}
            ]
        }),
        None,
    )
    .expect("nested meta-contract update");
    assert_ne!(out["handoff_hash_signature_old"], out["handoff_hash_signature_new"]);
    let body = fs::read_to_string(dir.join(contract_rel)).unwrap();
    assert!(body.contains("actualmente `2.1.0`"), "{body}");
}


#[test]
fn action_update_anemic_body_rolls_back_file_and_index() {
    let tmp = action_repo();
    let err = run_action_forge(
        tmp.path(),
        &json!({"action_name": "demo", "lifecycle_operation": "update", "action_body": "TODO"}),
    )
    .unwrap_err();
    assert!(err.contains("anti-anemia"), "{err}");
    let dir = tmp.path().join("SddIA/actions");
    assert_eq!(fs::read_to_string(dir.join("demo.md")).unwrap(), ACTION);
    assert_eq!(fs::read_to_string(dir.join("index.md")).unwrap(), INDEX);
}

#[test]
fn action_update_preserves_contract_and_index_tail() {
    let tmp = action_repo();
    let out = run_action_forge(
        tmp.path(),
        &json!({
            "action_name": "demo",
            "lifecycle_operation": "update",
            "action_body": "## Propósito\n\nPurga demo revisada.\n\n## Límites\n\nSolo /tmp.",
        }),
    )
    .unwrap();
    assert_eq!(out["handoff_version"], "1.0.1");
    let dir = tmp.path().join("SddIA/actions");
    let text = fs::read_to_string(dir.join("demo.md")).unwrap();
    assert!(text.contains("context: \"filesystem-ops\""));
    assert!(text.contains("contract: \"actions-contract v1.3.0\""));
    assert!(text.contains("  - \"path\": \"Ruta objetivo\""));
    let idx = fs::read_to_string(dir.join("index.md")).unwrap();
    assert!(idx.contains("| demo | `11111111-1111-4111-8111-111111111111` | 1.0.1 | filesystem-ops | Purga demo revisada. | `demo_cap` |"), "{idx}");
    assert!(idx.ends_with("## Integridad (última pasada)\n\nok\n"), "{idx}");
}

#[test]
fn action_update_tolerates_only_preexisting_uuid_not_v4() {
    let tmp = action_repo();
    let path = tmp.path().join("SddIA/actions/demo.md");
    fs::write(&path, ACTION.replace("11111111-1111-4111-8111-111111111111", "d4e5f6a7-b8c9-4d0e-1f2a-3b4c5d6e7f8a")).unwrap();
    let out = run_action_forge(
        tmp.path(),
        &json!({
            "action_name": "demo",
            "lifecycle_operation": "update",
            "action_body": "## Propósito\n\nPurga demo.\n\n## Límites\n\nSolo /tmp.",
        }),
    )
    .unwrap();
    assert_eq!(out["anemia_warnings"][0]["code"], "UUID_NOT_V4");
}

const SUITE: &str = "---\nuuid: \"22222222-2222-4222-8222-222222222222\"\nname: \"demo-suite\"\nversion: \"1.0.0\"\nexecution_strategy: \"run_all\"\nhash_signature: \"sha256:00\"\n---\n\n## Propósito\n\nSuite demo.\n\n## Estrategia\n\nrun_all.\n";

#[test]
fn suite_update_applies_yaml_and_body_together() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("SddIA/suites");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("demo-suite.md"), SUITE).unwrap();
    run_suite_forge(
        tmp.path(),
        &json!({
            "suite_name": "demo-suite",
            "lifecycle_operation": "update",
            "artifact_yaml_replacements": [{"from": "run_all\"", "to": "fail_fast\""}],
            "markdown_body_replacements": [{"from": "run_all.", "to": "fail_fast."}],
        }),
    )
    .unwrap();
    let text = fs::read_to_string(dir.join("demo-suite.md")).unwrap();
    assert!(text.contains("execution_strategy: \"fail_fast\""), "{text}");
    assert!(text.contains("## Estrategia\n\nfail_fast."), "{text}");
    assert!(!text.contains("sha256:00"));
}

#[test]
fn suite_update_failing_body_rolls_back_yaml() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("SddIA/suites");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("demo-suite.md"), SUITE).unwrap();
    let err = run_suite_forge(
        tmp.path(),
        &json!({
            "suite_name": "demo-suite",
            "lifecycle_operation": "update",
            "artifact_yaml_replacements": [{"from": "run_all\"", "to": "fail_fast\""}],
            "markdown_body_replacements": [{"from": "inexistente", "to": "x"}],
        }),
    )
    .unwrap_err();
    assert!(err.contains("no encontrado"), "{err}");
    assert_eq!(fs::read_to_string(dir.join("demo-suite.md")).unwrap(), SUITE);
}

fn copy_repo_cumulo_and_eda(repo: &Path, old: &str) {
    let core = repo.join("SddIA/core");
    fs::create_dir_all(&core).unwrap();
    let roots_json: Value = json!([]);
    let cfg = json!({
        "version": "1.6.0",
        "directories": {
            "process": "SddIA/process",
            "process_domain_roots": roots_json
        }
    });
    fs::write(
        core.join("cumulo.paths.json"),
        serde_json::to_string_pretty(&cfg).unwrap(),
    )
    .unwrap();
    fs::write(
        core.join("eda-coverage.json"),
        format!(
            "{{\"version\":\"1.0.0\",\"coverage_matrix\":{{\"{old}\":{{\"is_covered\":true,\"last_hash\":\"sha256:ab\"}}}}}}"
        ),
    )
    .unwrap();
}

#[test]
fn process_forge_entity_uuid_migrate_syncs_index_and_coverage() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path();
    let old = "d4e5f6a7-b8c9-4012-d3e4-f5a6b7c8d9e0";
    let new = "f47ac10b-58cc-4372-a567-0e02b2c3d479";
    let process_dir = repo.join("SddIA/process");
    fs::create_dir_all(&process_dir).unwrap();
    fs::write(
        process_dir.join("demo-process.md"),
        format!(
            "---\nname: \"demo-process\"\nuuid: \"{old}\"\nversion: \"1.0.0\"\ncontract: process-contract v1.4.0\ncontext: ecosystem-evolution\nhash_signature: sha256:00\nphases: []\n---\n\n# demo-process\n"
        ),
    )
    .unwrap();
    fs::write(
        process_dir.join("index.md"),
        format!(
            "| Name | UUID | Versión | Context | Aliases | Descripción |\n|------|------|---------|---------|---------|-------------|\n| demo-process | `{old}` | 1.0.0 | ecosystem-evolution | — | Demo. |\n"
        ),
    )
    .unwrap();
    copy_repo_cumulo_and_eda(repo, old);
    let out = run_process_forge(
        repo,
        &json!({
            "process_name": "demo-process",
            "lifecycle_operation": "update",
            "entity_uuid_migrate": new,
        }),
    )
    .expect("migrate process");
    assert_eq!(out["handoff_entity_uuid"], json!(new));
    let idx = fs::read_to_string(process_dir.join("index.md")).unwrap();
    assert!(idx.contains(new));
    let cov: Value =
        serde_json::from_str(&fs::read_to_string(repo.join("SddIA/core/eda-coverage.json")).unwrap())
            .unwrap();
    assert!(cov["coverage_matrix"].get(new).is_some());
    assert!(cov["coverage_matrix"].get(old).is_none());
}

#[test]
fn agent_forge_entity_uuid_migrate_syncs_index_and_coverage() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path();
    let old = "e1f2a3b4-c5d6-7e8f-9a0b-1c2d3e4f5a6b";
    let new = "f47ac10b-58cc-4372-a567-0e02b2c3d479";
    let agents = repo.join("SddIA/agents");
    fs::create_dir_all(&agents).unwrap();
    fs::write(
        agents.join("demo-agent.md"),
        format!(
            "---\nuuid: \"{old}\"\nname: demo-agent\nversion: \"1.0.0\"\nhash_signature: sha256:00\n---\n\n# demo-agent\n"
        ),
    )
    .unwrap();
    fs::write(
        agents.join("index.md"),
        format!(
            "| Archivo fuente | uuid | name | version | contract | Allowed policies | Cognitive role |\n|----------------|------|------|---------|----------|------------------|------------------|\n| `demo-agent.md` | `{old}` | demo-agent | 1.0.0 | agents-contract v1.0.0 | `ecosystem-evolution` | Demo |\n"
        ),
    )
    .unwrap();
    copy_repo_cumulo_and_eda(repo, old);
    let out = run_agent_forge(
        repo,
        &json!({
            "agent_name": "demo-agent",
            "lifecycle_operation": "update",
            "entity_uuid_migrate": new,
        }),
    )
    .expect("migrate agent");
    assert_eq!(out["handoff_entity_uuid"], json!(new));
    let idx = fs::read_to_string(agents.join("index.md")).unwrap();
    assert!(idx.contains(new));
}

#[test]
fn event_forge_entity_uuid_migrate_syncs_index_and_coverage() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path();
    let domain = "SddIA/events/domain";
    fs::create_dir_all(repo.join(domain)).unwrap();
    let old = "a6b7c8d9-e0f1-4a2b-c3d4-e5f6a7b8c9d0";
    let new = "f47ac10b-58cc-4372-a567-0e02b2c3d479";
    fs::write(
        repo.join(domain).join("demo-event.md"),
        format!(
            "---\nuuid: \"{old}\"\nname: demo-event\nversion: \"1.0.0\"\nhash_signature: sha256:00\n---\n\n# demo-event\n"
        ),
    )
    .unwrap();
    fs::write(
        repo.join(domain).join("index.md"),
        format!(
            "| Archivo fuente | uuid | name | event_type | version | contract | context | Capabilities |\n|----------------|------|------|------------|---------|----------|---------|--------------|\n| `demo-event.md` | `{old}` | demo-event | Domain | 1.0.0 | events-contract v1.1.0 | ecosystem-evolution | — |\n"
        ),
    )
    .unwrap();
    copy_repo_cumulo_and_eda(repo, old);
    let out = run_event_forge(
        repo,
        &json!({
            "entity_class": "event",
            "event_name": "demo-event",
            "event_family": "domain",
            "lifecycle_operation": "update",
            "entity_uuid_migrate": new,
        }),
    )
    .expect("migrate event");
    assert_eq!(out["handoff_entity_uuid"], json!(new));
    let idx = fs::read_to_string(repo.join(domain).join("index.md")).unwrap();
    assert!(idx.contains(new));
}

#[test]
fn suite_forge_migrate_rolls_back_artifact_on_index_sync_failure() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path();
    let dir = repo.join("SddIA/suites");
    fs::create_dir_all(&dir).unwrap();
    let old = "c3d4e5f6-a7b8-4901-c123-456789abcdef";
    fs::write(
        dir.join("orphan-suite.md"),
        format!(
            "---\nuuid: \"{old}\"\nname: orphan-suite\nversion: \"1.0.0\"\nhash_signature: sha256:00\n---\n\n# orphan-suite\n"
        ),
    )
    .unwrap();
    fs::write(
        dir.join("index.md"),
        "| Archivo | uuid | name | version | execution_strategy | node_count | Descripción |\n|---------|------|------|---------|-------------------|------------|-------------|\n",
    )
    .unwrap();
    copy_repo_cumulo_and_eda(repo, old);
    let before = fs::read_to_string(dir.join("orphan-suite.md")).unwrap();
    let err = run_suite_forge(
        repo,
        &json!({
            "suite_name": "orphan-suite",
            "lifecycle_operation": "update",
            "entity_uuid_migrate": "f47ac10b-58cc-4372-a567-0e02b2c3d479",
        }),
    )
    .unwrap_err();
    assert!(err.contains("sync_index_entity_uuid") || err.contains("sin fila"), "{err}");
    assert_eq!(fs::read_to_string(dir.join("orphan-suite.md")).unwrap(), before);
}

#[test]
fn suite_forge_entity_uuid_migrate_syncs_index_and_coverage() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path();
    let dir = repo.join("SddIA/suites");
    fs::create_dir_all(&dir).unwrap();
    let core = repo.join("SddIA/core");
    fs::create_dir_all(&core).unwrap();
    fs::copy(
        execute_process::core::repo::find_repo_root()
            .expect("repo")
            .join("SddIA/core/cumulo.paths.json"),
        core.join("cumulo.paths.json"),
    )
    .unwrap();
    let old = "c3d4e5f6-a7b8-4901-c123-456789abcdef";
    let new = "f47ac10b-58cc-4372-a567-0e02b2c3d479";
    fs::write(
        dir.join("fail-fast-lab.md"),
        format!(
            "---\nuuid: \"{old}\"\nname: fail-fast-lab\nversion: \"1.0.0\"\ncontract: suites-contract v1.0.0\ncontext:\n- chaos-engineering\nhash_signature: sha256:00\nexecution_strategy: fail_fast\natomic_nodes: []\n---\n\n# fail-fast-lab\n"
        ),
    )
    .unwrap();
    fs::write(
        dir.join("index.md"),
        format!(
            "| Archivo | uuid | name | version | execution_strategy | node_count | Descripción |\n|---------|------|------|---------|-------------------|------------|-------------|\n| `fail-fast-lab.md` | `{old}` | fail-fast-lab | 1.0.0 | fail_fast | 2 | Lab. |\n"
        ),
    )
    .unwrap();
    fs::write(
        core.join("eda-coverage.json"),
        format!(
            "{{\"version\":\"1.0.0\",\"coverage_matrix\":{{\"{old}\":{{\"is_covered\":true,\"last_hash\":\"sha256:ab\"}}}}}}"
        ),
    )
    .unwrap();
    let out = run_suite_forge(
        repo,
        &json!({
            "suite_name": "fail-fast-lab",
            "lifecycle_operation": "update",
            "entity_uuid_migrate": new,
        }),
    )
    .expect("migrate suite");
    assert_eq!(out["handoff_entity_uuid"], json!(new));
    let idx = fs::read_to_string(dir.join("index.md")).unwrap();
    assert!(idx.contains(new));
    let cov: Value =
        serde_json::from_str(&fs::read_to_string(core.join("eda-coverage.json")).unwrap())
            .unwrap();
    assert!(cov["coverage_matrix"].get(new).is_some());
    assert!(cov["coverage_matrix"].get(old).is_none());
}

const AGENT: &str = "---\nuuid: \"33333333-3333-4333-8333-333333333333\"\nname: \"demo-agent\"\nversion: \"1.0.0\"\nrole: \"x\"\nhash_signature: \"sha256:00\"\n---\n\n## Rol\n\nDemo.\n\n## Políticas\n\nNinguna.\n";

fn agent_repo() -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("SddIA/agents");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("demo-agent.md"), AGENT).unwrap();
    fs::write(dir.join("index.md"), "| name |\n|---|\n| demo-agent |\n").unwrap();
    tmp
}

#[test]
fn agent_update_yaml_only_refreshes_hash() {
    let tmp = agent_repo();
    let out = run_agent_forge(
        tmp.path(),
        &json!({
            "agent_name": "demo-agent",
            "lifecycle_operation": "update",
            "artifact_yaml_replacements": [{"from": "role: \"x\"", "to": "role: \"y\""}],
        }),
    )
    .unwrap();
    let text = fs::read_to_string(tmp.path().join("SddIA/agents/demo-agent.md")).unwrap();
    assert!(text.contains("role: \"y\""));
    assert!(!text.contains("sha256:00"));
    assert_eq!(out["handoff_hash_signature_old"], "sha256:00");
}

#[test]
fn agent_update_failure_restores_agent() {
    let tmp = agent_repo();
    let err = run_agent_forge(
        tmp.path(),
        &json!({
            "agent_name": "demo-agent",
            "lifecycle_operation": "update",
            "artifact_yaml_replacements": [{"from": "role: \"x\"", "to": "role: \"y\""}],
            "markdown_body_replacements": [{"from": "inexistente", "to": "x"}],
        }),
    )
    .unwrap_err();
    assert!(err.contains("no encontrado"), "{err}");
    assert_eq!(
        fs::read_to_string(tmp.path().join("SddIA/agents/demo-agent.md")).unwrap(),
        AGENT
    );
}
}
