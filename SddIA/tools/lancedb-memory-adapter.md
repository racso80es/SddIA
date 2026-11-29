---
capabilities:
- lancedb_memory_adapter
- capsule-json-io
context: ecosystem-evolution
contract: tools-contract v1.5.0
domain_origin: SddIA
hash_signature: sha256:e450f74052c78ca1d77058c54b044cfcc3b09bbbbb6af843a7f1aabc29f501e1
implementation_path_ref: SddIA/tools/lancedb-memory-adapter
name: lancedb-memory-adapter
outputs:
- success: boolean
- exitCode: integer
- message: string
- result: object
provides:
- contract: memory.evolution_store
  id: memory:evolution-store
  version: 1.0.0
- contract: memory.pref_vector
  id: memory:pref-vector
  version: 1.0.0
- contract: memory.thought_graph
  id: memory:thought-graph
  version: 1.0.0
source_sha256: sha256:d058806fc920f8ebd8b224b20b722eef34d7726e06669bfdb6ce025ca88ff5d5
uuid: 7a4e91c2-3b5d-4f8a-9c1e-6d2f8b0a4c71
version: 1.0.0
---

# lancedb-memory-adapter

## Propósito

Proveedor unificado LanceDB para `memory:evolution-store`, `memory:pref_vector`, `memory:thought_graph` (crate en `implementation_path_ref`).

## Operación

Invocado vía DI desde `execute-process`; sin embedding `lancedb` en el orquestador.
