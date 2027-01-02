---
feature_name: aut-383
process: bug-fix
phase: execution
agent: tekton
execution_id: "31979b96-f645-4443-bf33-7645b52b119f"
persist_ref: docs/fixes/aut-383
branch_name: fix/aut-383
pbi_ref: AUT-383
---

# Implementation — AUT-383

## Cambios (producto)

| Ruta piloto | Cambio |
|-------------|--------|
| `SddIA/engine/execute-process/src/engine/pull_request_review.rs` | `ensure_ppr_attestation_before_handoff`: localiza «Veredicto y bloqueo», `promote_ppr_verdict_after_veredicto`, `try_write_from_ppr` fail-closed, idempotencia si atestación en disco; expone `phase_reports` en `state` antes del emisor. |
| `SddIA/engine/execute-process/src/engine/residual_runner.rs` | Antes de `execute_phase` de «Handoff materialización» (PPR): invoca el helper; en `Err` empuja report `blocked` `ppr-handoff-accept-pr` y `continue` sin despachar `accept-pr`. Hook post-Veredicto y cierre L1637 sin cambios de contrato. |
| `SddIA/engine/execute-process/tests/aut383_ppr_attestation_order.rs` | Seis tests `aut383_*` (happy path, resume, fail-closed, coherence, try_write Err). |

## AC mapping (implementado)

- **AC-1/AC-2**: orden pre-Handoff + bloqueo si `try_write` falla tras promote.
- **AC-3**: sin llamadas nuevas a emisores EDA.
- **AC-4**: suite integración `aut383_`.
- **AC-5**: solo `execute-process`; P7 `--lib aut354_ac3_p7_line_budget` verde en debug.

## Fuera de alcance respetado

Sin cambios en `sddia-core/`, `sddia-io/`, genoma, handlers nuevos ni deps `Cargo.toml`.
