---
feature_name: aut-190-ppr-verify-diff-digest-gate
created: "2026-12-11"
process: feature
branch_name: feat/aut-190-ppr-verify-diff-digest-gate
persist_ref: docs/features/aut-190-ppr-verify-diff-digest-gate
pbi_ref: AUT-190
tracker_ref: AUT-190
document_id: PBI-CORE-PPR-VERIFY-DIFF-DIGEST-GATE
execution_id: "481b888c-93c1-4b02-b690-a128f14a9f56"
related:
  - AUT-182
  - AUT-184
---

# Objetivos — aut-190-ppr-verify-diff-digest-gate

## Misión

Gate determinista `verify-diff-digest` en `pull-request-review` (triajes `full` y `docs-only`) y salvaguarda en `try_write_from_ppr`, usando `diff_seal::verify_diff_seal_at_head` sin alterar el cálculo del sello.

## Criterios de aceptación

- AC-1: perfil `full` — mismatch bloquea antes de atestación.
- AC-2: perfil `docs-only` — mismatch bloquea en triaje documental y try_write.
- AC-3: sellado coherente — atestación `aprobado` permitida.
- AC-4: vacunas `aut190_*`; KA-TOR-01 limpio.

## Alcance excluido

Cambios en `diff_seal` (política de digest/renames) y gates de `accept-pr`.
