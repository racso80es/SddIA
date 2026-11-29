---
capabilities:
- io-choke
- chaos-io-stress
- capsule-json-io
context: chaos-engineering
contract: tools-contract v1.3.0
contract_ref: SddIA/tools/tools-contract.md
domain_origin: SddIA
hash_signature: sha256:b8e0dbd7d9a291729c0a045f6418940438445d67f5d782c6728acc053913b820
implementation_path_ref: SddIA/tools/io-choke
name: io-choke
outputs:
- success: boolean
- exitCode: integer
- error: string; diagnóstico si aplica
provides:
- contract: qa.probe
  id: qa:probe
  version: 1.0.0
source_sha256: sha256:0c9419004b366a177a164a0140a1ad9e16e3efb80b3c195b19928c7bc561cfcd
uuid: a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5e
version: 1.1.0
---

# io-choke

## Propósito

Cápsula de caos que fuerza fallo E/S escribiendo un archivo read-only dentro del `workspace_path` (golden `capsule-invoke-smoke` / D-P5.2). Provee `qa:probe`.

## Interfaz de entrada y salida

stdin JSON: `workspace_path` (required), `target_file` (optional, default `.io-choke-target`).

Éxito (`success: true`): la escritura fue bloqueada físicamente.
