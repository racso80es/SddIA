---
feature_name: aut-249-daily-rollup-value-idempotence
created: "2026-12-14"
process: bug-fix
branch_name: fix/aut-249-daily-rollup-value-idempotence
persist_ref: docs/fixes/aut-249-daily-rollup-value-idempotence
tracker_ref: AUT-249
execution_id: "d5198c82-17ae-4a63-9c23-a6fae15c76e3"
---

# Implementation — AUT-249

## H1 — Comparación JSON canónica

- `write_session` parsea el fichero existente como `serde_json::Value` (sin deserialización tipada silenciosa).
- El sobre entrante se canoniza vía `serde_json::to_vec_pretty` + parse (paridad con escritura atómica).
- Se elimina `report.generated_at_utc` en ambos lados y se comparan con `normalize_json_for_logical_compare` (omite claves `null` huérfanas).

## H2 — Tests

- `aut249_populated_on_disk_json_preserves_sha256_without_typed_roundtrip`
- `aut249_populated_logical_delta_rewrites_file`

## H3 — Runtime

- Release `-p sddia-telemetry-rollup -p execute-process -p sddia-qa`; seal `execute-process` + `sddia-qa`.