---
feature_name: telemetry-anomaly-recovery-hysteresis
created: 2026-12-16
process: feature
phase: Verificación
agent: argos
branch: feat/telemetry-anomaly-recovery-hysteresis
branch_name: feat/telemetry-anomaly-recovery-hysteresis
persist_ref: docs/features/telemetry-anomaly-recovery-hysteresis
tracker_ref: AUT-264
document_id: AUT-264
execution_id: 5749a256-8b49-4ed5-a837-2d8273018721
global: APTO
verdict: ok
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-prosthesis_subprocess+session-status-snapshot
formal_execute_process: true
formal_evidence_detail: 'verify-process-integrity: OK'
evidence_bridge_notes: handoff-git-apto; git_evidence_digest=1bfbaf8e040ccccdc10e9a7e22c90a52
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
blocking_findings: []
non_blocking_findings:
- handoff Mayeuta 17:42:54Z reportó blocked (MCP --root); artefactos materiales posteriores (clarify/objectives/spec/plan/implementation/execution) certifican verde — no se inventa stdout adicional
- shell git raw Rejected esta sesión Argos; R2 = copia Evidence Bridge prosthesis_subprocess — sin inventar gitStdout
- snapshot de worktree incluye item.rs / tracker_list_issues.rs / validate.rs sin símbolos AUT-264 (posible dirty colateral); touch list funcional coherente con implementation.md
git_changes:
  branch: feat/telemetry-anomaly-recovery-hysteresis
  base: main
  source: evidence-bridge+session-status-snapshot+execution.md
  paths:
  - SddIA/engine/sddia-telemetry-rollup/src/adapters/anomaly_fs.rs
  - SddIA/engine/sddia-telemetry-rollup/src/engine/hysteresis.rs
  - SddIA/engine/sddia-telemetry-rollup/src/engine/item.rs
  - SddIA/engine/sddia-telemetry-rollup/src/engine/mod.rs
  - SddIA/engine/sddia-telemetry-rollup/src/lib.rs
  - SddIA/engine/sddia-telemetry-rollup/src/ports/anomaly_store.rs
  - SddIA/sddia-io/src/execution_telemetry_contracts.rs
  - SddIA/sddia-io/src/tracker_list_issues.rs
  - SddIA/sddia-io/src/validate.rs
  - docs/audits/AUT-264.md
  - docs/features/telemetry-anomaly-recovery-hysteresis/
validated_base_sha: 402827a7b8a0cc535e066ff9d4926bb008feb04c
validated_head_sha: c7614427eb53f3a505e7d81975be87fc720e9434
validated_tree_sha: a93d358243119e272b896e1283960d86b5a800dc
diff_digest: sha256:cb13ad49f2e42e8d7120335fee90094a0172bfa86a72ebe54d094f983e2d0575
---

# Validación — AUT-264

**Global: APTO** · `verdict: ok`

## Evidence Bridge (R1 / R2 / R3)

Copia del bloque machine en `_agent_handoff.md` (prosthesis) + Runtime evidence (session) — **sin inventar stdout**:

| Campo | Valor |
|-------|-------|
| `schema` | `kalma2-agent-runtime-evidence/v1` |
| `source` | `prosthesis_subprocess` |
| `materialized_at` | `2026-12-16T18:18:20Z` |
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** |
| `formal_execute_process` | `true` |
| `git_manager_invoked` | `true` |
| `formal_evidence_detail` | `verify-process-integrity: OK` |
| `git_evidence_digest` | `1bfbaf8e040ccccdc10e9a7e22c90a52` |
| `notes` | `(none)` — session; bridge sin notes |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** — 0 writes bajo `docs/todos/**` en esta entrega (snapshot status sin paths KM); Cumulo/`Kaizen_Alert_Required` = vía legítima no usada |

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | `execution_telemetry_contracts.rs`: `recovered_at_utc` + `clean_windows_count` con `serde(default)`; tests legado + `aut264_legacy_json_without_hysteresis_fields_loads` |
| AC-2 | APTO | `engine/hysteresis.rs` `decide_absence` + vacunas `aut264_clean_windows_progress_then_recover_at_n`; FS `aut264_fs_hysteresis_threshold_reset_idempotent_and_atomic` |
| AC-3 | APTO | `reobserve` reinicia contador/`recovered_at_utc`; vacunas pure + FS reaparición Observed/PendingTriage |
| AC-4 | APTO | Terminales Promoted/Linked/Dismissed inmutables; Recovered idempotente (`write: false`); tests pure + FS |
| AC-5 | APTO | Puerto `list_anomalies` / `persist_anomaly_update` / `apply_clean_window`; rename atómico; cota 128 B; 0 deps fagocito/ledger |
| AC-6 | APTO | `execution.md`: `sddia-io` 44 / `sddia-telemetry-rollup` 56 `--lib` passed; KA-TOR-01 `41/41` `stale_count: 0` `success: true`; seal `count_err: 0` |

## branch / git_changes

| Check | Estado | Evidencia |
|-------|--------|-----------|
| `branch` | APTO | inject `feat/telemetry-anomaly-recovery-hysteresis` ≡ frontmatter docs de fase |
| `git_changes` | APTO | Touch list sddia-io contrato + rollup (hysteresis/puerto/adaptador) + `persist_ref` (+ audit AUT-264); bridge digest presente |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | APTO | Evidence Bridge `prosthesis_subprocess` (copia); sin reinvocar cápsula esta sesión |

Sin `validated_*_sha` / `diff_digest` rematerializados en esta sesión Argos (shell git Rejected; `verify-diff-digest` no disponible) — **no inventados**.

## Notas

- Argos **no** escribe bajo `docs/todos/`.
- Handoff Mayeuta temprano (`blocked` MCP root) queda como hallazgo no bloqueante frente a oráculos materiales posteriores verdes.