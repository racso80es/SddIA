---
feature_name: qa-memory-query-maintain
created: 2026-12-20
updated: 2026-12-20T14:59:14Z
process: feature
phase: Verificación
agent: argos
agents: argos
branch: feat/qa-memory-query-maintain
branch_name: feat/qa-memory-query-maintain
persist_ref: docs/features/qa-memory-query-maintain
tracker_provider: linear
tracker_ref: AUT-306
pbi_ref: AUT-306
document_id: PBI-MEM2-02
execution_id: 8f09d2be-8fe6-407f-9019-f7619ad54a4f
refinement_execution_id: 80936b48-fec9-4b2d-8969-2882cf8310a8
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
delivery_state: ready-for-dcc
pbi_archived: false
approval_status: aprobado
git_manager_invoked: true
git_evidence_source: evidence-bridge-machine-prosthesis_subprocess
formal_execute_process: true
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: d9be71fcb2af561994b9e2e2c9574a6e
evidence_bridge_notes: R1/R2 copia Runtime evidence machine prosthesis_subprocess @ 2026-12-20T14:59:14Z + session prosthesis_subprocess; TECH_FORMAL_EXECUTE_PROCESS / GIT_EVIDENCE_VIA_GIT_MANAGER APTO; digest d9be71fcb2af561994b9e2e2c9574a6e; sin stdout inventado
checks:
  global: APTO
  branch: APTO
  git_changes: APTO
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  ARGOS_NO_KM_WRITE: APTO
  F3_TECH_GATE: APTO
  AC-1: APTO
  AC-2: APTO
  AC-3: APTO
  AC-4: APTO
  AC-5: APTO
  AC-6: APTO
  DOC_OBJECTIVES: APTO
  DOC_CLARIFY: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_GREEN: APTO
  KA_TOR_01: APTO
  L_TRUTH_ORACLE_COHERENCE: APTO
oracle_evidence:
  oracle_green_log: docs/features/qa-memory-query-maintain/oracle-green.log
  custody_execution_md: docs/features/qa-memory-query-maintain/execution.md
  custody_implementation_md: docs/features/qa-memory-query-maintain/implementation.md
  verify_process_integrity: OK
  verify_compiled_capsules: OK — 41/41 binarios nativos presentes y frescos
  verify_tools_index: OK
  dcc_pre_pr_suite: exit=0; 56 passed (custody Tekton oracle-green.log)
  ka_tor_01_custody: binary_count==crate_count; stale_count=0; missing_count=0; success=true (oracle-green + execution)
git_changes:
  branch: feat/qa-memory-query-maintain
  base: main
  source: mcp-sddia-workspace-server.git_status+evidence-bridge
  digest: d9be71fcb2af561994b9e2e2c9574a6e
  paths:
  - SddIA/tools/sddia-qa/src/capabilities_manifest.rs
  - SddIA/tools/sddia-qa/src/lib.rs
  - SddIA/tools/sddia-qa/src/main.rs
  - SddIA/tools/sddia-qa/src/memory_maintain.rs
  - SddIA/tools/sddia-qa/src/memory_query.rs
  - docs/audits/AUT-306.md
  - docs/features/qa-memory-query-maintain/
  porcelain_observed:
  - ' M SddIA/tools/sddia-qa/src/capabilities_manifest.rs'
  - ' M SddIA/tools/sddia-qa/src/lib.rs'
  - ' M SddIA/tools/sddia-qa/src/main.rs'
  - ?? SddIA/tools/sddia-qa/src/memory_maintain.rs
  - ?? SddIA/tools/sddia-qa/src/memory_query.rs
  - ?? docs/audits/AUT-306.md
  - ?? docs/features/qa-memory-query-maintain/
blocking_findings: []
non_blocking_findings:
- Handoff Tekton status=blocked (source_drift inicial) vs custody execution.md + oracle-green.log verdes; Argos privilegia artefactos físicos materializados, no el resumen transcript.
- 'Argos no re-ejecuta cargo/seal/DCC: Cerbero deny verify-compiled-capsules; sddia-qa no en PATH. AC-6/KA-TOR-01/F3 por custody oracle-green.log + execution.md + auditoría estática MCP.'
- Porcelain dirty pre-PR esperado; sin docs/todos/**; pending/ vacío; kitchen sin semillas AUT-306/MEM2.
validated_base_sha: daf17e0cc1aac27192addda94bd59feb2a7f2710
validated_head_sha: 5a0995f39b3b54a9f4621a98b3c320d04bc17ddd
validated_tree_sha: 808560bd5c4ecdd530a10e17006560a63d3bbdb1
diff_digest: sha256:a71ce53b077e5b5fd37be5d4fe636d8981beb6bc24e9881b55e9ef2b6731f0bf
---

# Validación — qa-memory-query-maintain (`AUT-306` / PBI-MEM2-02)

Argos / Verificación. Evidence Bridge `prosthesis_subprocess` @ `2026-12-20T14:59:14Z`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (`verify-process-integrity: OK`; digest `d9be71fcb2af561994b9e2e2c9574a6e`). Session inject: TECH/GIT APTO · notes `(none)`. **Global: APTO** · **verdict: ok**.

## Evidence Bridge (R1/R2) — copia literal

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | machine `prosthesis_subprocess` @ 2026-12-20T14:59:14Z · `formal_evidence_detail: verify-process-integrity: OK` |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | mismo bloque · `git_manager_invoked: true` · digest `d9be71fcb2af561994b9e2e2c9574a6e` |

Sin stdout inventado. Session Runtime evidence: `source: prosthesis_subprocess` · TECH/GIT **APTO**.

## R3 — KM (`RBAC_AUTHORING_KM_POLICY`)

**APTO** — 0 writes Argos bajo `docs/todos/**` esta fase. `docs/todos/pending/` vacío. Kitchen sin semilla AUT-306 / PBI-MEM2-02. Porcelain MCP sin `docs/todos/**`. Provider Linear; Cumulo / `Kaizen_Alert_Required` no usados. Forja Core ≠ este check. `ARGOS_NO_KM_WRITE: APTO`.

## Branch / git

| Hecho | Evidencia |
|-------|-----------|
| Branch inyectada | `feat/qa-memory-query-maintain` |
| Bridge GIT | APTO · digest `d9be71fc…` |
| MCP `git_status` | dirty acotado a sddia-qa (query/maintain + wiring) + persist_ref + `docs/audits/AUT-306.md` |

`branch: APTO`. `git_changes: APTO` vía bridge + porcelain MCP (sin inventar stdout).

## ACs

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | **APTO** | `memory_query.rs`: `resolve_memory_tool_id(CAP_EVOLUTION_STORE)` + `invoke_tool_capsule_json` → `atoms.query`; vacunas envelope/trust/`--json` |
| AC-2 | **APTO** | `memory_maintain.rs`: compact + import vía mismo provider; `normalize_actions`; rechazo `legacy_json_rel` absoluto |
| AC-3 | **APTO** | `SddIA/tools/sddia-qa/Cargo.toml` sin `lancedb`/`arrow`/`tokio`; vacunas `cargo_toml_has_no_store_deps` |
| AC-4 | **APTO** | slugs en `main.rs` usage/match + `lib.rs` mods; SSOT ids `sddia.qa.memory-query.output/1.0.0` / `…maintain…/1.0.0`; custody F5 49 cmds / 5 io_contracts |
| AC-5 | **APTO** | emit + `sanitize_value` + `json_has_absolute_host_paths`; fixtures DA-2 en `--lib` |
| AC-6 | **APTO** | custody `oracle-green.log`: `verify-compiled-capsules: OK — 41/41` (invariante; sin número mágico en AC Argos) |

## Oráculo / F3

`oracle-green.log`: `verify-process-integrity: OK`, `verify-tools-index: OK`, `verify-compiled-capsules: OK`, gates dotenv/contracts sin violaciones, DCC 56 passed. Cascada documental presente (`objectives`→`execution` + `oracle-green.log`). `F3_TECH_GATE: APTO` (proxy R1 + oráculo físico). `blocking_findings: []`.

## Coherencia documental

- Cascada: `objectives`, `clarify`, `spec`, `plan`, `implementation`, `execution`, `oracle-green.log`, `validacion.md`.
- Plan fases `done` 1:1 con `execution.md` (`wire`→`dcc`).
- Fuera de alcance preservado: sin reimplementar MEM2-01/06; sin deps store; `memory-store-status` intacto; 0 writes KM.
- Nota no bloqueante: transcript Tekton `status=blocked` vs custody verde — Argos lauda sobre artefactos físicos, no el resumen.
- `tracker.provider: linear` → `pbi_archived: false`.
- `_agent_handoff.md` no editado por Argos.

## Dictamen

```json
{
  "phase": "Verificación",
  "process": "feature",
  "global": "APTO",
  "verdict": "ok",
  "branch": "feat/qa-memory-query-maintain",
  "persist_ref": "docs/features/qa-memory-query-maintain",
  "TECH_FORMAL_EXECUTE_PROCESS": "APTO",
  "GIT_EVIDENCE_VIA_GIT_MANAGER": "APTO",
  "RBAC_AUTHORING_KM_POLICY": "APTO",
  "blocking": []
}
```