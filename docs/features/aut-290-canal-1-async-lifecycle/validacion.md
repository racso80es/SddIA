---
feature_name: aut-290-canal-1-async-lifecycle
created: 2026-12-18
updated: 2026-12-18T11:20:00Z
process: feature
phase: Verificación
agent: argos
agents: argos
branch: feat/aut-290-canal-1-async-lifecycle
branch_name: feat/aut-290-canal-1-async-lifecycle
persist_ref: docs/features/aut-290-canal-1-async-lifecycle
tracker_provider: linear
tracker_ref: AUT-290
document_id: AUT-290
execution_id: 180e9db9-e714-43ff-a02a-556c63f7f58a
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
approval_status: aprobado
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-prosthesis_subprocess+handoff-machine+mcp-git_status
formal_execute_process: true
formal_evidence_detail: 'verify-process-integrity: OK'
evidence_bridge_notes: handoff-git-apto; git_evidence_digest=d8dd443b0ba7c7cedfa453bd7079f532; session TECH=APTO GIT=APTO notes=(none)
git_evidence_digest: d8dd443b0ba7c7cedfa453bd7079f532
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
- clarify.md ausente en proyección MCP; objectives.md declara absorción de laudos en spec.md (fase design)
- 'suite execute-process --lib: 6 fallos forge_pbi/forge_hu Linear (fuera AUT-290) documentados en oracle-green.log'
git_changes:
  branch: feat/aut-290-canal-1-async-lifecycle
  base: main
  source: evidence-bridge+implementation.md+execution.md+mcp-git_status
  paths:
  - .gitignore
  - SddIA/engine/execute-process/src/engine/execution_registry.rs
  - SddIA/engine/execute-process/src/engine/cli_async.rs
  - SddIA/engine/execute-process/src/engine/process_signals.rs
  - SddIA/engine/execute-process/src/engine/agent_runtime.rs
  - SddIA/engine/execute-process/src/engine/executor.rs
  - SddIA/engine/execute-process/src/main.rs
  - SddIA/tools/sddia-qa/src/execution_status.rs
  - SddIA/tools/sddia-qa/src/runtime_concurrency_status.rs
  - SddIA/tools/sddia-qa/src/capabilities_manifest.rs
  - SddIA/tools/sddia-qa/src/main.rs
  - SddIA/tools/sddia-qa/src/lib.rs
  - docs/features/aut-290-canal-1-async-lifecycle/
validated_base_sha: 432a194ea0731e00ef6a6744c1a8fa0dfc4b6cff
validated_head_sha: ab7b1c7eca0a64daacb306f77452d3312452b96f
validated_tree_sha: 11623a3711d685d408b894aec4287503f97c7829
diff_digest: sha256:f564eabe047a0c572c68057b187cd851abead20d5e46173200f5799456da30d3
---

# Validación — aut-290-canal-1-async-lifecycle (`AUT-290`)

Argos / Verificación. Evidence Bridge `prosthesis_subprocess` @ `2026-12-18T11:17:15Z`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (`verify-process-integrity: OK`; digest `d8dd443b0ba7c7cedfa453bd7079f532`). **Global: APTO** · `verdict: ok`.

## Evidence Bridge (R1 / R2 / R3)

Copia del bloque machine en `_agent_handoff.md` + Runtime evidence (session) — **sin inventar stdout**:

| Campo | Valor |
|-------|-------|
| `schema` | `kalma2-agent-runtime-evidence/v1` |
| `source` | `prosthesis_subprocess` |
| `materialized_at` | `2026-12-18T11:17:15Z` |
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** |
| `formal_execute_process` | `true` |
| `git_manager_invoked` | `true` |
| `formal_evidence_detail` | `verify-process-integrity: OK` |
| `git_evidence_digest` | `d8dd443b0ba7c7cedfa453bd7079f532` |
| `notes` | `(none)` — session; bridge sin notes |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** — `docs/todos/pending/` vacío; kitchen/DeudaTecnica sin semillas AUT-290; Tekton/Argos 0 writes KM ilegítimos |

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | `aut290_*` execute-process 7 passed (`oracle-green.log`); boot/exclusión `--async`/`--detach` en `implementation.md` |
| AC-2 | APTO | `aut290_*` sddia-qa 4 passed; CLI `execution-status` rc=0 `success=true` |
| AC-3 | APTO | vacuna resume ilegal `running` en suite `aut290_*` (`implementation.md`) |
| AC-4 | APTO | vacuna cancel idempotente `cancelled` en suite `aut290_*` |
| AC-5 | APTO | registry lock/tmp/`pid`/`pgid` + tests `aut290_registry_*`; dirty-gate lock/tmp vía `.gitignore` |
| AC-6 | APTO | F5 `qa_commands=45`, `execution-status` + `io_contracts` (`oracle-green.log`) |
| AC-7 | APTO | KA-TOR-01 `success=true` `stale_count=0` `41/41`; gate EDA ok; `sddia-qa --lib` 66; seal `write_witness=true` rc=0 |

## branch / git_changes

| Check | Estado | Evidencia |
|-------|--------|-----------|
| `branch` | APTO | inject `feat/aut-290-canal-1-async-lifecycle` ≡ frontmatter docs de fase + F2 oracle |
| `git_changes` | APTO | Touchpoints `implementation.md` + `persist_ref`; bridge GIT APTO |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | APTO | Evidence Bridge `prosthesis_subprocess` (copia); digest `d8dd443b…` |

MCP `git_status` (stdout cápsula, sin inventar):

- `M` `docs/features/aut-290-canal-1-async-lifecycle/_agent_handoff.md`
- `M` `docs/features/aut-290-canal-1-async-lifecycle/spec.md`

Sin `validated_*_sha` / `diff_digest` rematerializados en esta sesión Argos — **no inventados**.

## Notas

- Argos **no** escribe bajo `docs/todos/`.
- Handoff transcript Tekton previo (`status: blocked` / `CERBERO_DENY`) supersedido por docs de saneo (`execution.md`/`implementation.md`/`oracle-green.log` con KA-TOR-01 verde) + prosthesis `APTO`; se usa el veredicto prosthesis + oráculos materializados.
- `clarify.md` no está en la proyección MCP; `objectives.md` declara laudos absorbidos en `spec.md` — hallazgo no bloqueante.
- Tracker `linear`: `pbi_archived: false`; cierre issue = DCC/`state_map.done`.