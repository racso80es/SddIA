---
feature_name: aut-252-dcc-stdout-sha-prefix-leak
created: "2026-12-15"
process: bug-fix
phase: execution
branch_name: fix/aut-252-dcc-stdout-sha-prefix-leak
persist_ref: docs/fixes/aut-252-dcc-stdout-sha-prefix-leak
tracker_ref: AUT-252
document_id: PBI-CORE-DCC-STDOUT-SHA-PREFIX-LEAK
agent: tekton
verdict: ok
status: forge-complete
execution_id: "6048956a-59fb-4034-b9d8-8f5e0e5aa493"
phases_closed:
  - id: f1-silent-stdio
    status: done
  - id: f2-vaccine-lib
    status: done
  - id: f3-ac2-inventory
    status: done
  - id: ac4-release-seal-kator
    status: done
---

# Execution — AUT-252

## Invocaciones

1. `SDDIA_ALLOW_STALE_RUNTIME=0 ./sddia-run.sh --process bug-fix --inputs-file /tmp/aut252_bugfix_inputs.json` — `execution_id` `6048956a-59fb-4034-b9d8-8f5e0e5aa493`, rama `fix/aut-252-dcc-stdout-sha-prefix-leak`. Diseño `executed`. La fase Ejecución del runtime MCP cerró el código y la vacuna, y dejó AC-4 al operador (Cerbero no admite `cargo` ni `execute-process` en `run_check`).
2. Operador Tekton, mismo `execution_id`: release, sellado, `--lib` y KA-TOR-01.

## Oráculos

| Oráculo | Resultado |
|---------|-----------|
| `cargo test -p execute-process --lib -- aut252_impact_assessment_origin_ref_spec_silent_stdio` | ok — 1 passed, 0 failed |
| `cargo test -p execute-process --lib` (corrida paralela) | 1245 passed, 1 failed, 1 ignored. Fallo `aut235_persist_ref_absolute_input_relativized_with_binding` (cápsula `git-manager` ausente en temp repo). El mismo test aislado: ok. Carrera de `SDDIA_LAB_SKIP_GIT` ajena a AUT-252. |
| `cargo test -p execute-process --lib -- --test-threads=1` | ok — 1246 passed, 0 failed, 1 ignored |
| `RUSTFLAGS="-D warnings" CARGO_TARGET_DIR=SddIA/target cargo build --release -p execute-process -p sddia-qa` | ok — release finished |
| `execute-process --seal-capsules` (`execute-process`, `sddia-qa`, `write_genome: false`, `write_witness: true`) | ok — `count_ok: 2`, `count_err: 0` |
| `sddia-qa verify-compiled-capsules --json` | ok — `binary_count: 41`, `crate_count: 41`, `stale_count: 0`, `missing_count: 0`, `success: true` |

## AC

| ID | Cierre |
|----|--------|
| AC-1 | `remote_tracking_ref_exists` usa `Stdio::null` en stdout y stderr |
| AC-2 | Única `.status()` productiva del camino DCC en `phase_capsules.rs` es ese helper |
| AC-3 | Test `aut252_impact_assessment_origin_ref_spec_silent_stdio`: `ref_spec` `origin/main...HEAD` y fallback `main...HEAD`; stdout padre sin SHA-40 |
| AC-4 | KA-TOR-01 verde tras release acotado y sellado |
