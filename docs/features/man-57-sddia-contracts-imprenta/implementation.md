---
feature_name: man-57-sddia-contracts-imprenta
created: "2026-11-30"
process: feature
branch_name: feat/man-57-sddia-contracts-imprenta
persist_ref: docs/features/man-57-sddia-contracts-imprenta
tracker_ref: MAN-57
execution_id: "bc24ded9-9588-44bc-a57c-d1aa05c62d65"
---

# Implementación — man-57-sddia-contracts-imprenta (Ola 0)

## Entregables

| Área | Artefacto |
|------|-----------|
| SSOT | `directories.contracts` → `SddIA/contracts/` en `cumulo.paths.json` v1.14.0 |
| Familia | `SddIA/contracts/contracts-contract.md`, schemas MVP envelope + imprenta |
| Crate | `SddIA/sddia-io` (+ `envelope`, `contracts`, `validate`, `imprenta`) |
| Imprenta | `SddIA/tools/sddia-artifacts` (reject-before-write) |
| Gate | `sddia-qa verify-contracts-parity` + CI/DCC wiring |
| Plantilla | `SddIA/templates/imprenta-artifact/` |
| Contratos entidad | Punteros `input_schema` / `output_schema` en 5 `*-contract.md` |

## Oráculos

- `cargo test -p sddia-io yaml_special_chars_roundtrip`
- `cargo test -p sddia-artifacts reject_before_write`
- `sddia-qa verify-contracts-parity --json`
- `oracle-red.log` (baseline rojo T0)