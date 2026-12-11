---
feature_name: aut-190-ppr-verify-diff-digest-gate
created: "2026-12-11"
process: feature
branch_name: feat/aut-190-ppr-verify-diff-digest-gate
persist_ref: docs/features/aut-190-ppr-verify-diff-digest-gate
tracker_ref: AUT-190
document_id: PBI-CORE-PPR-VERIFY-DIFF-DIGEST-GATE
execution_id: "481b888c-93c1-4b02-b690-a128f14a9f56"
agent: tekton
phase: Ejecución
verdict: ok
phases_closed:
  - id: gate-impl
    status: done
  - id: vacunas-aut190
    status: done
  - id: oracle-green
    status: done
norm_ref: features-documentation-pattern
---

# Execution — AUT-190

## Oráculos

- `cargo test -p execute-process --lib aut190_` → 4 passed / 0 failed (`oracle-green.log`)
- `cargo build --release -p execute-process` con `RUSTFLAGS=-D warnings`
- `sddia-qa verify-compiled-capsules --json` tras resello testigos

## AC

| AC | Estado |
|----|--------|
| AC-1 | PASS — mismatch `full` bloquea try_write |
| AC-2 | PASS — mismatch `docs-only` bloquea |
| AC-3 | PASS — sellado coherente emite atestación |
| AC-4 | PASS — vacunas `aut190_*` verdes |