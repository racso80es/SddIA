---
capabilities:
- llm_router
context: system-operations
contract: tools-contract v1.2.0
domain_origin: SddIA
hash_signature: sha256:9571c39ff6b3c88c3a5a1038bd8b668c96b037a516b9dc3ac695d5301d2a4670
implementation_path_ref: SddIA/tools/llm-router
name: llm-router
source_sha256: sha256:6eb9cdc0fa33948a1d291c0da5a8518088dda5dde6f559fabab6b2e87a042209
uuid: 3836c0da-ef32-419b-9a73-89afed4a93ac
version: 1.0.0
---

# llm-router

## Propósito

Enrutamiento de inferencia LLM entre adapters declarados en runtime local.

## Operación

Selecciona `adapter_ref`; fail-over por afinidad documentada; consume `llm:infer`.
