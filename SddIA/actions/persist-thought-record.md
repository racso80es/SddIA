---
uuid: "a37f9f1d-8f2a-441f-9357-776d65553362"
name: "persist-thought-record"
version: "1.2.0"
contract: "actions-contract v1.3.0"
context: "ecosystem-evolution"
capabilities:
  - "persist_thought_record"
inputs:
  - "prompt": "string; obligatorio; estímulo"
  - "response_text": "string; obligatorio; texto del LLM"
  - "metadata": "object; opcional; default {status: ACTIVE}"
outputs:
  - "success": "boolean"
  - "thought_id": "string; node_id SHA-256"
  - "persisted": "boolean"
hash_signature: "sha256:4532327632c2f7e44115149bb745a0f827dc9aa61e196ec91f9f45ac259f0595"
minteo_maximo: null
porcentaje_de_exito: null
---

# Acción: persist-thought-record

## 1. Propósito

Persistir el par estímulo/respuesta en el grafo de pensamiento vía cápsula DI. Tras `thought.store` exitoso, el handler nativo **sí** publica ECST `Thought_Persisted` con emisor autorizado `aiua-stimulus-processing` (paridad AUT-119: emisión post-cápsula en orquestador).

## 2. Orquestación

Handler nativo `handlers::aiua_stimulus::persist_thought_record`.

### Paso 1 — Store (`tool:lancedb-memory-adapter` / selector MEM-02)

`content` = `stimulus:\n{prompt}\n\nresponse:\n{response_text}`.

```json
{
  "operation": "thought.store",
  "content": "<content>",
  "metadata": "<metadata|{status: ACTIVE}>",
  "repository_path": "<repository_path resuelta por Cúmulo>"
}
```

- Abortar si `success` es `false` o `exitCode != 0`.
- `thought_id` ← `result.node_id`.

### Paso 2 — Emitir `Thought_Persisted` (handler nativo)

Tras store exitoso el orquestador publica ECST domain `Thought_Persisted` (`emitter_agent: aiua-stimulus-processing`) con payload REQUIRED (`node_id`, `parent_id`, `status`, `store_path`). Fail-soft: fallo de publish no revierte el store.

### Paso 3 — Cierre

```json
{
  "success": true,
  "thought_id": "<node_id>",
  "persisted": true
}
```

## 3. Límites

* Emisión ECST solo desde el handler orquestador (no desde la cápsula LanceDB). Sin Kalma2 UI. Sin HTTP Gemini.
