---
global: APTO
verdict: ok
checks:
  - id: AC-1
    result: APTO
  - id: AC-2
    result: APTO
  - id: AC-3
    result: APTO
  - id: AC-4
    result: APTO
  - id: F3_TECH_GATE
    result: APTO
  - id: KA_TOR_01_PARITY
    result: APTO
  - id: DOC_SPEC
    result: APTO
  - id: DOC_PLAN
    result: APTO
  - id: DOC_IMPLEMENTATION
    result: APTO
  - id: DOC_EXECUTION
    result: APTO
branch: fix/aut-251-resume-relay-awaiting-agents
branch_name: fix/aut-251-resume-relay-awaiting-agents
feature_name: aut-251-resume-relay-awaiting-agents
created: "2026-12-15"
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-251-resume-relay-awaiting-agents
tracker_ref: AUT-251
document_id: PBI-CORE-RESUME-RELAY-SIMULATED-AWAITING-AGENTS
execution_id: "6079427d-7ed5-4493-a839-1c04fbca5e1a"
agent: argos
blocking_findings: []
non_blocking_findings: []
git_changes:
  - SddIA/engine/execute-process/src/engine/executor.rs
  - docs/fixes/aut-251-resume-relay-awaiting-agents/
  - docs/audits/AUT-251.md
---

# Validación — AUT-251

## global

Veredicto `ok` (`APTO`). `execution_id` `6079427d-7ed5-4493-a839-1c04fbca5e1a`. Rama `fix/aut-251-resume-relay-awaiting-agents`.

Evidencia: `cargo test -p execute-process --lib` — 1248 passed, 0 failed, 1 ignored. Filtro `aut251_` / `aut232_` / `t2_skipped_simulated` — 4 passed. KA-TOR-01 `binary_count` 41, `crate_count` 41, `stale_count` 0, `missing_count` 0, `success` true tras `--seal-capsules`.

## checks

La clave de cada ítem es `result` (APTO). AC-1 ledger, AC-2 proyección del sobre, AC-3 regresión, AC-4 paridad de binarios.
