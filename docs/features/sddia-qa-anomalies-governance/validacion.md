---
feature_name: sddia-qa-anomalies-governance
created: 2026-12-16
process: feature
phase: Verificación
agent: argos
branch: feat/sddia-qa-anomalies-governance
branch_name: feat/sddia-qa-anomalies-governance
persist_ref: docs/features/sddia-qa-anomalies-governance
tracker_ref: AUT-265
document_id: AUT-265
execution_id: 0a3b4599-1d2a-4072-9447-c48c4bd6ab16
global: APTO
verdict: ok
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-prosthesis_subprocess+session-status-snapshot
formal_execute_process: true
formal_evidence_detail: 'verify-process-integrity: OK'
evidence_bridge_notes: handoff-git-apto; git_evidence_digest=fcfa2de2cfa7b38912dd7075099bdbf4
phases_closed:
- workspace_init
- stabilization
- design
- execution
- verification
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
  AC-6: APTO
  AC-7: APTO
blocking_findings: []
non_blocking_findings:
- Tekton execution: Shell Rejected; re-oráculo vivo diferido — AC-7 apoyado en oracle-green.log (rama) + implementation/execution; sin re-ejecutar cargo/KA-TOR-01 esta sesión Argos
- shell git raw Rejected esta sesión Argos; R2 = copia Evidence Bridge prosthesis_subprocess — sin inventar gitStdout
git_changes:
  branch: feat/sddia-qa-anomalies-governance
  base: main
  source: evidence-bridge+session-status-snapshot+execution.md
  paths:
  - SddIA/engine/sddia-telemetry-rollup/src/engine/anomaly_governance.rs
  - SddIA/engine/sddia-telemetry-rollup/src/engine/mod.rs
  - SddIA/engine/sddia-telemetry-rollup/src/lib.rs
  - SddIA/tools/sddia-qa/src/capabilities_manifest.rs
  - SddIA/tools/sddia-qa/src/lib.rs
  - SddIA/tools/sddia-qa/src/linear_anomaly_tracker.rs
  - SddIA/tools/sddia-qa/src/list_anomalies.rs
  - SddIA/tools/sddia-qa/src/main.rs
  - SddIA/tools/sddia-qa/src/resolve_anomaly.rs
  - docs/audits/AUT-265.md
  - docs/features/sddia-qa-anomalies-governance/
---

# Validación — AUT-265

**Global: APTO** · `verdict: ok`

## Evidence Bridge (R1 / R2 / R3)

Copia del bloque machine en `_agent_handoff.md` (prosthesis) + Runtime evidence (session) — **sin inventar stdout**:

| Campo | Valor |
|-------|-------|
| `schema` | `kalma2-agent-runtime-evidence/v1` |
| `source` | `prosthesis_subprocess` |
| `materialized_at` | `2026-12-16T19:29:11Z` |
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** |
| `formal_execute_process` | `true` |
| `git_manager_invoked` | `true` |
| `formal_evidence_detail` | `verify-process-integrity: OK` |
| `git_evidence_digest` | `fcfa2de2cfa7b38912dd7075099bdbf4` |
| `notes` | `(none)` — session; bridge sin notes |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** — 0 writes bajo `docs/todos/**` en esta entrega (snapshot status sin paths KM); Cumulo/`Kaizen_Alert_Required` = vía legítima no usada |

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | `list_anomalies.rs`: `--state` / `--sort pareto` (score desc, FP asc) / `--fingerprint` → detalle o `NOT_FOUND`; `record_rel` relativo; gate DA-2 `json_has_absolute_host_paths`; schema `$id` `sddia.qa.list-anomalies.output/1.0.0` |
| AC-2 | APTO | `anomaly_governance.rs` `dismiss_requires_reason_and_skips_tracker` + CLI `resolve-anomaly --action dismiss` exige `--reason`; sin tracker |
| AC-3 | APTO | `link_existing_pbi` sella `linked` con `--tracker-ref`; `SilentTracker`/script sin `create_issue` en ruta link |
| AC-4 | APTO | `promote_*` vacunas: dedupe `fingerprint: <FP>` sin create; create con `priority` 1..4; sello `Promoted` solo con `issue_ref`; `LIST_PAGE_CAP=50` × `first=20` |
| AC-5 | APTO | Reuso `AnomalyStorePort`; motor en rollup; basename `<= 128` B (`file_name_for`); 0 mutación `execute-process` / `cumulo.paths.json` |
| AC-6 | APTO | Terminales + `recovered` → `ILLEGAL_TRANSITION` sin escritura; `promote_blocks_when_list_truncated` / WIP / `promote_tracker_failure_does_not_mutate_record` |
| AC-7 | APTO | `oracle-green.log`: `sddia-qa` 56 / rollup 66 `--lib` passed; KA-TOR-01 `41/41` `stale=0` `missing=0` `success=true`; seal `count_err: 0`; `host_paths=0` |

## branch / git_changes

| Check | Estado | Evidencia |
|-------|--------|-----------|
| `branch` | APTO | inject `feat/sddia-qa-anomalies-governance` ≡ frontmatter docs de fase |
| `git_changes` | APTO | Touch list rollup (`anomaly_governance`) + `sddia-qa` (list/resolve/linear/manifest) + `persist_ref` (+ audit AUT-265); sin `docs/todos/**` |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | APTO | Evidence Bridge `prosthesis_subprocess` (copia); sin reinvocar cápsula esta sesión |

Sin `validated_*_sha` / `diff_digest` rematerializados en esta sesión Argos (shell git Rejected; cápsula no reinvocada) — **no inventados**.

## Notas

- Argos **no** escribe bajo `docs/todos/`.
- Re-oráculo vivo no ejecutado aquí (Shell Rejected); veredicto AC-7 = artefacto `oracle-green.log` de rama + coherencia estática AC-1…AC-6.
