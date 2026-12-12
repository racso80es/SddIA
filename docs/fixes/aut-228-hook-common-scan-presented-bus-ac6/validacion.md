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
validated_head_sha: fbd005044998501c876c0696199e817485e7ec36
validated_tree_sha: 3e451bb69ada5e7d5ff36aebd71a316d539c67b9
diff_digest: sha256:9bbd4ff8a2bc23bb74552b7c66c65e1cb8eb67e283bc09a124559b57077a4046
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