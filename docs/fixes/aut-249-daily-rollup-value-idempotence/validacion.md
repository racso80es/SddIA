---
feature_name: aut-249-daily-rollup-value-idempotence
created: "2026-12-14"
process: bug-fix
branch_name: fix/aut-249-daily-rollup-value-idempotence
persist_ref: docs/fixes/aut-249-daily-rollup-value-idempotence
tracker_ref: AUT-249
execution_id: "d5198c82-17ae-4a63-9c23-a6fae15c76e3"
branch: fix/aut-249-daily-rollup-value-idempotence
global: APTO
checks:
  - id: F3_TECH_GATE
    status: APTO
pbi_archived: false
---

# Validación — AUT-249

## Veredicto

`global: APTO`

## Evidencia

| AC | Estado | Nota |
|----|--------|------|
| AC-1 | APTO | `json_envelopes_logically_equal` + skip write |
| AC-2 | APTO | `aut249_populated_logical_delta_rewrites_file` |
| AC-3 | APTO | T0/T1/T2 `sha256` `2db0907e…` y `generated_at_utc` `2026-12-14T10:45:21Z` |
| AC-4 | APTO | KA-TOR-01 `41/41`, `stale_count: 0` |