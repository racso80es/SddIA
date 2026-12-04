---
global: APTO
verdict: apto
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC1_START_SDDIA_WRITE_GENOME_FALSE: APTO
  AC2_PATCH_LINE_ONLY_PRESERVE_QUOTES: APTO
  AC3_RUN_BATCH_DEFAULT_FALSE: APTO
  AC4_IGNITION_CLEAN_GENOMES: APTO
  AC5_TESTS_RED_GREEN: APTO
  AC_GATES: APTO
branch: fix/aut-167-cosmetic-md-mutation
feature_name: aut-167-cosmetic-md-mutation
created: "2026-12-04"
process: bug-fix
phase: verification
branch_name: fix/aut-167-cosmetic-md-mutation
persist_ref: docs/fixes/aut-167-cosmetic-md-mutation
tracker_ref: AUT-167
document_id: PBI-CORE-FIX-COSMETIC-MD-MUTATION
execution_id: e607c45b-eed5-4ab8-8931-b11cca5daeba
agent: argos
phases_closed:
  - workspace_init
  - design
  - execution
  - verification
formal_evidence_detail: cargo test T1-T5 green; AC-4 porcelain vacío; gates evolution/anemia/eda OK
git_changes:
  - start-sddia.sh
  - SddIA/engine/execute-process/src/engine/capsule_seal.rs
  - SddIA/engine/execute-process/src/forges/common.rs
  - docs/fixes/aut-167-cosmetic-md-mutation/
  - docs/audits/AUT-167.md
---

# Validación — AUT-167

## global

**APTO** — AC-1…AC-5 con oráculo ejecutado; `verify-compiled-capsules` 41/41 `stale_count: 0`; gates `gate-evolution`, `gate-entity-no-anemia --if-touched`, `audit-eda-coverage --scan` en verde (pre-commit / working tree).

## checks

| ID | Resultado | Evidencia |
|----|-----------|-----------|
| AC-1 | APTO | `rg write_genome.:true start-sddia.sh` → 0; tres bloques con `write_genome:false` |
| AC-2 | APTO | `cargo test` filtros `patch_genome_source_sha256` → 3/3 ok; `oracle-green.log` |
| AC-3 | APTO | `run_batch_write_genome_*` → 2/2 ok; default `RUN_BATCH_WRITE_GENOME_DEFAULT=false` |
| AC-4 | APTO | Tras `--seal-capsules` con los 4 nombres y `write_genome:false`, porcelain vacío en los 4 `.md` |
| AC-5 | APTO | `oracle-green.log` |
| AC-GATES | APTO | `gate-evolution` exitCode 0; `violation_count: 0`; `orphan_count: 0` |