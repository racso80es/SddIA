---
uuid: "5fc8293d-d853-4b20-8387-b039c9eb5438"
name: "vector-memory-indexed"
version: "1.1.0"
contract: "events-contract v1.1.0"
event_family: "domain"
event_type: "Vector_Memory_Indexed"
context: "ecosystem-evolution"
capabilities:
  - "vector_memory_indexed"
hash_signature: "sha256:d5e87e8e758a87b5fe51ce5cf8ed3867f7921310790d663617b3cfe99efe217d"
---

# Event: Vector_Memory_Indexed

Registro vectorial indexado en LanceDB tras captura epigenética o chunk semántico.

## Payload ECST

### REQUIRED
- `record_id`
- `store_path`
- `record_class`

### OPTIONAL
- `polarity`
- `embedding_dim`
- `operational_metadata`

### FORBIDDEN
- `secrets`
- `api_keys`

## Emisores autorizados

- `memory-evolution-ingest`

## Auditoría DLT

`dlt_audit_scope: local_only`.

## Suscripciones

Ver `SddIA/core/event-domain-subscriptions.json` → clave `Vector_Memory_Indexed`.
