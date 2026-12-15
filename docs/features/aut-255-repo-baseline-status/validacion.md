---
feature_name: aut-255-repo-baseline-status
created: 2026-12-15
process: feature
phase: Verificación
agent: argos
branch: feat/aut-255-repo-baseline-status
branch_name: feat/aut-255-repo-baseline-status
persist_ref: docs/features/aut-255-repo-baseline-status
tracker_provider: linear
tracker_ref: AUT-255
document_id: PBI-CORE-REPO-BASELINE-STATUS
execution_id: ab86076d-4b32-47af-8a8c-b6d6ea0f7339
global: APTO
verdict: ok
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-native_state+mcp-git_status
formal_execute_process: true
formal_evidence_detail: 'verify-process-integrity: OK'
evidence_bridge_notes: handoff-git-apto; handoff-formal-scan; idempotent-hit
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
  CA-1: APTO
  CA-2: APTO
  CA-3: APTO
  CA-4: APTO
  KA_TOR_01: APTO
blocking_findings: []
non_blocking_findings: []
git_changes:
  branch: feat/aut-255-repo-baseline-status
  base: main
  source: path-assert-fs+mcp-git_status
  paths:
  - SddIA/tools/sddia-qa/src/repo_baseline_status.rs
  - SddIA/tools/sddia-qa/src/lib.rs
  - SddIA/tools/sddia-qa/src/main.rs
  - docs/features/aut-255-repo-baseline-status/
validated_base_sha: 7fff606cfc2507135b1be3838674e75b44020c74
validated_head_sha: 58f87e4c2d4183e9df128b16668cf9c7d92330db
validated_tree_sha: 6472a062d17fbb618e02f26732418bc23e472121
diff_digest: sha256:689e18953121dc36f0f4573a4220f737bd045531b7dc6896b37498c2aa63bd3f
---

# Validación — AUT-255

**Global: APTO** · `verdict: ok`

## Evidence Bridge (R1 / R2 / R3)

Copia del bloque machine en `_agent_handoff.md` + Runtime evidence (session) — **sin inventar stdout**:

| Campo | Valor |
|-------|-------|
| `schema` | `kalma2-agent-runtime-evidence/v1` |
| `source` | `native_state` |
| `materialized_at` | `2026-12-15T10:22:37Z` |
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** |
| `formal_execute_process` | `true` |
| `git_manager_invoked` | `true` |
| `formal_evidence_detail` | `verify-process-integrity: OK` |
| `notes` | `handoff-git-apto; handoff-formal-scan; idempotent-hit` |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** — 0 writes ilegítimos bajo `docs/todos/**` (Argos/Tekton); Cumulo/`Kaizen_Alert_Required` = vía legítima no usada |

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| CA-1 | APTO | `SddIA/target/release/sddia-qa repo-baseline-status --json` → exit 0, 1 línea JSON, stderr vacío, campos del contrato, 0 rutas absolutas host (DA-2) |
| CA-2 | APTO | Vacunas TempDir: limpio/dirty/`.vscode/` ignorado/stash presente-ausente/paridad; CLI reporta `vscode_*`, `stash_top`, `worktree_clean` coherentes |
| CA-3 | APTO | `run-cargo-test -- -p sddia-qa --lib aut255_` → **6 passed**, 0 failed |
| CA-4 | APTO | Contrato `DOMAIN_BLIND` sin hardcodes de cliente/IDE; campos estables en `repo_baseline_status.rs` |
| KA_TOR_01 | APTO | `verify-compiled-capsules --json`: `binary_count=41`, `crate_count=41`, `stale_count=0`, `missing_count=0`, `success=true` |

## branch / git_changes

| Check | Estado | Evidencia |
|-------|--------|-----------|
| `branch` | APTO | inject `feat/aut-255-repo-baseline-status` ≡ JSON CLI `branch` |
| `git_changes` | APTO | Touchpoints de forja + `persist_ref`; MCP `git_status` solo dirty runtime `_agent_handoff.md` (no genoma) |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | APTO | Evidence Bridge `native_state` (copia); MCP `git_status` coherente |

`validated_head_sha` / `validated_base_sha` vía `verify-diff-digest --json --target-branch main` (`ok: true`). Sin `diff_digest` rematerializado esta sesión — **no inventado**.

## Notas

- Canal MCP `AUT-255` no exponía URI de cuerpo; requisitos estabilizados en `clarify.md` / `objectives.md` (semilla + Linear outbound).
- Argos **no** escribe bajo `docs/todos/`.
- Re-verificación viva: el bloqueo previo `KA_TOR_01` (`stale_count=1`) **ya no** se reproduce (`stale_count=0`).