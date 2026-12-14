---
feature_name: aut-249-daily-rollup-value-idempotence
created: 2026-12-14
process: bug-fix
branch_name: fix/aut-249-daily-rollup-value-idempotence
persist_ref: docs/fixes/aut-249-daily-rollup-value-idempotence
tracker_ref: AUT-249
execution_id: d5198c82-17ae-4a63-9c23-a6fae15c76e3
branch: fix/aut-249-daily-rollup-value-idempotence
global: APTO
checks:
- id: F3_TECH_GATE
  result: APTO
- id: AC-1
  result: APTO
- id: AC-2
  result: APTO
- id: AC-3
  result: APTO
- id: AC-4
  result: APTO
verdict: ok
pbi_archived: false
validated_base_sha: 87c5468bf1410122dfb4cc02ed477b7891df35fd
validated_head_sha: 2c9165d5175232c6ef2bebf573a907090b30c9dc
validated_tree_sha: 8acd3aeb253b33d126249f256dd286fc769f13ec
diff_digest: sha256:c2705307f401b3f9383cf4b7c75b14881a46f7bc3084bed3ff5e9c331877d7fa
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