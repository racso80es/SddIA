---
capabilities:
- gemini_http_infer
- llm:infer
context: system-operations
contract: tools-contract v1.2.0
domain_origin: SddIA
hash_signature: sha256:347053b46b6cbdfae90bf4354d3c25e964e2319ad14ce1d3d08b2d0351c3c0a5
implementation_path_ref: SddIA/tools/gemini-http-infer
name: gemini-http-infer
provides:
- contract: llm.infer
  id: llm:infer
  version: 1.0.0
source_sha256: sha256:3c149f9431a5dcc3335d11e1fdbd9c459c61b3a4d238d4eab8a0c2ba3ff5c032
uuid: 7a8da3ad-4916-4ee3-8407-aa1ecdc7ecba
version: 1.1.0
---

# gemini-http-infer

## Propósito

Inferencia HTTP Gemini (`llm:infer`) para notificaciones y skills delegadas.

## Operación

POST `generateContent`; mocks de lab vía `SDDIA_LAB_MOCK_GEMINI_URL`. Implementación `SddIA/tools/gemini-http-infer`.
