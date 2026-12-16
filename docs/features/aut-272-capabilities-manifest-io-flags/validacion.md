---
feature_name: aut-272-capabilities-manifest-io-flags
created: 2026-12-16
process: feature
phase: Verificación
agent: argos
branch: feat/aut-272-capabilities-manifest-io-flags
branch_name: feat/aut-272-capabilities-manifest-io-flags
persist_ref: docs/features/aut-272-capabilities-manifest-io-flags
tracker_ref: AUT-272
document_id: AUT-272
execution_id: d8744ca9-2a8d-4af7-be1a-cf7f71f49c89
global: APTO
verdict: ok
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-prosthesis_subprocess+mcp-git_status
formal_execute_process: true
formal_evidence_detail: 'verify-process-integrity: OK'
evidence_bridge_notes: handoff-git-apto; git_evidence_digest=26657025469bd001fda8033a864e6458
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
blocking_findings: []
non_blocking_findings: []
git_changes:
  branch: feat/aut-272-capabilities-manifest-io-flags
  base: main
  source: evidence-bridge+mcp-git_status+execution.md
  paths:
  - SddIA/tools/sddia-qa/src/capabilities_manifest.rs
  - docs/features/aut-272-capabilities-manifest-io-flags/
  - docs/audits/AUT-272.md
validated_base_sha: a6270838d85cd4dad2bbf3bfdb3470af615d83d7
validated_head_sha: f17588628abca7650d1943368db9b8aee9adc5ba
validated_tree_sha: a897d20fa357b407f26a3058c3a5cdbee47cffa0
diff_digest: sha256:c1b8d4ded0615da0582077268149caaf8f9ce44905a81f3240e2830af99e4c93
---

# Validación — AUT-272

**Global: APTO** · `verdict: ok`

## Evidence Bridge (R1 / R2 / R3)

Copia del bloque machine en `_agent_handoff.md` (prosthesis) + Runtime evidence (session) — **sin inventar stdout**:

| Campo | Valor |
|-------|-------|
| `schema` | `kalma2-agent-runtime-evidence/v1` |
| `source` | `prosthesis_subprocess` |
| `materialized_at` | `2026-12-16T08:25:24Z` |
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** |
| `formal_execute_process` | `true` |
| `git_manager_invoked` | `true` |
| `formal_evidence_detail` | `verify-process-integrity: OK` |
| `git_evidence_digest` | `26657025469bd001fda8033a864e6458` |
| `notes` | `(none)` — session; bridge sin notes |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** — 0 writes bajo `docs/todos/**` en esta entrega (git_status sin paths KM); Cumulo/`Kaizen_Alert_Required` = vía legítima no usada |

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | `oracle-green.log` + `execution.md`: `capabilities-manifest --json` exit 0; `qa_commands` 39; `cli_flags_missing` 0; ejemplos sellados `runtime-proofs-status` / `telemetry-rollup` / `capabilities-manifest` |
| AC-2 | APTO | `processes` 65; soberanos `refine-item` / `feature` / `bugfix` / `delivery-close-cycle` / `accept-pr` presentes con shape `name`/`contract`/`inputs`/`outputs`/`rel` |
| AC-3 | APTO | DA-2: `absolute host paths 0` en smoke (`oracle-green.log`) |
| AC-4 | APTO | `schema_version` 1.0.0; `aut257_*` verdes junto a `aut272_*`; identidad v1 de `qa_commands` conservada (`implementation.md`) |
| AC-5 | APTO | `cargo test -p sddia-qa --lib` → 47 passed / 0 failed; vacunas `aut272_cli_flags_parity_with_slugs` y `aut272_processes_sovereign_order_and_da2` |

## branch / git_changes

| Check | Estado | Evidencia |
|-------|--------|-----------|
| `branch` | APTO | inject `feat/aut-272-capabilities-manifest-io-flags` ≡ frontmatter docs de fase |
| `git_changes` | APTO | Touchpoint único de código + `persist_ref` + audit LLM; MCP `git_status`: `M capabilities_manifest.rs`, `?? docs/features/aut-272-…/`, `?? docs/audits/AUT-272.md` |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | APTO | Evidence Bridge `prosthesis_subprocess` (copia); MCP `git_status` coherente |

Sin `validated_*_sha` / `diff_digest` rematerializados en esta sesión Argos (`verify-diff-digest` no whitelisted en MCP `run_check`) — **no inventados**.

## Notas

- Argos **no** escribe bajo `docs/todos/`.
- Gates documentados: `--seal-capsules` `count_ok` 1 / `count_err` 0; KA-TOR-01 `binary_count=41`/`crate_count=41`/`stale_count=0`/`missing_count=0`/`success=true`; Ola 0 en `oracle-red.log` (sin `cli_flags`/`processes` pre-forja).