---
feature_name: aut-194-ppr-presented-dedupe-no-poison-on-fail
created: "2026-12-07"
process: bug-fix
phase: execution
branch_name: fix/aut-194-ppr-presented-dedupe-no-poison-on-fail
persist_ref: docs/fixes/aut-194-ppr-presented-dedupe-no-poison-on-fail
document_id: PBI-CORE-PPR-PRESENTED-DEDUPE-NO-POISON-ON-FAIL
tracker_ref: AUT-194
execution_id: "b756e8dc-0eab-401c-ad08-be0cf4641512"
agent: tekton
verdict: ok
phases_closed:
  - H1
  - H2
  - H3
  - H4
---

# Execution — AUT-194

## Qué se hizo

H1–H4 en `SddIA/engine/execute-process/src/engine/route_domain_core.rs` según `plan.md`/`spec.md`: release condicional de lápida PPR dedupe, auto-sanado en `Local_QA_Requested` ante atestación ausente/caducada/perfil insuficiente, vacunas `ppr_dedupe` T1–T7 y regresión `adu_ca3`/`adu_ca4`.

## Oráculos

| Comando | Resultado |
|---------|-----------|
| `sddia-qa run-cargo-test -- -p execute-process --lib ppr_dedupe` | 7/7 ok |
| `sddia-qa run-cargo-test -- -p execute-process --lib adu_ca3` | ok |
| `sddia-qa verify-compiled-capsules --json` | `success: true`, `binary_count == crate_count == 41`, `stale_count: 0`, `missing_count: 0` |

Rebuild: `cargo build --release -p execute-process -p sddia-qa`; resello `execute-process --seal-capsules` (`write_genome: false`, `write_witness: true`).

## AC mapping

| AC | Estado |
|----|--------|
| AC-1 | ok |
| AC-2 | ok |
| AC-3 | ok |
| AC-4 | ok |

## Veredicto Tekton

**ok** — resume `bug-fix` con ejecución desbloqueada (KA-TOR-01 limpio).