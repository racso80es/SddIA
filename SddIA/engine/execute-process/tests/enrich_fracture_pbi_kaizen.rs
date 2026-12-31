//! AUT-375 — integración enrich fracture PBI kaizen (Vía A).

use execute_process::core::fracture_signatures::shared_default_catalog;
mod common;

use execute_process::engine::enrich_fracture_pbi_kaizen::{
    analyze_fracture_kaizen, analyze_fracture_kaizen_with_options, run, upsert_fracture_kaizen_section,
};
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

fn setup_repo(repo: &Path) {
    fs::create_dir_all(repo.join("SddIA/core")).unwrap();
    fs::write(
        repo.join("SddIA/core/cumulo.paths.json"),
        r#"{"paths":{"todos":{"pending":"docs/todos/pending","done":"docs/todos/done"}}}"#,
    )
    .unwrap();
    fs::create_dir_all(repo.join("docs/todos/pending")).unwrap();
    fs::create_dir_all(repo.join("docs/todos/done")).unwrap();
    fs::create_dir_all(repo.join(".SddIA/projects")).unwrap();
    fs::write(
        repo.join(".SddIA/projects/lab.md"),
        "---\nid: lab\nuuid: \"aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee\"\nproject_root: .\nmanifest_ref: .SddIA/project.md\nstatus: active\n---\n",
    )
    .unwrap();
    fs::write(
        repo.join(".SddIA/project.md"),
        "---\nid: lab\nuuid: \"aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee\"\ngit_remote: https://example.invalid/lab.git\ndefault_branch: main\ndelivery_mode: branch_pr\ncontract_version: \"1.3.0\"\ncodex_slug: codex-software-engineering\ntracker:\n  provider: file\n---\n",
    )
    .unwrap();
}

#[test]
fn analyze_fracture_kaizen_recursion_verdict() {
    let (verdict, _, section, _) = analyze_fracture_kaizen(
        "delivery-close-cycle",
        "SddIA pre-push: BLOCKED — delivery-close-cycle failed for feat/x",
        "Publicación remota",
        "execute-process",
    );
    assert_eq!(verdict, "refactor_tool");
    assert!(section.contains("Recursión o re-entrada"));
    assert!(section.contains("no reimplementarla"));
}

#[test]
fn analyze_fracture_kaizen_prepush_evol_gate_not_hook_recursion() {
    let (verdict, _, section, _) = analyze_fracture_kaizen(
        "delivery-close-cycle",
        "SddIA pre-push: BLOCKED — evolution gate (--range --if-touched) failed\nerror: falló el empuje de algunas referencias a 'https://github.com/racso80es/SddIA.git'",
        "Publicación remota",
        "execute-process",
    );
    assert!(!section.contains("Recursión o re-entrada"));
    assert!(!section.contains("Implementar guarda `SDDIA_HOOK_DELIVERY_CLOSE`"));
    assert_ne!(verdict, "refactor_tool");
}

#[test]
fn analyze_fracture_kaizen_dns_not_hook_recursion() {
    let (verdict, _, section, _) = analyze_fracture_kaizen(
        "delivery-close-cycle",
        "fatal: Could not resolve host: github.com",
        "Publicación remota",
        "execute-process",
    );
    assert!(!section.contains("Recursión o re-entrada"));
    assert_ne!(verdict, "refactor_tool");
}

#[test]
fn analyze_fracture_kaizen_dlt_publish_error_not_prompt() {
    let (verdict, _, section, _) = analyze_fracture_kaizen(
        "route-domain-event",
        "merkle-batch-preseal failed: iota-relay-publish-error: status=500 fetch failed | cause: ENETUNREACH",
        "merkle-batch-preseal",
        "execute-process",
    );
    assert_eq!(verdict, "process_fix");
        assert!(section.contains("iota-relay-publish-error"));
        assert!(section.contains("Causa de transporte"));
        assert!(!section.contains("Ajustar instrucción operador"));
        assert!(!section.contains("prompt_adjustment"));
    }

    #[test]
    fn analyze_fracture_kaizen_dlt_gas_version_not_transport() {
        let (verdict, _, section, _) = analyze_fracture_kaizen(
            "route-domain-event",
        "merkle-batch-preseal failed: iota-relay-publish-error: status=500 Transaction execution failed due to issues with transaction inputs, please review the errors and try again:\n- Object ID 0x93e4c1ee3a81aa2815b2f23485885a37f6c97eb20d7e58458d8dcc4dce6ff880 Version 850727115 Digest 5fX2xzFeULF5XhHLu3iLNotiKiR5bu8CVwJC9j5X6GBa is not available for consumption, current version: 850727116",
        "merkle-batch-preseal",
        "execute-process",
    );
    assert_eq!(verdict, "process_fix");
    assert!(section.contains("gas/inputs") || section.contains("versión de gas"));
    assert!(!section.contains("err.cause"));
        assert!(!section.contains("Ajustar instrucción operador"));
        assert!(!section.contains("prompt_adjustment"));
        assert!(!section.contains("Causa de transporte"));
    }

    #[test]
    fn analyze_fracture_kaizen_dlt_object_lock_not_opaque() {
        let (verdict, _, section, unclassified) = analyze_fracture_kaizen(
            "route-domain-event",
        "merkle-batch-preseal failed: iota-relay-publish-error: status=500 Failed to sign transaction by a quorum of validators because one or more of its objects is reserved for another transaction. Other transactions locking these objects:\n- 7R6vWf14dsfmfGtQKJXAcjagG5G5phFMYwTKtvUCKfTX (stake 35.14)",
        "merkle-batch-preseal",
        "execute-process",
    );
    assert_eq!(verdict, "process_fix");
    assert!(!unclassified);
    assert!(section.contains("reservado"));
        assert!(section.contains("dlt_reanchor"));
        assert!(!section.contains("Ajustar instrucción operador"));
        assert!(!section.contains("prompt_adjustment"));
        assert!(!section.contains("Causa de transporte"));
        assert!(!section.contains("inputs permanentes"));
    }

    #[test]
    fn analyze_fracture_kaizen_prosthetic_exit3_not_unclassified() {
        let (verdict, _, section, unclassified) = analyze_fracture_kaizen(
            "kalma2-bridge",
        "mayeuta-llm/prótesis exit 3",
        "sse_chat_stream",
        "kalma2-bridge",
    );
    assert_eq!(verdict, "process_fix");
    assert!(!unclassified);
    assert!(section.contains("SDDIA_LLM_REQUIRE_INFER"));
    assert!(!section.contains("requiere laudo humano"));
    assert!(!section.contains("prompt_adjustment"));
        assert!(!section.contains("Ajustar instrucción operador"));
    }

    #[test]
    fn analyze_fracture_kaizen_generic_failed_not_prompt() {
        let (verdict, _, section, unclassified) = analyze_fracture_kaizen(
            "route-domain-event",
            "merkle-batch-preseal failed: unexplained-capsule-error",
            "merkle-batch-preseal",
        "execute-process",
    );
    assert_eq!(verdict, "process_fix");
    assert!(unclassified);
    assert!(section.contains("requiere laudo humano"));
        assert!(!section.contains("Ajustar instrucción operador"));
        assert!(!section.contains("prompt_adjustment"));
    }

    #[test]
    fn analyze_fracture_kaizen_workflow_scope_not_hook() {
        let (verdict, _, section, _) = analyze_fracture_kaizen(
            "delivery-close-cycle",
        "Publicación remota failed:\nrefusing to allow a Personal Access Token to create or update workflow\n`.github/workflows/sddia-index-qa.yml` without `workflow` scope",
        "Publicación remota",
        "execute-process",
    );
    assert!(!section.contains("Recursión o re-entrada"));
    assert!(!section.contains("Implementar guarda `SDDIA_HOOK_DELIVERY_CLOSE`"));
    assert!(section.contains("F-DCC-WORKFLOW-SCOPE"));
        assert!(section.contains("credential helper"));
        assert_eq!(verdict, "process_fix");
    }

    #[test]
    fn analyze_fracture_kaizen_head_sha_blank_not_hook() {
        let (verdict, _, section, _) = analyze_fracture_kaizen(
            "delivery-close-cycle",
        "no se pudo resolver pr_url desde gh; gh_stdout=; gh_stderr=pull request create failed: GraphQL: Head sha can't be blank, Base sha can't be blank, No commits between main and feat/lancedb-real-vector-memory, Head ref must be a branch (createPullRequest)",
        "Apertura en forja",
        "execute-process",
    );
    assert!(!section.contains("Recursión o re-entrada"));
    assert!(!section.contains("Implementar guarda `SDDIA_HOOK_DELIVERY_CLOSE`"));
    assert!(section.contains("Head sha can't be blank") || section.contains("Rama ausente"));
    assert_eq!(verdict, "process_fix");
}

#[test]
fn analyze_fracture_kaizen_snapshot_gitignore_not_head_sha() {
    let (verdict, _, section, _) = analyze_fracture_kaizen(
        "delivery-close-cycle",
        "[SNAPSHOT_DIRTY_SKIPPED] git add failed: Las siguientes rutas son ignoradas por uno de tus archivos .gitignore:\nSddIA/scripts/starter-kit/.SddIA/.dev",
        "Snapshot final",
        "execute-process",
    );
    assert_eq!(verdict, "process_fix");
    assert!(section.contains("F-DCC-SNAPSHOT-GITIGNORE") || section.contains(".gitignore"));
    assert!(!section.contains("Rama ausente"));
    assert!(!section.contains("Recursión o re-entrada"));
    assert!(!section.contains("escalado Kintsugi previo"));
}

#[test]
fn analyze_fracture_kaizen_snapshot_branch_exists_not_unclassified() {
    let trace = "[SNAPSHOT_BRANCH_CHECKOUT] fatal: una rama llamada 'fix/dcc-snapshot-missing-branch' ya existe";
    let (verdict, _, section, unclassified) = analyze_fracture_kaizen(
        "delivery-close-cycle",
        trace,
        "Snapshot final",
        "execute-process",
    );
    assert_eq!(verdict, "process_fix");
    assert!(!unclassified);
    assert!(section.contains("F-DCC-SNAPSHOT-BRANCH-EXISTS"));
    assert!(section.contains("show-ref") || section.contains("idempotente"));
    assert!(!section.contains("requiere laudo humano"));
}

#[test]
fn analyze_fracture_kaizen_snapshot_missing_branch_sibling_not_branch_exists() {
    let (_, _, section, _) = analyze_fracture_kaizen(
        "delivery-close-cycle",
        "fatal: argumento ambiguo 'feat/linear-hu-a-01-contract': revisión desconocida o ruta fuera del árbol de trabajo.",
        "Snapshot final",
        "execute-process",
    );
    assert!(!section.contains("F-DCC-SNAPSHOT-BRANCH-EXISTS"));
}

#[test]
fn analyze_fracture_kaizen_shell_executor_wasm_fallback_not_head_sha() {
    let (verdict, _, section, _) = analyze_fracture_kaizen(
        "delivery-close-cycle",
            "shell-executor wasm fallback marker",
            "Apertura en forja",
        "execute-process",
    );
    assert_eq!(verdict, "refactor_tool");
    assert!(section.contains("WASI") || section.contains("fallback nativo"));
    assert!(!section.contains("Head sha can't be blank"));
    assert!(!section.contains("Halt de Apertura"));
    assert!(!section.contains("Rama ausente"));
    assert!(!section.contains("no clasificada"));
    assert!(!section.contains("Auditar proceso"));
}

#[test]
fn analyze_fracture_kaizen_pr_title_metachar_not_hook() {
    let (verdict, _, section, _) = analyze_fracture_kaizen(
        "delivery-close-cycle",
        "[PR_BODY_METACHAR] arguments[3] contains forbidden shell metacharacters",
        "Apertura en forja",
        "execute-process",
    );
    assert_eq!(verdict, "process_fix");
    assert!(section.contains("argv") || section.contains("pr_title"));
    assert!(section.contains("F-DCC-PR-TITLE-METACHAR") || section.contains("PR_TITLE_METACHAR"));
    assert!(!section.contains("Recursión o re-entrada"));
    assert!(!section.contains("Auditar proceso"));
    assert!(!section.contains("no clasificada"));
    assert!(!section.contains("Implementar guarda `SDDIA_HOOK_DELIVERY_CLOSE`"));
}

#[test]
fn analyze_fracture_kaizen_bypass_new_norm() {
    let (verdict, _, section, unclassified) = analyze_fracture_kaizen(
        "feature",
        "operator used gh pr create",
        "delivery-close-cycle",
        "tekton",
    );
    assert_eq!(verdict, "process_fix");
    assert!(unclassified);
    assert!(!section.contains("Violación de jurisdicción"));
    assert!(!section.contains("new_norm"));
}

#[test]
fn analyze_fracture_kaizen_heartbeat_starvation() {
    let (verdict, _, section, _) = analyze_fracture_kaizen(
            "email-watcher",
            "Centinela email-watcher omitió 3 ciclos consecutivos de Daemon_Heartbeat (umbral=3). last_heartbeat=2026-08-30T07:51:47Z",
        "daemon-heartbeat-audit",
        "argos",
    );
    assert_eq!(verdict, "refactor_tool");
    assert!(section.contains("Inanición de `Daemon_Heartbeat`"));
    assert!(!section.contains("no clasificada"));
    assert!(!section.contains("Auditar proceso"));
    assert!(!section.contains("Recursión o re-entrada"));
}

#[test]
fn analyze_fracture_kaizen_heartbeat_not_from_action_name() {
    let (verdict, _, section, _) = analyze_fracture_kaizen(
            "email-watcher",
            "timeout in worker",
        "daemon-heartbeat-audit",
        "argos",
    );
    assert!(!section.contains("Inanición de `Daemon_Heartbeat`"));
    assert!(!section.contains("Lock de centinela"));
    assert_ne!(verdict, "refactor_tool");
}

#[test]
fn analyze_fracture_kaizen_orphan_lock_not_eda() {
    let (verdict, _, section, _) = analyze_fracture_kaizen(
            "email-watcher",
            "Centinela email-watcher lock huérfano: PID 13215 muerto. last_heartbeat=2026-09-06T06:12:04Z",
        "daemon-heartbeat-audit",
        "argos",
    );
    assert_eq!(verdict, "refactor_tool");
    assert!(section.contains("Lock de centinela") || section.contains("ciclo de vida"));
    assert!(!section.contains("Domain_Entity_Created"));
    assert!(!section.contains("audit-entity-eda-coverage --emit"));
    assert!(!section.contains("no clasificada"));
    assert!(!section.contains("Auditar proceso"));
}

#[test]
fn analyze_fracture_kaizen_genomic_orphan_still_eda() {
    let (verdict, _, section, _) = analyze_fracture_kaizen(
            "entity-manager",
            "Ruido de Sistema: orphan_count=2 sin Domain_Entity_Created; ejecutar audit-entity-eda-coverage",
            "entity-manager",
            "cerbero",
    );
    assert_eq!(verdict, "refactor_tool");
    assert!(section.contains("Domain_Entity_Created"));
    assert!(!section.contains("Lock de centinela"));
}

#[test]
fn upsert_replaces_placeholder() {
    let content = "## Mandato\n\nfoo\n\n## Conclusión Analítica y Propuesta Evolutiva\n\n_Pendiente de síntesis Mayeuta (Kintsugi async)._\n\n## Criterio\n\nbar\n";
    let section = "## Conclusión Analítica y Propuesta Evolutiva\n\n*(Síntesis Mayeuta — Kintsugi async)*\n";
    let out = upsert_fracture_kaizen_section(content, section);
    assert!(out.contains("*(Síntesis Mayeuta"));
    assert!(!out.contains("Pendiente de síntesis"));
    assert!(out.contains("## Mandato"));
    assert!(out.contains("## Criterio"));
}

#[test]
fn enrich_fracture_pbi_kaizen_e2e() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        setup_repo(repo);

        let inputs = json!({
            "process_name": "event-watcher",
        "error_trace": "colapsó el daemon pre-push hook",
        "agent_emitter": "event-watcher",
        "attempted_action": "delivery-close-cycle",
    });

        seed_open_fracture_pbi(repo, "event-watcher", "colapsó el daemon pre-push hook");

        let out = run(repo, &inputs).expect("enrich");
        assert_eq!(out.get("success"), Some(&json!(true)));
        assert_eq!(out.get("evolution_verdict"), Some(&json!("process_fix")));
        assert_eq!(out.get("unclassified"), Some(&json!(true)));

        let path = out
            .get("target_path")
            .and_then(|v| v.as_str())
            .expect("target_path");
        let content = fs::read_to_string(repo.join(path)).unwrap();
        assert!(content.contains("Síntesis Mayeuta"));
        assert!(!content.contains("Pendiente de síntesis Mayeuta"));
    }

    #[test]
    fn enrich_returns_no_target_without_pbi() {
        let tmp = tempfile::tempdir().expect("tempdir");
        setup_repo(tmp.path());
        let out = run(
            tmp.path(),
            &json!({
                "process_name": "x",
            "error_trace": "e",
            "agent_emitter": "a",
            "attempted_action": "b",
        }),
    )
    .expect("no_target");
    assert_eq!(out.get("reason"), Some(&json!("no_target")));
}

#[test]
fn enrich_finds_deduped_process_pbi_not_hash_path() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        setup_repo(repo);

        let second = json!({
            "process_name": "event-watcher",
        "error_trace": "Centinela event-watcher omitió 37 ciclos consecutivos de Daemon_Heartbeat (umbral=3). last_heartbeat=2026-07-16T16:08:11Z",
        "agent_emitter": "argos",
        "attempted_action": "daemon-heartbeat-audit",
    });

    seed_open_fracture_pbi(
        repo,
            "event-watcher",
            "Centinela event-watcher omitió 37 ciclos consecutivos de Daemon_Heartbeat (umbral=3). last_heartbeat=2026-07-16T16:08:11Z",
    );

    let out = run(repo, &second).expect("enrich deduped");
    assert_eq!(out.get("success"), Some(&json!(true)));
    let path = out.get("target_path").and_then(|v| v.as_str()).unwrap();
    let content = fs::read_to_string(repo.join(path)).unwrap();
    assert!(content.contains("Síntesis Mayeuta"));
}

fn list_orch_events(repo: &Path) -> Vec<Value> {
    common::list_ecsts_by_event_type(repo, "Fracture_Clarification_Requested")
}

#[test]
fn enrich_unclassified_emits_fracture_clarification_requested() {
    let (_fs, tmp) = common::fs_lab_tempdir();
    let repo = tmp.path();
    setup_repo(repo);

    let inputs = json!({
        "process_name": "route-domain-event",
            "error_trace": "test_trace_inedita_xyz unexplained-capsule-error",
            "agent_emitter": "execute-process",
        "attempted_action": "merkle-batch-preseal",
    });
    seed_open_fracture_pbi(
        repo,
        "route-domain-event",
            "test_trace_inedita_xyz unexplained-capsule-error",
        );
        let out = run(repo, &inputs).expect("enrich");
        assert_eq!(out.get("unclassified"), Some(&json!(true)));
        let files = list_orch_events(repo);
        assert_eq!(files.len(), 1);
        let ev = files[0].clone();
        assert_eq!(
            ev.get("event_type").and_then(|v| v.as_str()),
            Some("Fracture_Clarification_Requested")
        );
        let payload = ev.get("payload").and_then(|v| v.as_object()).unwrap();
        assert!(payload.contains_key("fracture_pbi_path"));
        assert!(payload.contains_key("process_name"));
        assert!(payload.contains_key("error_trace_hash"));
        assert_eq!(
            payload.get("error_trace_hash").and_then(|v| v.as_str()).unwrap().len(),
            12
        );
        let (ok, errors) = execute_process::engine::ecst_validation::validate_ecst_instance(
            &ev,
            Some(&execute_process::engine::ecst_validation::EventClassSchema {
                required: vec![
                    "fracture_pbi_path".into(),
                    "process_name".into(),
                    "error_trace_hash".into(),
                ],
                optional: vec![
                    "attempted_action".into(),
                    "agent_emitter".into(),
                    "correlation_id".into(),
                ],
                forbidden: vec![],
            }),
        );
        assert!(ok, "{errors:?}");
    }

    #[test]
    fn fracture_corpus_regression() {
        let catalog = shared_default_catalog();
        let cases: &[(&str, &str, &str, &str, &str, Option<&str>)] = &[
            (
                "4c01d65b972f",
            "delivery-close-cycle",
            "Publicación remota",
            "execute-process",
            "SddIA pre-push: SKIPPED (delivery-close-cycle guard)\n ! [rejected]        branch -> branch (non-fast-forward)\nerror: falló el empuje",
            Some("F-DCC-PUSH-NON-FAST-FORWARD"),
        ),
        (
            "d0cfd5b66ff1",
            "delivery-close-cycle",
            "Publicación remota",
            "execute-process",
            "fatal: Could not resolve host: github.com",
            Some("F-DCC-DNS-UNRESOLVED"),
        ),
        (
            "0c5268362b9a",
            "delivery-close-cycle",
            "Publicación remota",
            "execute-process",
            "SddIA pre-push: BLOCKED — evolution gate (--range --if-touched) failed",
            Some("F-DCC-HOOK-EVOL-OVERESCALATION"),
        ),
        (
            "01c9040df256",
            "delivery-close-cycle",
            "Apertura en forja",
            "execute-process",
            "gh_stderr=pull request create failed: GraphQL: Head sha can't be blank",
            Some("F-DCC-REMOTE-BRANCH-ABSENT"),
        ),
        (
            "6c0db1296181",
                "email-watcher",
                "daemon-heartbeat-audit",
            "argos",
            "Centinela email-watcher omitió 3 ciclos consecutivos de Daemon_Heartbeat (umbral=3). last_heartbeat=2026-08-30T07:51:47Z",
            Some("F-ARGOS-HEARTBEAT-STARVATION"),
        ),
        (
            "63c439de23d0",
                "telegram-watcher",
                "daemon-heartbeat-audit",
            "argos",
            "Centinela telegram-watcher omitió 11 ciclos consecutivos de Daemon_Heartbeat (umbral=3). last_heartbeat=2026-08-11T07:45:50Z",
            Some("F-ARGOS-HEARTBEAT-STARVATION"),
        ),
        (
            "60db1db67e49",
            "route-domain-event",
            "merkle-batch-preseal",
            "execute-process",
            "merkle-batch-preseal failed: iota-relay-publish-error: is not available for consumption, current version: 1",
            Some("F-DLT-GAS-VERSION"),
        ),
        (
            "ca3d901fdc9a-ola1",
            "delivery-close-cycle",
            "Snapshot final",
            "execute-process",
            "cápsula skill 'git-manager' no encontrada bajo SddIA/target",
            Some("F-DCC-LAB-BINARY-MISSING"),
        ),
        (
            "187079f2d82d",
            "delivery-close-cycle",
            "Snapshot final",
            "execute-process",
            "[SNAPSHOT_BRANCH_CHECKOUT] fatal: una rama llamada 'fix/dcc-snapshot-missing-branch' ya existe",
            Some("F-DCC-SNAPSHOT-BRANCH-EXISTS"),
        ),
        (
            "51dc7bdfd2fe",
            "delivery-close-cycle",
            "Snapshot final",
            "execute-process",
            "[SNAPSHOT_DIRTY_SKIPPED] hash_after == hash_before; snapshot no consolidó WIP",
            Some("F-DCC-SNAPSHOT-HASH-STUCK"),
        ),
        (
            "186c785103d8",
            "delivery-close-cycle",
            "Sello Presentación ECST",
            "execute-process",
            "pr_url obligatorio para Sello Presentación ECST (evita PullRequest_Presented incompleto → DLT Argos/IOTA)",
            Some("F-DCC-PR-URL-MISSING"),
        ),
    ];
    for (label, process, action, emitter, trace, expected_sig) in cases {
        let (verdict, _, section, unclassified) = analyze_fracture_kaizen_with_options(
            process,
            trace,
            action,
            emitter,
            None,
            Some(catalog),
        );
        assert!(!unclassified, "{label}: unclassified");
        assert!(
            section.contains(&format!("**Firma:** `{}`", expected_sig.unwrap())),
            "{label}: section missing firma"
        );
        assert!(!section.contains("sin escalado Kintsugi"), "{label}");
        if *label == "4c01d65b972f" {
            assert_eq!(verdict, "process_fix");
            assert!(!section.contains("Violación de jurisdicción"));
        }
        if *label == "6c0db1296181" || *label == "63c439de23d0" {
            assert_eq!(verdict, "refactor_tool");
        }
    }
}

#[test]
fn enrich_colaps_unclassified_emits_clarification() {
    let (_fs, tmp) = common::fs_lab_tempdir();
    let repo = tmp.path();
    setup_repo(repo);
    let inputs = json!({
            "process_name": "event-watcher",
            "error_trace": "colapsó el daemon pre-push hook",
        "agent_emitter": "event-watcher",
        "attempted_action": "delivery-close-cycle",
    });
        seed_open_fracture_pbi(repo, "event-watcher", "colapsó el daemon pre-push hook");
        let out = run(repo, &inputs).expect("enrich");
        assert_eq!(out.get("unclassified"), Some(&json!(true)));
        assert_eq!(list_orch_events(repo).len(), 1);
    }

    fn seed_open_fracture_pbi(repo: &Path, process_name: &str, error_trace: &str) {
        let hash = execute_process::core::fracture_pbi::fracture_trace_hash(error_trace);
        let process = execute_process::core::fracture_pbi::slugify_process_name(process_name);
        let name = execute_process::core::fracture_pbi::display_filename_fix(process_name, &hash);
        let body = format!(
            "---\ndocument_id: PBI-FIX-FRACTURE-{hash}\nfracture_hash: {hash}\nfracture_process: {process}\nstatus: abierto\n---\n\n## Conclusión Analítica y Propuesta Evolutiva\n\n_Pendiente de síntesis Mayeuta (Kintsugi async)._\n"
    );
    fs::write(repo.join("docs/todos/pending").join(name), body).unwrap();
}

fn write_pbi(repo: &Path, rel: &str) {
    let path = repo.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, "# pbi\n").unwrap();
}

#[test]
fn enrich_uses_repo_catalog_and_announces_load_fallback() {
        let distinct = tempfile::tempdir().expect("tempdir");
        let repo = distinct.path();
        setup_repo(repo);
        let catalog_path = repo.join("SddIA/core/fracture-signatures.json");
        fs::write(
            &catalog_path,
            r#"{"version":"1","signatures":[{"id":"F-KZ-REPO","consumers":["mayeuta"],"match":{"all":["kz-repo-token"]},"diagnosis":{"root_cause":"KZ-REPO-ROOT","verdict":"process_fix","proposal":"KZ-REPO-PROPOSAL-UNIQUE"}}]}"#,
        )
        .unwrap();
        let rel = "docs/todos/pending/kz-repo.md";
        write_pbi(repo, rel);
        let out = run(
            repo,
            &json!({
                "process_name": "delivery-close-cycle",
            "error_trace": "kz-repo-token",
            "agent_emitter": "execute-process",
            "attempted_action": "Publicación remota",
            "cumulo_pbi_path": rel,
        }),
    )
    .expect("enrich");
    let body = fs::read_to_string(repo.join(rel)).unwrap();
    assert!(body.contains("KZ-REPO-PROPOSAL-UNIQUE"));
    assert_eq!(
        out.get("message").and_then(|v| v.as_str()),
        Some("PBI enriquecido con síntesis Kaizen")
    );

        let missing = tempfile::tempdir().expect("tempdir");
        let repo = missing.path();
        setup_repo(repo);
        let rel = "docs/todos/pending/kz-default.md";
        write_pbi(repo, rel);
        let trace = "SddIA pre-push: BLOCKED — delivery-close-cycle failed for feat/x";
        let out = run(
            repo,
            &json!({
                "process_name": "delivery-close-cycle",
            "error_trace": trace,
            "agent_emitter": "execute-process",
            "attempted_action": "Publicación remota",
            "cumulo_pbi_path": rel,
        }),
    )
    .expect("enrich");
    let body = fs::read_to_string(repo.join(rel)).unwrap();
    assert!(body.contains("Recursión o re-entrada"));
    assert_eq!(out.get("evolution_verdict").and_then(|v| v.as_str()), Some("refactor_tool"));

        let broken = tempfile::tempdir().expect("tempdir");
        let repo = broken.path();
        setup_repo(repo);
        fs::write(repo.join("SddIA/core/fracture-signatures.json"), "{").unwrap();
        let rel = "docs/todos/pending/kz-broken.md";
        write_pbi(repo, rel);
        let out = run(
            repo,
            &json!({
                "process_name": "delivery-close-cycle",
            "error_trace": trace,
            "agent_emitter": "execute-process",
            "attempted_action": "Publicación remota",
            "cumulo_pbi_path": rel,
        }),
    )
    .expect("enrich");
    let message = out.get("message").and_then(|v| v.as_str()).unwrap_or("");
    assert!(message.contains("catálogo por defecto"), "{message}");
    let body = fs::read_to_string(repo.join(rel)).unwrap();
    assert!(body.contains("Recursión o re-entrada"));
}
