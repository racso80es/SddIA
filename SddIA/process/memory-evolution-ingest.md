---
context: ecosystem-evolution
contract: process-contract v1.4.0
hash_signature: "sha256:ddcf2b82dec55c9e0982d43b248d3c7795f68712d02a68edc8a30680eb5fd92d"
inputs:
- 'event_uri: Token lógico EventUri resuelto por EventManagerPort (eda://{family}/{event_id})'
minteo_maximo: null
name: memory-evolution-ingest
outputs:
- ingest_result: Registro EvolutionEvent persistido o skip idempotente
phases:
- delegates_to:
  - agent:cumulo
  intent: Leer evento domain Telemetry_Captured; capturar EvolutionEvent; persistir vía puerto EvolutionIngestPort → tool:lancedb-memory-adapter ({paths.lancedbStore}); publicar Vector_Memory_Indexed tras indexación exitosa; sellar delivery_state.
  name: Ingesta evolution
  requires_capability:
  - contract: fs.persist
    id: fs:persist
    version: '>=1.0.0'
  id: ingesta_evolution
porcentaje_de_exito: null
uuid: eb50d05d-c8d8-4cb7-a7ed-4d296971cbe2
version: 2.1.0
workspace_template: .SddIA/workspaces/{process_name}/{execution_id}/
---

# memory-evolution-ingest

## Propósito

Suscriptor de `Domain_Entity_Telemetry_Captured` (fan-out `route-domain`). Indexa el snapshot de ejecución en el store evolution vía puerto DI `EvolutionIngestPort` → `tool:lancedb-memory-adapter` (`{paths.lancedbStore}`; adapter `lancedb_evolution_repo`). No persiste JSON SSOT paralelo bajo `.SddIA/vector_store/evolution/`.

Tras indexación exitosa (no skip `already_indexed` / `event_type_mismatch`), el runtime publica ECST `Vector_Memory_Indexed` con `emitter_agent: memory-evolution-ingest` y payload canónico (`record_id`, `store_path`, `record_class: evolution`). La cápsula permanece storage puro (sin EventManagerPort). Fail-soft: fallo de publish no tumba el ingest ni Self-Healing.

## Operación

Invocación vía `./sddia-run.sh --process memory-evolution-ingest`; fases en frontmatter YAML.

Runtime nativo: `memory_evolution_ingest_core` en `execute-process` (despacho fractal + invocación directa del proceso).

```bash
./sddia-run.sh --process memory-evolution-ingest \
  --inputs '{"event_uri":"eda://domain/<event_id>"}'
```

Idempotencia por `origin_stimulus.event_id`. Fail-soft hacia Radamanto (no tumba Self-Healing).
