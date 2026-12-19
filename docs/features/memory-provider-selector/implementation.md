---
feature_name: memory-provider-selector
created: "2026-12-19"
updated: "2026-12-19"
process: feature
purpose: Registro de implementación — selector memory.provider / SDDIA_MEMORY_PROVIDER (AUT-300)
branch_name: feat/memory-provider-selector
persist_ref: docs/features/memory-provider-selector
pbi_ref: AUT-300
tracker_ref: AUT-300
document_id: PBI-MEM-02
execution_id: "17eedbda-914f-4e89-9975-098d7a3d4ae9"
phase: ide-implementation
status: implemented-pre-resume
---

# Implementación — memory-provider-selector (`AUT-300`)

## Alcance materializado

| Artefacto | Acción |
|-----------|--------|
| `SddIA/engine/execute-process/src/engine/memory_provider_resolve.rs` | **Nuevo** — `resolve_memory_tool_id`, precedencia MAN-36, fallback `load_binding_rows`, parser bóveda con claves `memory.provider` |
| `SddIA/engine/execute-process/src/engine/mod.rs` | `mod memory_provider_resolve` |
| `memory_evolution_ingest_core.rs` | Cutover `CAP_EVOLUTION_STORE`; errores genéricos |
| `handlers/user_preference.rs` | Cutover `CAP_PREF_VECTOR`; `invoke_memory_prefs` |
| `handlers/aiua_stimulus.rs` | Cutover `CAP_THOUGHT_GRAPH` |
| `.dev/.env.example` | Bloque comentado `SDDIA_MEMORY_PROVIDER` / `memory.provider` |
| Tests `memory_provider_resolve::tests` | Precedencia AC-2, oráculo AC-1 fuera de `#[cfg(test)]` |

## Sin tocar

`sddia-io` (0 diff), `sddia-core/src/ports/cognitive_memory/*` (puerto MEM-01 ya en `main`), genoma, DA-2.

## Invariantes

- AC-1: cero literales adapter en superficie productiva de los tres call-sites (oráculo unitario).
- AC-3: default solo en `SddIA/core/capability-bindings.md`.
- AC-4: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` tras sellado.

## Evidencia

`oracle-green.log`, `run-dcc-pre-pr-validation-suite.sh` exit 0.