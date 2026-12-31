---
process: bug-fix
tracker_ref: AUT-365
execution_id: "12ef72dc-f4d3-4b0a-8a1f-000a4bec55c7"
branch_name: fix/aut-365
---

# Implementación — AUT-365

## Cambios de producto

1. **`execution_telemetry_contracts.rs`**: variante aditiva `AgentVerdictBlocked`; literales `gate-entity-no-anemia failed` y `SNAPSHOT_DIRTY_SKIPPED`; `normalize_friction_prose` (markdown, viñetas, DA-2, 200 chars); `classify_agent_prose` en fallback del mapper (precedencia P2 → `KaTor01Drift`).
2. **`execution_telemetry_build.rs`**: `normalize_friction_raw_message` en rama `message` de `extract_raw_codes` con extracción de token canónico.
3. **`sddia.process.execution-telemetry.schema.json`**: token `AGENT_VERDICT_BLOCKED` antes de `UNCLASSIFIED`.

## Fuera de alcance (spec D8)

Sin cambios en emisores `execute-process` / Argos / PPR; sin mutaciones en `sddia-core`.

## Reparación

El paso headless de Diseño truncó `execution_telemetry_contracts.rs`; Tekton restauró desde `main` y reaplicó el parche quirúrgico.