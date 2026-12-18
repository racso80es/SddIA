---
feature_name: qa-f3-pr-history-status
created: 2026-12-18
process: feature
phase: Verificación
agent: argos
branch: feat/qa-f3-pr-history-status
branch_name: feat/qa-f3-pr-history-status
persist_ref: docs/features/qa-f3-pr-history-status
tracker_ref: AUT-292
execution_id: 71836087-ff54-41c6-a048-618fcd0a443e
global: APTO
verdict: ok
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-prosthesis_subprocess+mcp-git_status
formal_execute_process: true
formal_evidence_detail: 'verify-process-integrity: OK'
evidence_bridge_notes: git_evidence_digest=521a5ccd64c2c6e835b39ad637acfe37
phases_closed:
- F1_pr_ci_status
- F2_merge_window
- F3_f5_oracle
- verification
checks:
  global: APTO
  branch: APTO
  git_changes: APTO
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  CA-1: APTO
  CA-2: APTO
  CA-3: APTO
  KA_TOR_01: APTO
blocking_findings: []
non_blocking_findings:
- Mayeuta estabilización previa blocked (MCP --root); Tekton cerró vía delegación IDE — documentado en execution.md
git_changes:
  branch: feat/qa-f3-pr-history-status
  base: main
  source: evidence-bridge+mcp-git_status+implementation.md
  paths:
  - SddIA/tools/sddia-qa/src/pr_ci_status.rs
  - SddIA/tools/sddia-qa/src/merge_window_status.rs
  - SddIA/tools/sddia-qa/src/repo_baseline_status.rs
  - SddIA/tools/sddia-qa/src/capabilities_manifest.rs
  - SddIA/tools/sddia-qa/src/lib.rs
  - SddIA/tools/sddia-qa/src/main.rs
  - docs/features/qa-f3-pr-history-status/
  - docs/audits/AUT-292.md
validated_base_sha: c50f3093cfde5bfd721ddd3f01aca4c6a947e7f5
validated_head_sha: e64cd86e5e1aa651cfcab184af637ae418e0d93c
validated_tree_sha: 319aaf719a261d98e3f39aa9afad84fb630e8d9a
diff_digest: sha256:af2463e3ec733d739614e127bd7f6cd784180714c860a5111e4d409db3da8055
---

# Validación — AUT-292 / qa-f3-pr-history-status

**Global: APTO** · `verdict: ok`

## Evidence Bridge (R1 / R2 / R3)

Copia del bloque machine en `_agent_handoff.md` + Runtime evidence (session) — **sin inventar stdout**:

| Campo | Valor |
|-------|-------|
| `schema` | `kalma2-agent-runtime-evidence/v1` |
| `source` | `prosthesis_subprocess` |
| `materialized_at` | `2026-12-18T08:27:16Z` |
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** |
| `formal_execute_process` | `true` |
| `git_manager_invoked` | `true` |
| `formal_evidence_detail` | `verify-process-integrity: OK` |
| `git_evidence_digest` | `521a5ccd64c2c6e835b39ad637acfe37` |
| `notes` | `(none)` — session |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** — 0 paths bajo `docs/todos/**` en MCP `git_status` de esta entrega; Cumulo/`Kaizen_Alert_Required` = vía legítima no usada |

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| CA-1 (F1 pr-ci-status) | APTO | Módulo `pr_ci_status.rs` + wire CLI; `oracle-green.log`: sonda `pr-ci-status --json` (lab skip) → `success true` con secciones `pr_ci` + `proofs` |
| CA-2 (F2 merge-window) | APTO | Módulo `merge_window_status.rs` (`git log --first-parent --merges`); sonda `--from/--to` → `success true` `count 0` en ventana vacía |
| CA-3 (F3 tests+release+F5) | APTO | `cargo test --lib -p sddia-qa` → 62 passed / 0 failed (incl. `aut292_*` ×6); release build exit 0; `--seal-capsules` `count_ok: 1`; F5 slugs en capabilities-manifest |
| KA_TOR_01 | APTO | `verify-compiled-capsules --json`: `binary_count=41`, `crate_count=41`, `stale_count=0`, `missing_count=0`, `success=true` |

## branch / git_changes

| Check | Estado | Evidencia |
|-------|--------|-----------|
| `branch` | APTO | inject `feat/qa-f3-pr-history-status` ≡ frontmatter `objectives`/`plan`/`implementation`/`execution` |
| `git_changes` | APTO | Touchpoints exclusivos `sddia-qa` + `persist_ref` + audit LLM; MCP `git_status` coherente (mod/untracked del feature; 0 `docs/todos/**`) |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | APTO | Evidence Bridge `prosthesis_subprocess` (copia); MCP `git_status` coherente |

Sin `validated_*_sha` / `diff_digest` rematerializados en esta sesión Argos — **no inventados**.

## Notas

- Argos **no** escribe bajo `docs/todos/`.
- Alcance forja limitado a `sddia-qa` (0 cambios `sddia-io` / `kalma2-bridge`) según `implementation.md`.
- Estabilización Mayeuta quedó `blocked` por MCP `--root`; la ejecución Tekton y el oráculo cierran la entrega verificable.