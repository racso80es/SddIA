---
feature_name: aut-256-runtime-proofs-status
created: 2026-12-15
process: feature
phase: Verificación
agent: argos
branch: feat/aut-256-runtime-proofs-status
branch_name: feat/aut-256-runtime-proofs-status
persist_ref: docs/features/aut-256-runtime-proofs-status
tracker_ref: AUT-256
document_id: PBI-CORE-RUNTIME-PROOFS-STATUS
execution_id: 02441ebd-39a0-4d78-b3e0-e73d37b47347
global: APTO
verdict: ok
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-prosthesis_subprocess+mcp-git_status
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
  CA-1: APTO
  CA-2: APTO
  CA-3: APTO
  CA-4: APTO
  CA-5: APTO
  CA-6: APTO
blocking_findings: []
non_blocking_findings: []
git_changes:
  branch: feat/aut-256-runtime-proofs-status
  base: main
  source: evidence-bridge+mcp-git_status+implementation.md
  paths:
  - SddIA/tools/sddia-qa/src/runtime_proofs_status.rs
  - SddIA/tools/sddia-qa/src/lib.rs
  - SddIA/tools/sddia-qa/src/main.rs
  - docs/features/aut-256-runtime-proofs-status/
validated_base_sha: 7339ed1a0b161fcdb0888f3bf6d1c789e4f26b58
validated_head_sha: 3b670269b91a362f6a7e1e8a40732289e5175dad
validated_tree_sha: 2ac9e9dd9ba87d27cfa9604134e3e9e68db27662
diff_digest: sha256:e1c18570ab1de834ff52f109f4237d459fdbc1b976d30dd77712643fabf080a9
---

# Validación — AUT-256

**Global: APTO** · `verdict: ok`

## Evidence Bridge (R1 / R2 / R3)

Copia del bloque machine en `_agent_handoff.md` (prosthesis) + Runtime evidence (session) — **sin inventar stdout**:

| Campo | Valor |
|-------|-------|
| `schema` | `kalma2-agent-runtime-evidence/v1` |
| `source` | `prosthesis_subprocess` |
| `materialized_at` | `2026-12-15T13:36:53Z` |
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** |
| `formal_execute_process` | `true` |
| `git_manager_invoked` | `true` |
| `formal_evidence_detail` | `verify-process-integrity: OK` |
| `git_evidence_digest` | `22bf816c6fd13d1c531bf151e0470166` |
| `notes` | `(none)` — session; bridge sin notes |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** — 0 writes ilegítimos bajo `docs/todos/**` en esta entrega (Tekton/Argos); Cumulo/`Kaizen_Alert_Required` = vía legítima no usada |

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| CA-1 | APTO | `oracle-green.log` + `execution.md`: release `runtime-proofs-status --json` exit 0, 1 línea JSON, `success: true`, `da2_absolute_host_paths=0` |
| CA-2 | APTO | Vacunas TempDir/`aut256_` (Merkle por `event_id` y `merge_commit_hash`); `execution.md` CA-2 done; 8 tests `aut256_` en `--lib` |
| CA-3 | APTO | `qa_attestations` con detalle `qa-attestation/1.0` + vigencia; filtro `--branch` operativo (`execution.md` CA-3) |
| CA-4 | APTO | `telemetry_clusters.max_name_bytes=124`, `within_128_bytes=true`, `offenders=0` (`oracle-green.log`) |
| CA-5 | APTO | `cargo test --release -p sddia-qa --lib` → 29 passed / 0 failed; cobertura paths, pr-merged+Merkle, clusters, `.bak`, DA-2 |
| CA-6 | APTO | Paths vía `cumulo.paths.json`; `DOMAIN_BLIND`; módulo + `lib.rs`/`main.rs` cableados (`runtime-proofs-status` en usage/match) |

## branch / git_changes

| Check | Estado | Evidencia |
|-------|--------|-----------|
| `branch` | APTO | inject `feat/aut-256-runtime-proofs-status` ≡ frontmatter docs de fase |
| `git_changes` | APTO | Touchpoints de forja + `persist_ref`; MCP `git_status`: solo dirty runtime `_agent_handoff.md` (no genoma) |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | APTO | Evidence Bridge `prosthesis_subprocess` (copia); MCP `git_status` coherente |

Sin `validated_*_sha` / `diff_digest` rematerializados en esta sesión Argos (`verify-diff-digest` no whitelisted en MCP `run_check`) — **no inventados**.

## Notas

- Argos **no** escribe bajo `docs/todos/`.
- Gates documentados: `--seal-capsules` sealed; `verify-compiled-capsules --json` `binary_count=41`/`crate_count=41`/`stale_count=0`/`missing_count=0`/`success=true`.