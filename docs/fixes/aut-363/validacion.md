---
global: APTO
verdict: ok
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  AC-1: APTO
  AC-2: APTO
  AC-3: APTO
  AC-4: APTO
  AC-5: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED_FILE: APTO
  DOC_ORACLE_GREEN_FILE: APTO
  P7_SCOPE: APTO
  KA-TOR-01: APTO
branch: fix/aut-363
branch_name: fix/aut-363
feature_name: aut-363
created: 2026-12-30
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-363
tracker_ref: AUT-363
pbi_ref: AUT-363
execution_id: cadad624-ecf8-4b28-a07f-25d22a16c3fd
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_manager_invoked: true
blocking_findings: []
non_blocking_findings:
- P7_SDDIA_IO_VALIDATE_DEVIATION
- RELEVO_IDE_VERIFICATION_SIMULATED
- HOST_BYPASS_PROVISIONAL_IDE_KA_TOR_REBUILD
git_changes:
- SddIA/contracts/sddia.agent.refine-output.schema.json
- SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs
- SddIA/scripts/tools/kalma2-agent-runtime-cursor.py
- SddIA/sddia-io/src/validate.rs
- docs/audits/AUT-363.md
- docs/fixes/aut-363/
validated_base_sha: a051992438e2bce77366d0eed0a5b6f251271767
validated_head_sha: dc22bcb74ba9f1755decdb21364a14eedf60d2fb
validated_tree_sha: 99ca2d2ba1d6e008ef9896ef10d27dd7c58dfbf2
diff_digest: sha256:9d3dd333cc070bfc70a73b10755fe13a9e611f78db5fbea8b89960336e8aacfb
---

# Validación — AUT-363 (Argos)

## Dictamen

**global: APTO** / **verdict: ok** — refine_gate explícito ante verdict no-`refined`; contrato enum + prompt Kalma2 alineados; oráculos `aut363_*` y paridad 19/19 verdes; KA-TOR-01 `42/42` `stale_count: 0`.

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | `aut363_normalize_verdict_ok_to_needs_with_diagnostic` |
| AC-2 | APTO | `aut363_refine_gate_diagnostic_json_shape` + envelope `refine_gate` |
| AC-3 | APTO | schema enum + `CONTRACT_ENUM` en validate |
| AC-4 | APTO | kalma2 handoff sin alias `ok` |
| AC-5 | APTO | `verify-contracts-parity` + `verify-compiled-capsules` |

P7: touch en `sddia-io/validate.rs` documentado en `execution.md` (desviación frente a 0 B inicial).