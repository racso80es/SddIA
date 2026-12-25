---
feature_name: aut-344
created: "2026-12-25"
process: bug-fix
phase: execution
branch_name: fix/aut-344
persist_ref: docs/fixes/aut-344
pbi_ref: AUT-344
tracker_ref: AUT-344
execution_id: "0551f3c4-4c4f-463a-88f5-cb00961e0e86"
agent: tekton
status: executed
verdict: ok
phases_closed:
  - t0_ola0_red
  - t1_slug_persist_hydrate
  - t2_resume_exempt_seeds
  - t3_no_apto_blocks_dcc
  - t4_verify_close
---

# Ejecución — AUT-344

## t0_ola0_red

Estado: done. Evidencia en `docs/fixes/aut-344/oracle-red.log`.

## t1_slug_persist_hydrate

Estado: done. Persistencia, snapshot sync, hydrate en `run_resume` y ambos `run_generic`.

## t2_resume_exempt_seeds

Estado: done. Waiver `feature_name` / `refactor_goal`+`refined_constraints` con workspace init.

## t3_no_apto_blocks_dcc

Estado: done. Predicado D7 (`lifecycle_phase_action.rs`) y barrera D8 en `executor.rs` (`reason=validation_no_apto`). **P7 «Cero Engorde»:** sin mutación de `phase_capsules.rs`; D9 de spec sustituido por D7+D8 en el árbol commiteado `a383977c`.

**Evidencia AC-5 en vivo (EXEC `0551f3c4-…`):** `execution-status` y fase `Cierre de entrega` con `blocking_findings: ["friction_id:validacion_not_apto", "reason:validation_no_apto"]`; **0** commits `snapshot`/`evolution` espurios antes del bloqueo.

## t4_verify_close

Estado: done. Evidencia vigente en `oracle-green.log` (sesión remediación docs 2026-12-25).

## Oráculos

| Oráculo | Resultado |
|---------|-----------|
| Vacunas `aut344_` (filtro `--lib aut344_`) | **11 passed / 0 failed** (`RUSTFLAGS=-Dwarnings`) |
| Regresión `aut237_` | 6 passed |
| Regresión `aut279_` | 4 passed |
| Regresión `aut288_` | 1 passed |
| Regresión `aut75_argos` | 2 passed |
| Regresión `aut290_resume` | 1 passed |
| Suite `--lib` sin filtro | 1225 passed; 125 failed (E2E fuera de alcance; no `sddia-aduana`) |
| KA-TOR-01 `verify-compiled-capsules` | `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `profiles_checked: ["release", "debug"]`, `success: true` |
| Resello post-test | no requerido (`stale_count: 0`) |

## Veredicto

**ok** — motor P7 en `a383977c`; oráculos `aut344_` y regresión citada verdes; KA-TOR-01 por invariante. `validacion.md` permanece en manos de Argos (`NO_APTO` hasta re-verificación gobernada).