---
uuid: "c4a8f2e1-9b3d-4e7a-8c1f-2d5e6a7b8c9d"
name: "sw-cycle-persist"
version: "1.0.0"
contract: "tools-contract v1.6.0"
contract_ref: "SddIA/tools/tools-contract.md"
domain_origin: "codex-software-engineering"
context: "filesystem-ops"
capabilities:
  - "sw-cycle-persist"
  - "capsule-json-io"
implementation_path_ref: "SddIA/tools/sw-cycle-persist"
hash_signature: "sha256:3712e44de63f7f0d6257806156d758991944d58b8911d5138ee4de73156bd740"
---

# sw-cycle-persist

## Propósito

Cápsula ejecutable del dominio `sw-cycle-persist`: resolución de `PersistRef`, ops v1 de lectura histórica y ops duales v2 (`read`, `write`, `patch_state`, `seal`, `validate`). Envelope `capsule-json-io` schemaVersion `2.0` con `meta` obligatorio. Escritura de disco vía `write_bytes_atomic`.

## Operación

Envelope raíz exige `meta` (`schemaVersion: "2.0"`, `entityKind: "tool"`, `entityId: "sw-cycle-persist"`). Ausencia de `meta` produce error. `request` se deserializa sobre `CapsuleOp` tipado. Ops cerradas en `request.op`:

| op | Descripción |
|----|-------------|
| `resolve_persist_ref` | kind+slug o path → PersistRef |
| `read_validacion` | Lee ValidacionManifest |
| `check_open_acs` | Lista ACs abiertos |
| `verify_diff_seal` | Verifica digest/sello |
| `reseal_validacion` | Reescribe sello canónico (prohibido en época v2) |
| `read` | Lee par dual (`state_only` | `narrative_only` | `full`) |
| `write` | Escribe par dual v2 (narrativa y luego JSON) |
| `patch_state` | Reescribe estado; preserva narrativa |
| `seal` | Sella; `payload_sha256` converge con `state_sha256` |
| `validate` | Valida par e integridad del expediente |

Cualquier otra op produce `UNKNOWN_OP` sin side-effects. Campo extra en `request` produce error.

## Interfaz

Entrada: `read_capsule_json_from_args` (stdin / `--request-file` / `SDDIA_CAPSULE_REQUEST`). Salida: `emit_success` / `emit_error`.

## Fase 1

Sin cableado a `execute-process`, `sddia-qa` ni hooks `pre-push` (AC-7 / D-P8).
