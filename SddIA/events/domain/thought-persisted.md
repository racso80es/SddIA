---
uuid: "612a8b69-23fc-48d0-950e-28722ab084b9"
name: "thought-persisted"
version: "1.1.0"
contract: "events-contract v1.1.0"
event_family: "domain"
event_type: "Thought_Persisted"
context: "ecosystem-evolution"
capabilities:
  - "thought_persisted"
hash_signature: "sha256:7e58d1ddc6a0df3c57f5c878d68e689ffb52c5f16314885b2939bddaaf98f454"
---

# Event: Thought_Persisted

Mutación persistida en grafo de pensamiento espacial tras `thought.store` exitoso en el orquestador Aiúa.

## Payload ECST

### REQUIRED
- `node_id`
- `parent_id`
- `status`
- `store_path`

### OPTIONAL
- `embedding_dim`
- `similarity_score`

### FORBIDDEN
- `biological_vertex_output`

## Emisores autorizados

- `aiua-stimulus-processing`

## Auditoría DLT

`dlt_audit_scope: local_only`.

## Suscripciones

Ver `SddIA/core/event-domain-subscriptions.json` → clave `Thought_Persisted`.
