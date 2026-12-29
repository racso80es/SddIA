---
uuid: "7a4e91c2-3b5d-4f8a-9c1e-6d2f8b0a4c71"
name: "lancedb-memory-adapter"
version: "1.2.0"
contract: "tools-contract v1.5.0"
domain_origin: "SddIA"
context: "ecosystem-evolution"
capabilities:
  - "lancedb_memory_adapter"
  - "capsule-json-io"
provides:
  - id: "memory:evolution-store"
    contract: "memory.evolution_store"
    version: "1.0.0"
  - id: "memory:pref-vector"
    contract: "memory.pref_vector"
    version: "1.0.0"
  - id: "memory:thought-graph"
    contract: "memory.thought_graph"
    version: "1.0.0"
outputs:
  - success: boolean
  - exitCode: integer
  - message: string
  - result: object
hash_signature: "sha256:7b86006a035f70ed8e02500fcde78465a09620122ca80c31bebdde9144335726"
implementation_path_ref: "SddIA/tools/lancedb-memory-adapter"
---

# lancedb-memory-adapter

## Propósito

Proveedor unificado LanceDB para `memory:evolution-store`, `memory:pref_vector`, `memory:thought_graph` (crate en `implementation_path_ref`).

## Operación

Invocado vía DI desde `execute-process`; sin embedding `lancedb` en el orquestador.

`store.embedding_status` y `evolution.compact_versions` se despachan antes de resolver el embedder (status lectura RO; compact abre repos en modo mantenimiento sin puerto). El resto de ops resuelve el puerto de embeddings fail-closed.

## Ops evolution (M4)

| Op | Efecto |
|----|--------|
| `evolution.compact_versions` | Compacta/prunea versiones. Request `table` ∈ `{evolution, memory_atoms, thought_graph_collection, all}`. Omitido → `evolution` (compat AUT-304). `all` compacta las tres en ese orden. Tabla desconocida → error. El nombre de op se conserva. |
| `evolution.import_legacy` | Import JSON legado relativo (`legacy_json_rel` o `{vectorStore}/evolution`); origen retenido. Resultado: `imported_count` (inserciones nuevas) y `skipped_count` (ids ya indexados; no reescribe). |
| `evolution.ingest_telemetry` | Alta idempotente en `evolution`. Alta nueva y `already_indexed` reportan `embedding_model` y `embedding_dim` del `descriptor()` activo. |
| `reindex` | Reindexa sellos. Request `table` obligatorio (`evolution\|memory_atoms\|thought_graph_collection\|user_preferences\|all`); `dry_run` bool opcional (default `false`). `all` recorre las cuatro tablas físicas; tabla ausente → `skipped: true`. |
| `store.embedding_status` | Lectura RO de sellos por tabla. Request: `operation`, `repository_path`. Resultado `tables[]` con `{table, present, row_count, embedding_model, embedding_dim, embedding_homogeneous}`. Store ausente → `tables: []`. Tabla vacía → modelo/dim `null`. 0 KNN; 0 mutación; 0 rutas absolutas. |
