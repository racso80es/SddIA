---
feature_name: aut-363
created: "2026-12-30"
process: bug-fix
branch_name: fix/aut-363
persist_ref: docs/fixes/aut-363
tracker_ref: AUT-363
pbi_ref: AUT-363
execution_id: "cadad624-ecf8-4b28-a07f-25d22a16c3fd"
agent: tekton
status: executed
effort_est: XS
value_class: BLINDAJE
---

# Spec — AUT-363: diagnóstico explícito refine_gate ante verdict no-`refined`

## Problema

Mayeuta / runtime legacy puede emitir `verdict: ok` en `refine_output.json` / `verdict.json`. El handler copiaba el literal, `wants_refined` fallaba y devolvía `needs_clarification` **sin** explicar `verdict_kind`, `dor_ok` ni cardinal de `open_questions`.

## AC

| ID | Criterio |
|----|----------|
| AC-1 | Solo el literal `refined` habilita sellado; alias (`ok`, etc.) fuerzan `needs_clarification` con mensaje `refine_gate: verdict literal debe ser…`. |
| AC-2 | Respuesta `needs_clarification` incluye objeto `refine_gate` (`verdict_kind`, `dor_ok`, `open_questions_len`) y línea resumen en `open_questions`. |
| AC-3 | `sddia.agent.refine-output.schema.json` restringe `verdict` a enum `refined` \| `needs_clarification`; validación `sddia-io` rechaza otros valores en `validate_data_against_schema`. |
| AC-4 | `kalma2-agent-runtime-cursor.py` prohíbe alias `ok` en handoff refine-item. |
| AC-5 | `verify-contracts-parity` verde para `sddia.agent.refine-output@1.0.0` (catálogo línea 168). |

## Alcance

- `refine_item/run.rs` (~gate post-DoR).
- `SddIA/contracts/sddia.agent.refine-output.schema.json`.
- `sddia-io/src/validate.rs`.
- `kalma2-agent-runtime-cursor.py` (prompt handoff).