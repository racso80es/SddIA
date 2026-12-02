---
uuid: "c4a8f2e1-9b3d-4e7a-8c1f-2d5e6a7b8c9d"
name: "sw-cycle-persist"
version: "1.0.0"
contract: "tools-contract v1.6.0"
contract_ref: "SddIA/tools/tools-contract.md"
domain_origin: "codex-software-engineering"
context: "software-engineering"
capabilities:
  - "sw-cycle-persist"
  - "capsule-json-io"
implementation_path_ref: "SddIA/tools/sw-cycle-persist"
hash_signature: "sha256:ca79123718ce6dcbbc3146bf6902f217859c7a598760302ec11ba4e29a1eccfd"
---

# sw-cycle-persist

## Propósito

Cápsula ejecutable del dominio `sw-cycle-persist`: resolución de `PersistRef`, lectura/reseal de `validacion.md`, chequeo de ACs abiertos y verificación de sello de diff. Conforme a `capsule-json-io` schemaVersion `2.0`.

## Operación

Envelope raíz con `meta.schemaVersion=2.0`, `entityKind=tool`, `entityId=sw-cycle-persist`. Ops cerradas en `request.op`:

| op | Descripción |
|----|-------------|
| `resolve_persist_ref` | kind+slug o path → PersistRef |
| `read_validacion` | Lee ValidacionManifest |
| `check_open_acs` | Lista ACs abiertos |
| `verify_diff_seal` | Verifica digest/sello |
| `reseal_validacion` | Reescribe sello canónico |

Cualquier otra op → `UNKNOWN_OP` sin side-effects.

## Interfaz

Entrada: `read_capsule_json_from_args` (stdin / `--request-file` / `SDDIA_CAPSULE_REQUEST`). Salida: `emit_success` / `emit_error`.

## Fase 1

Sin cableado a `execute-process`, `sddia-qa` ni hooks `pre-push` (AC-7 / D-P8).
