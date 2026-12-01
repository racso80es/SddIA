---
feature_name: aut-140-refine-item-dto
created: "2026-12-01"
process: bug-fix
phase: execution
branch_name: fix/aut-140-refine-item-dto
persist_ref: docs/fixes/aut-140-refine-item-dto
tracker_ref: AUT-140
execution_id: "e1630dfd-421d-4755-813c-601bf9570256"
agent: tekton
verdict: ok
---

# Execution — AUT-140

## Oráculos ejecutados

| Check | Resultado |
|-------|-----------|
| `cargo test -p sddia-io --lib aut140_` | ok (1) |
| `cargo test -p execute-process --lib aut140_` | ok (5) |
| `cargo test -p execute-process --lib aut139_` | ok (4) |
| `sddia-qa verify-contracts-parity --json` (binario debug post-rebuild) | `ok: true`, `checked_schemas: 5` |

## Nota MCP `run_check`

La primera invocación de `sddia-qa` vía MCP usó el binario **release** stale (`checked_schemas: 3`). Tras `cargo build -p sddia-qa` (debug), la paridad con 5 schemas (incluye refine-input/output) quedó verde. Cargo no está en allowlist gobernada de `run_check`; rebuild local necesario para el oráculo.

## Evidencia de comportamiento

- Erosión testigo T-136/T-137 → `assert_evidence_preserved` Err.
- Reinyección locked → Ok.
- Inyección `AUT-147` (T-146-token) → Err injected.
- `RefineOutputDto` con `locked_evidence` → `CONTRACT_FORBIDDEN_FIELD`.

## Pendiente Argos / delivery

- `validacion.md` (Argos)
- Evolution + delivery-close / PR en rama `fix/aut-140-refine-item-dto`
- Opcional: reforge `hash_signature` de `mayeuta.md` vía entity-manager

## Veredicto Tekton

**ok** — código y artefactos materializados; regresión unitaria verde; listo para Argos.
