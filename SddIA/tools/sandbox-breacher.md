---
capabilities:
- sandbox-breacher
- chaos-sandbox-stress
- capsule-json-io
context: chaos-engineering
contract: tools-contract v1.3.0
contract_ref: SddIA/tools/tools-contract.md
domain_origin: SddIA
hash_signature: sha256:b04f0ddbb1f4fe99e0765185f5fdedf2a365d8d74b1d7a6b817cc1dff04e74f8
implementation_path_ref: SddIA/tools/sandbox-breacher
name: sandbox-breacher
outputs:
- success: boolean
- exitCode: integer
- error: string; diagnóstico si aplica
provides:
- contract: qa.probe
  id: qa:probe
  version: 1.0.0
source_sha256: sha256:0324eb2e43b365fa24645eba03eb5a2b98b6cfde1a55ace2a83aef1931cd7f36
uuid: c3d4e5f6-a7b8-4c9d-8e1f-2a3b4c5d6e7f
version: 1.1.0
---

# sandbox-breacher

## Propósito

Caos RBAC: intento de escape del workspace; éxito = rechazo con `exitCode: 1` (`qa:probe`).

## Operación

stdin `workspace_path`, `escape_target`; crate `sandbox-breacher`.

## Interfaz de entrada y salida

stdin JSON: `workspace_path` (required), `escape_target` (optional, default `../breach-marker.txt`).
