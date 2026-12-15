---
feature_name: aut-257-capabilities-manifest
created: 2026-12-15
process: feature
phase: Verificación
agent: argos
branch: feat/aut-257-capabilities-manifest
branch_name: feat/aut-257-capabilities-manifest
persist_ref: docs/features/aut-257-capabilities-manifest
tracker_ref: AUT-257
document_id: PBI-CORE-CAPABILITIES-MANIFEST
execution_id: d3ec62ee-fbf0-41cf-bcd3-ba2b5ccbdabc
global: APTO
verdict: ok
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-prosthesis_subprocess+mcp-git_status
formal_execute_process: true
formal_evidence_detail: 'verify-process-integrity: OK'
evidence_bridge_notes: handoff-git-apto; git_evidence_digest=69499877cd4e9e9213fc05a98e0f7c80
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
blocking_findings: []
non_blocking_findings: []
git_changes:
  branch: feat/aut-257-capabilities-manifest
  base: main
  source: evidence-bridge+mcp-git_status+execution.md
  paths:
  - SddIA/tools/sddia-qa/src/capabilities_manifest.rs
  - SddIA/tools/sddia-qa/src/verify_tools_index.rs
  - SddIA/tools/sddia-qa/src/lib.rs
  - SddIA/tools/sddia-qa/src/main.rs
  - SddIA/tools/sddia-qa/Cargo.toml
  - docs/features/aut-257-capabilities-manifest/
  - docs/audits/AUT-257.md
validated_base_sha: 66453bcc842e17b290641a26f0857995c85c6edc
validated_head_sha: e6840434c0ae00778213757c4db01e64089ffef6
validated_tree_sha: c96795cda094853161905f21f5dba1a572c7b8b1
diff_digest: sha256:0cbcd1b9cc3c0ac30a5e787dff65d112f9579e168145d18288bcb64bbd90af25
---

# Validación — AUT-257

**Global: APTO** · `verdict: ok`

## Evidence Bridge (R1 / R2 / R3)

Copia del bloque machine en `_agent_handoff.md` (prosthesis) + Runtime evidence (session) — **sin inventar stdout**:

| Campo | Valor |
|-------|-------|
| `schema` | `kalma2-agent-runtime-evidence/v1` |
| `source` | `prosthesis_subprocess` |
| `materialized_at` | `2026-12-15T15:38:33Z` |
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** |
| `formal_execute_process` | `true` |
| `git_manager_invoked` | `true` |
| `formal_evidence_detail` | `verify-process-integrity: OK` |
| `git_evidence_digest` | `69499877cd4e9e9213fc05a98e0f7c80` |
| `notes` | `(none)` — session; bridge sin notes |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** — 0 writes ilegítimos bajo `docs/todos/**` en esta entrega (Tekton/Argos); Cumulo/`Kaizen_Alert_Required` = vía legítima no usada |

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| CA-1 | APTO | `oracle-green.log` + `execution.md`: release `capabilities-manifest --json` exit 0, 1 línea JSON, `schema_version` 1.0.0, `compiled_capsules` 41, `qa_commands` 39, `contracts` 16, `dynamic_asset` NFT-ready, `absolute_host_paths=0` |
| CA-2 | APTO | `verify-tools-index --json` → `success: true`, stderr 0; texto `verify-tools-index: OK` sin flag |
| CA-3 | APTO | `cargo test -p sddia-qa --lib aut257_` → 6 passed / 0 failed (TempDir); `--lib` completo 37 passed |
| CA-4 | APTO | `dynamic_asset.domain_blind` / client/provider/dlt agnostic = true (`oracle-green.log`) |
| CA-5 | APTO | orígenes `core`; `elf_rel_duplicate_sddia=0`; identidades `origin`/`mode` documentadas en `implementation.md` |

## branch / git_changes

| Check | Estado | Evidencia |
|-------|--------|-----------|
| `branch` | APTO | inject `feat/aut-257-capabilities-manifest` ≡ frontmatter docs de fase |
| `git_changes` | APTO | Touchpoints de forja + `persist_ref` + audit LLM; MCP `git_status` coherente (mod/untracked del feature) |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | APTO | Evidence Bridge `prosthesis_subprocess` (copia); MCP `git_status` coherente |

Sin `validated_*_sha` / `diff_digest` rematerializados en esta sesión Argos (`verify-diff-digest` no whitelisted en MCP `run_check`) — **no inventados**.

## Notas

- Argos **no** escribe bajo `docs/todos/`.
- Gates documentados: `--seal-capsules` sealed; `verify-compiled-capsules --json` `binary_count=41`/`crate_count=41`/`stale_count=0`/`missing_count=0`/`success=true`; `gate-eda-unit-no-real-backend` `violation_count=0`.