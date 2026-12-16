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
git_evidence_source: evidence-bridge-prosthesis_subprocess+session
formal_execute_process: true
formal_evidence_detail: 'verify-process-integrity: OK'
evidence_bridge_notes: handoff-git-apto; git_evidence_digest=22bf816c6fd13d1c531bf151e0470166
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
- Shell git/cargo Rejected esta sesión Argos; R1/R2 = copia Evidence Bridge prosthesis_subprocess — sin inventar stdout ni re-ejecutar oráculos vivos
- AC-7 apoyado en oracle-green.log (rama) + vacunas --lib estáticas; re-oráculo vivo diferido
git_changes:
  branch: feat/sddia-qa-anomalies-governance
  base: main
  source: evidence-bridge+implementation.md+execution.md+fs_audit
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
validated_base_sha: 1351dd0f3b83e2031738404a9d3be8ec16dbdd67
validated_head_sha: f0bc231d6cf468deeb05b812fd51d28fb85c4544
validated_tree_sha: a63d70f087c6178bc4e51d1912c88e1b1a433f4a
diff_digest: sha256:f17b390ea5edc3f60c031be300f06aeb16504f8eb06c2f1187a28eade9d96741
---

# Validación — AUT-265

**Global: APTO** · `verdict: ok`

## Evidence Bridge (R1 / R2 / R3)

Copia del bloque machine en `_agent_handoff.md` + Runtime evidence (session) — **sin inventar stdout**:

| Campo | Valor |
|-------|-------|
| `schema` | `kalma2-agent-runtime-evidence/v1` |
| `source` | `prosthesis_subprocess` |
| `materialized_at` | `2026-12-16T19:59:15Z` |
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** |
| `formal_execute_process` | `true` |
| `git_manager_invoked` | `true` |
| `formal_evidence_detail` | `verify-process-integrity: OK` |
| `git_evidence_digest` | `22bf816c6fd13d1c531bf151e0470166` |
| `notes` | `(none)` |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** — 0 artefactos bajo `docs/todos/**` ligados a AUT-265; Cumulo/`Kaizen_Alert_Required` no usados |

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | `list_anomalies.rs`: `--state` / `--sort pareto` / `--fingerprint` → detalle o `NOT_FOUND`; gate DA-2; `$id` `sddia.qa.list-anomalies.output/1.0.0` |
| AC-2 | APTO | `dismiss_requires_reason_and_skips_tracker` + CLI `dismiss` exige `--reason`; sin tracker |
| AC-3 | APTO | `link_existing_seals_ref_without_create_issue`; CLI `link_existing_pbi` + `--tracker-ref` |
| AC-4 | APTO | `promote_*`: dedupe fingerprint; `priority` 1..4; sello solo con `issue_ref`; `LIST_PAGE_CAP=50` |
| AC-5 | APTO | Reuso `AnomalyStorePort`; motor en rollup; `persisted_file_name_stays_within_128_bytes`; 0 mutación `execute-process` / `cumulo.paths.json` |
| AC-6 | APTO | `illegal_transition_on_terminal_and_recovered`; `promote_blocks_when_list_truncated` / WIP / `promote_tracker_failure_does_not_mutate_record` |
| AC-7 | APTO | `oracle-green.log`: sddia-qa 56 / rollup 66 `--lib`; KA-TOR-01 `41/41` `stale=0` `missing=0` `success=true`; `host_paths=0` |

## branch / git_changes

| Check | Estado | Evidencia |
|-------|--------|-----------|
| `branch` | APTO | inject `feat/sddia-qa-anomalies-governance` ≡ frontmatter docs de fase |
| `git_changes` | APTO | Touch list rollup + `sddia-qa` (list/resolve/linear/manifest) + `persist_ref` (+ audit AUT-265); sin `docs/todos/**` |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | APTO | Evidence Bridge `prosthesis_subprocess` (copia); cápsula no reinvocada esta sesión |

Sin `validated_*_sha` / `diff_digest` rematerializados en esta sesión Argos (shell git Rejected) — **no inventados**.

## Notas

- Argos **no** escribe bajo `docs/todos/`.
- Re-oráculo vivo no ejecutado aquí (Shell Rejected); veredicto AC-7 = artefacto `oracle-green.log` + coherencia estática AC-1…AC-6.