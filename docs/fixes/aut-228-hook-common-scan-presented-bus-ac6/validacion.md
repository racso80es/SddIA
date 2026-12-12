---
global: APTO
verdict: ok
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC1_SCAN_FILESYSTEM_BUS: APTO
  AC2_THERMO_ORACLES: APTO
  AC4_KA_TOR_01: APTO
branch: fix/aut-228-hook-common-scan-presented-bus-ac6
branch_name: fix/aut-228-hook-common-scan-presented-bus-ac6
feature_name: aut-228-hook-common-scan-presented-bus-ac6
created: 2026-12-12
process: bug-fix
phase: verification
persist_ref: docs/fixes/aut-228-hook-common-scan-presented-bus-ac6
tracker_ref: AUT-228
document_id: PBI-FIX-HOOK-COMMON-SCAN-PRESENTED-BUS-AC6
execution_id: 1f766ca1-1802-4ae9-a3e5-7f81bff9645e
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_source: prosthesis_subprocess
blocking_findings: []
validated_base_sha: 5312d661792a56e87cde00d3e4e044bf9a935236
validated_head_sha: a01789318bc03e2a337ab5c6c65195a4e895959b
validated_tree_sha: 1956bf7be3d8bec9c9d67149d689d9a084b8d0ce
diff_digest: sha256:a39a23dd23239f53389fd9062fd14b4cbba563620126e95022faaaf0b9afb4d1
---

# Validación — AUT-228 (Argos)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| branch_name | `fix/aut-228-hook-common-scan-presented-bus-ac6` |
| execution_id | `1f766ca1-1802-4ae9-a3e5-7f81bff9645e` |

**Síntesis:** `scan_presented_for_branch` vuelve a leer `PullRequest_Presented` en `.events/pending` con `SDDIA_EVENT_STORE=filesystem` antes de `gh`; suites merge-thermo en verde.

## checks

| ID | Resultado | Evidencia |
|----|-----------|-----------|
| AC-1 | **APTO** | `_scan_filesystem_presented_for_branch` + precedencia en `scan_presented_for_branch` |
| AC-2 | **APTO** | `test-merge-thermo-02-net-prune.sh` y `test-merge-thermo-06-regression.sh` → `exit 0` |
| AC-3 | **APTO** | `verify-compiled-capsules --json` — `41/41`, `stale_count: 0`, `missing_count: 0` |