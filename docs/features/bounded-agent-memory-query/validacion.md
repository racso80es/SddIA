---
feature_name: bounded-agent-memory-query
created: 2026-12-20
updated: 2026-12-20T16:26:00Z
process: feature
phase: Verificación
agent: argos
agents: argos
branch: feat/bounded-agent-memory-query
branch_name: feat/bounded-agent-memory-query
persist_ref: docs/features/bounded-agent-memory-query
tracker_provider: linear
tracker_ref: AUT-307
pbi_ref: AUT-307
document_id: PBI-MEM2-04
execution_id: 39930f74-d618-4cef-a4ba-a8ea6499901b
refinement_execution_id: 6bc50e9d-14df-4479-a0b0-57445c1d687b
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
approval_status: aprobado
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-session-prosthesis_subprocess+handoff-machine+mcp-git_status
formal_execute_process: true
formal_evidence_detail: 'handoff machine prosthesis_subprocess @ 2026-12-20T16:25:48Z; formal:verify-process-integrity: OK; session TECH=APTO GIT=APTO; mcp git_status exit=0'
git_evidence_digest: 5d7d11ba84a8a735a2c9a5693d295038
checks:
  global: APTO
  branch: APTO
  git_changes: APTO
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC-1: APTO
  AC-2: APTO
  AC-3: APTO
  AC-4: APTO
  AC-5: APTO
  DOC_OBJECTIVES: APTO
  DOC_CLARIFY: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_GREEN: APTO
  KA_TOR_01: APTO
  DCC_PRE_PR_SUITE: APTO
oracle_evidence:
  oracle_green_log: docs/features/bounded-agent-memory-query/oracle-green.log
  custody_execution_md: docs/features/bounded-agent-memory-query/execution.md
  custody_implementation_md: docs/features/bounded-agent-memory-query/implementation.md
  verify_process_integrity: OK
  verify_compiled_capsules: OK — 41/41 binarios nativos presentes y frescos
  verify_tools_index: OK
  dcc_pre_pr_suite: exit=0; 56 passed (custody Tekton oracle-green.log)
  ka_tor_01_custody: binary_count==crate_count; stale_count=0; missing_count=0; success=true (oracle-green + execution T4)
git_changes:
  branch: feat/bounded-agent-memory-query
  base: main
  source: mcp-sddia-workspace-server.git_status+evidence-bridge
  paths:
  - SddIA/engine/execute-process/src/engine/agent_runtime.rs
  - SddIA/engine/execute-process/src/engine/mod.rs
  - SddIA/engine/execute-process/src/engine/bounded_agent_memory.rs
  - SddIA/scripts/tools/kalma2-agent-runtime-cursor.py
  - docs/audits/AUT-307.md
  - docs/features/bounded-agent-memory-query/
  porcelain_observed:
  - ' M SddIA/engine/execute-process/src/engine/agent_runtime.rs'
  - ' M SddIA/engine/execute-process/src/engine/mod.rs'
  - ' M SddIA/scripts/tools/kalma2-agent-runtime-cursor.py'
  - ?? SddIA/engine/execute-process/src/engine/bounded_agent_memory.rs
  - ?? docs/audits/AUT-307.md
  - ?? docs/features/bounded-agent-memory-query/
blocking_findings: []
non_blocking_findings:
- Argos no re-ejecuta cargo/tests/seal en esta sesión; AC-1…AC-5, KA-TOR-01 y DCC tomados de oracle-green.log + execution.md/implementation.md (custody Tekton) + auditoría estática MCP del módulo bounded_agent_memory.
- Porcelain sin docs/todos/**; pending/ vacío; kitchen sin semillas AUT-307/MEM2-04.
- Sin validated_*_sha / diff_digest rematerializados en esta sesión Argos — no inventados.
validated_base_sha: 8ff3dc00aa5db2ef4c2aab9ce6b93b5e50722486
validated_head_sha: 877d2be765aed49745fd4df39e4ae97c5db8b172
validated_tree_sha: 62e5c499c5ddcf73f14b4693b5c9ed78b0d8de33
diff_digest: sha256:df2e3e0c5f502054abf2a7082f16b5f97f3b60f06cae8f0af80a8a405cd81052
---

# Validación — bounded-agent-memory-query (`AUT-307`)

Argos / Verificación. Evidence Bridge `prosthesis_subprocess` @ `2026-12-20T16:25:48Z`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (`verify-process-integrity: OK`; digest `5d7d11ba84a8a735a2c9a5693d295038`). Session inject: TECH/GIT APTO. **Global: APTO** · **verdict: ok**.

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | Presupuesto fijo `top_k=4` / `max_tokens=800` / `max_results=4` en `bounded_agent_memory_budget`; elegibilidad stabilization/design/verification; test `ac1_budget_top_k_and_max_tokens` + custody Tekton T0/T1 |
| AC-2 | APTO | `BoundedMemoryOutcome::Abstain` ante lista vacía o provenance inválida; prótesis omite bloque si no `inject` (custody T2 + tests `ac2_*`) |
| AC-3 | APTO | Fragmentos con `trust_tier` + `source_uri` relativa + `source_fingerprint`; test `ac3_fragment_has_provenance_fields` + sesión BCM inyectada |
| AC-4 | APTO | Tekton/execution marca `memory_query_skipped=tekton` sin `bounded_cognitive_memory`; test `ac4_tekton_skip_no_query_in_enrich` |
| AC-5 | APTO | `verify-compiled-capsules: OK — 41/41`; KA-TOR-01 parity `stale_count: 0` `missing_count: 0` `success: true` (`oracle-green.log` + execution T4) |

## Aduana Evidence Bridge + KM

| Check | Estado | Nota |
|-------|--------|------|
| TECH_FORMAL_EXECUTE_PROCESS | APTO | Copia handoff machine: `formal_execute_process: true`; `verify-process-integrity: OK` |
| GIT_EVIDENCE_VIA_GIT_MANAGER | APTO | Copia bridge (`git_manager_invoked: true`; digest `5d7d11ba84a8a735a2c9a5693d295038`) + `git_status` MCP (exit 0) — **sin inventar stdout** |
| RBAC_AUTHORING_KM_POLICY | APTO | Porcelain sin `docs/todos/**`; `pending/` vacío; kitchen sin semillas AUT-307/MEM2-04; Argos 0 writes KM |
| branch | APTO | Inject / cascada / `execution.md`: `feat/bounded-agent-memory-query` |
| git_changes | APTO | Superficie acotada: `bounded_agent_memory`, hooks `agent_runtime`/`mod`, prótesis Cursor, persist_ref, `docs/audits/AUT-307.md` |

## Oráculos (cadena de custodia)

| Oráculo | Tekton (`oracle-green.log`) | Argos |
|---------|------------------------------|-------|
| `verify-process-integrity` | APTO — OK | Copia machine Evidence Bridge |
| `verify-compiled-capsules` | APTO — 41/41 frescos | Custody |
| `verify-tools-index` | APTO — OK | Custody |
| DCC / CA-12 suite | APTO — 56 passed | Custody |
| KA-TOR-01 | APTO — parity stale/missing 0 | Custody |
| ACs bounded memory | APTO — T0–T4 cerrados | Estático MCP + custody |

## Coherencia documental

- Cascada: `objectives`, `clarify`, `spec`, `plan`, `implementation`, `execution`, `oracle-green.log`, `validacion.md`.
- `phases_closed` T0–T4 1:1 con plan/ejecución.
- Fuera de alcance preservado: query en Tekton; reopen AUT-303/305; slugs AUT-306; 0 writes KM desde Tekton/Argos.
- `tracker.provider: linear` → `pbi_archived: false`.
- `_agent_handoff.md` no editado por Argos.

## Veredicto

ok — ACs (estático + custody Tekton), KA-TOR-01, DCC y aduana Evidence Bridge (TECH/GIT/KM/branch/git_changes) en APTO. Apto para DCC.