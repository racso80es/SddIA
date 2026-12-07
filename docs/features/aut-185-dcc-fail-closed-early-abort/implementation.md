---
feature_name: aut-185-dcc-fail-closed-early-abort
created: "2026-12-07"
process: feature
purpose: Materialización Tekton — corte temprano fail-closed en delivery_close::run (AUT-185)
branch_name: feat/aut-185-dcc-fail-closed-early-abort
persist_ref: docs/features/aut-185-dcc-fail-closed-early-abort
tracker_ref: AUT-185
document_id: PBI-CORE-DCC-FAIL-CLOSED-EARLY-ABORT
execution_id: "2bcf6dda-24f1-495a-91a3-fb716b922da3"
agent: tekton
phase: Ejecución
status: implemented
norm_ref: features-documentation-pattern
---

# Implementation — aut-185-dcc-fail-closed-early-abort (`AUT-185`)

## Resumen

Halt tipado unificado en `delivery_close::run`: cualquier aduana pre-remote en `blocked`/`failed` aborta el bucle; fases restantes `skipped` con reason determinista. Suite/push conservan `prior_push_not_ok`.

## Cambios

| Path | Cambio |
|------|--------|
| `SddIA/engine/execute-process/src/engine/delivery_close.rs` | `halt_reason: Option<String>`; helpers `dcc_pre_remote_phase` / `dcc_early_abort_reason` / `dcc_skip_report` / `dcc_halt_reason_after_phase` / `dcc_run_halt_wire`; vacunas AC-1..AC-4 |
| `SddIA/library/codexes/codex-software-engineering/process/delivery-close-cycle.md` | Nota operativa fail-closed AUT-185; **sin** mutar `phases[]` ni `hash_signature` |
| `docs/features/aut-185-dcc-fail-closed-early-abort/oracle-red.log` | Ola 0 rojo documentado |

## Wire de control

1. Si `halt_reason` ya set → `dcc_skip_report` (0 `execute_phase`).
2. Tras fase: si terminal (`failed`\|`blocked`):
   - pre-remote ≠ suite → `prior_aduana_not_ok:<phase_name>`
   - `Gate suite pre-PR` / `Publicación remota` → `prior_push_not_ok`
   - post-push → no halt

## Fuera de alcance (respetado)

- Reordenar/renombrar fases del códice
- Semántica de handlers de aduana / AUT-143 / suppressions / EDA nuevos
- Semillas `docs/todos/` (solo Cumulo)
