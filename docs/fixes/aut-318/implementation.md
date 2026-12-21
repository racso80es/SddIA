---
feature_name: aut-318
created: "2026-12-21"
process: bug-fix
phase: execution
branch_name: fix/aut-318
persist_ref: docs/fixes/aut-318
pbi_ref: AUT-318
execution_id: "5bd705b4-643c-40fb-ae82-fa3abb4fae48"
agent: tekton
---

# Implementation — AUT-318

## Cambio (F1)

Único archivo de código: `SddIA/engine/execute-process/tests/dlt_telemetry.rs`.

En `write_min_repo`:

1. Añadido a `cumulo.paths.json`:

```json
"capability_di": {
  "bindings": "SddIA/core/capability-bindings.md"
}
```

2. Seed inline mínimo de `SddIA/core/capability-bindings.md` con fila:
   - `memory:evolution-store` → `tool:lancedb-memory-adapter` (`provider_version: ">=1.0.0"`).

Sin tocar sddia-core, sddia-io, lancedb-memory-adapter, resolve productivo, ni env overrides (`SDDIA_LAB_SKIP_CAPABILITY_DI` / `SDDIA_MEMORY_PROVIDER`). Sin `#[ignore]`.

## AC

| ID | Estado |
|----|--------|
| AC-1 | OK — `capability_di.bindings` presente |
| AC-2 | OK — MD con fila evolution-store |
| AC-3 | OK — Ola 1: 2/2 `fractal_fanout_*` verdes |
| AC-4 | OK — diff código solo `tests/dlt_telemetry.rs` |
| AC-5 | OK — sin ignore / skip DI |

## Evidencia

- Ola 0: `docs/fixes/aut-318/oracle-red.log` (`memory-evolution-ingest: failed`)
- Ola 1: `docs/fixes/aut-318/oracle-green.log` (2 passed)
