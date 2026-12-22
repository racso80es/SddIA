---
feature_name: sw-cycle-persist-rbac-granular
created: 2026-12-22
updated: 2026-12-22
process: feature
phase: Verificación
agent: argos
agents: argos
branch: feat/sw-cycle-persist-rbac-granular
branch_name: feat/sw-cycle-persist-rbac-granular
persist_ref: docs/features/sw-cycle-persist-rbac-granular
tracker_provider: linear
tracker_ref: AUT-328
pbi_ref: AUT-328
execution_id: 5634b3b3-c628-4dc4-a61f-c78f49130752
refinement_execution_id: 50a4e524-97e9-4814-9fd4-4dcacc373832
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
approval_status: aprobado
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: sddia-qa-repo-baseline+git-manager-elf
formal_execute_process: true
sovereign_exception:
  bypass_provisional_ide: 1
  feature_lauded_exception: 1
  laudo: Opción B laudada por el Vértice Biológico — continuidad gobernada hacia verification/doc_closure/delivery-close-cycle sin relajar aduanas hacia main
checks:
  global: APTO
  branch: APTO
  git_changes: APTO
  AC-1: APTO
  AC-2: APTO
  AC-3: APTO
  AC-4: APTO
  AC-5: APTO
  AC-6: APTO
  AC-7: APTO
  KA_TOR_01: APTO
  TOOLS_INDEX: APTO
  DA_2_HYGIENE: APTO
  DOC_OBJECTIVES: APTO
  DOC_CLARIFY: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED: APTO
  DOC_ORACLE_GREEN: APTO
oracle_evidence:
  oracle_red_log: docs/features/sw-cycle-persist-rbac-granular/oracle-red.log
  oracle_green_log: docs/features/sw-cycle-persist-rbac-granular/oracle-green.log
  custody_execution_md: docs/features/sw-cycle-persist-rbac-granular/execution.md
  custody_implementation_md: docs/features/sw-cycle-persist-rbac-granular/implementation.md
  cerbero_di_rbac_tests: 'cargo test -p execute-process --lib cerbero_di_rbac:: -> 17 passed, 0 failed'
  execute_process_lib_tests: cargo test -p execute-process -> 1392 passed, 0 failed, 1 ignored (oracle-green.log)
  workspace_server_tests: cargo test -p sddia-workspace-server -> 30 passed, 0 failed (oracle-green.log)
  verify_compiled_capsules: sddia-qa verify-compiled-capsules --json -> binary_count=41 crate_count=41 stale_count=0 missing_count=0 success=true
  verify_tools_index: sddia-qa verify-tools-index --json -> definitions_count=20 index_count=20 findings_count=0 success=true
  da2_hygiene_scan: python3 DA-2 scan sobre 17 ficheros doc/log (incl. oracle-red.log, oracle-green.log, _agent_handoff.md, docs/audits/AUT-328.md) -> 0 abs host paths, 0 secretos
git_changes:
  branch: feat/sw-cycle-persist-rbac-granular
  base: main
  merge_base: 352e12dbfb7b08a0fc27f8e52767892a39dce0a1
  paths:
  - SddIA/core/eda-coverage.json
  - SddIA/engine/execute-process/src/engine/agent_runtime.rs
  - SddIA/engine/execute-process/src/engine/apto_coherence.rs
  - SddIA/engine/execute-process/src/engine/capability_di_reactor.rs
  - SddIA/engine/execute-process/src/engine/capsules.rs
  - SddIA/engine/execute-process/src/engine/cerbero_di_rbac.rs
  - SddIA/engine/execute-process/src/engine/diff_seal.rs
  - SddIA/engine/execute-process/src/engine/done_gate.rs
  - SddIA/tools/sddia-workspace-server.md
  - SddIA/tools/sddia-workspace-server/src/cerbero.rs
  - SddIA/tools/sddia-workspace-server/src/project.rs
  - SddIA/tools/sddia-workspace-server/src/server.rs
  - docs/features/fixture-lab-done-gate-lab-both/objectives.md
  - docs/features/fixture-lab-done-gate-lab-both/validacion.md
  - docs/features/fixture-lab-done-gate-lab-review/objectives.md
  - docs/features/fixture-lab-done-gate-lab-review/validacion.md
  - docs/features/fixture-lab-done-gate-lab/objectives.md
  - docs/features/fixture-lab-done-gate-lab/validacion.md
  - docs/audits/AUT-328.md
  - docs/features/sw-cycle-persist-rbac-granular/
blocking_findings: []
non_blocking_findings:
- 'Saneamiento colateral AC-6 laudado por el Vértice Biológico: rename _fixture-* -> fixture-lab-* (4 .rs en execute-process: agent_runtime.rs, apto_coherence.rs, diff_seal.rs, done_gate.rs; y 6 docs bajo docs/features/fixture-lab-done-gate-lab*, incluida corrección fixture-lab-done-gate-lab-both/objectives.md:2) habilita AC-6 sobre defecto de slug kebab preexistente en main @ 352e12db.'
- 'Excepción soberana única laudada por el Vértice Biológico (Opción B): 1 [BYPASS_PROVISIONAL_IDE] + 1 excepción soberana laudada en feature para salvar la brecha execution -> verification -> doc_closure del EXEC 5634b3b3-c628-4dc4-a61f-c78f49130752 sin relajar ninguna aduana de delivery-close-cycle ni hacia main.'
- Sello diff_digest y validated_*_sha diferidos a la fase canónica Sello diff validacion de delivery-close-cycle (no inventados manualmente).
- Sin cambios en crates prohibidos (sddia-core/, sddia-io/, lancedb-memory-adapter/, Cargo.lock, .SddIA/, docs/todos/).
validated_base_sha: 352e12dbfb7b08a0fc27f8e52767892a39dce0a1
validated_head_sha: f375e9ed9c976b5c5b3232c2dff98aa6ece0b340
validated_tree_sha: 5bb4c71617eccf07c0fd01ff60a277049b192745
diff_digest: sha256:f772b1e961591c297b6705d431812917c92d545552db6e2c756d6ebcfaf37a01
---

# Validación — sw-cycle-persist-rbac-granular (`AUT-328`)

Auditoría formal **Argos** (Turno 2/3) sobre `docs/features/sw-cycle-persist-rbac-granular` (`PersistKind::Feature`, `AUT-328`, rama `feat/sw-cycle-persist-rbac-granular` desde `main @ 352e12db`).

## Veredicto global

**APTO** (`global: APTO`, `blocking_findings: []`). Todas las pruebas unitarias e integración (`AC-1`..`AC-7`), la higiene `DA-2`, el invariante de cápsulas (`KA-TOR-01`: `binary_count == crate_count`, `41/41`, `stale_count: 0`, `missing_count: 0`, `success: true`) y la alineación documental (`plan.md`, `execution.md`, `implementation.md`) están verificados.

## Matriz de Criterios de Aceptación (`spec.md` §8)

| ID | Resultado | Evidencia verificada |
|----|-----------|----------------------|
| **AC-1** | `APTO` | `cerbero_di_rbac::` **17 passed** (`ac_aut328_allow_ordinary_*` para `read`, `write`, `patch_state`, `validate` con `filesystem-ops`) |
| **AC-2** | `APTO` | `cerbero_di_rbac::` **17 passed** (`CERBERO_RBAC_DENIED` para `seal` sin grant; allow con `tool:sw-cycle-persist#seal` y `allowed_ops`) |
| **AC-3** | `APTO` | Fallo cerrado `CerberoDiCode::RbacDenied` + dead-letter; `action:crypto-broker` y allow por `context` intactos (`oracle-green.log`) |
| **AC-4** | `APTO` | `cargo test -p sddia-workspace-server` **30 passed** (entrada MCP `sw_cycle_persist`, deny default de `seal`, deny `--tool` L115-117) |
| **AC-5** | `APTO` | Reutiliza `resolve_native_capsule` + `invoke_skill` sobre el ELF único `sw-cycle-persist`; `fs_*`/`git_*`/`run_check` intactos |
| **AC-6** | `APTO` | `execute-process` lib **1392 passed, 0 failed, 1 ignored** + `sddia-workspace-server` **30 passed, 0 failed** (`oracle-green.log`) |
| **AC-7** | `APTO` | `sddia-qa verify-compiled-capsules --json`: `binary_count == crate_count` (`41/41`), `stale_count: 0`, `missing_count: 0`, `success: true`; ELF único `sw-cycle-persist` |

## Trazabilidad de laudos soberanos (Vértice Biológico)

1. **Saneamiento colateral AC-6 (laudado)**: el ajuste `_fixture-*` → `fixture-lab-*` en 4 ficheros `.rs` (`agent_runtime.rs`, `apto_coherence.rs`, `diff_seal.rs`, `done_gate.rs`) y 6 documentos `docs/features/fixture-lab-done-gate-lab*` (incluida corrección de `fixture-lab-done-gate-lab-both/objectives.md:2`) corrige un defecto preexistente de slugs kebab en `main @ 352e12db` para habilitar `AC-6` sin dejar referencias rotas. Cuenta con laudo explícito del Vértice Biológico para su admisión en `pull-request-review`.
2. **Excepción soberana única (Opción B, laudada)**: trazada como `1 [BYPASS_PROVISIONAL_IDE]` + `1 excepción soberana laudada en feature` para completar `verification` y dar paso a `delivery-close-cycle` 100 % canónico tras la parada terminal de `EXEC 5634b3b3-c628-4dc4-a61f-c78f49130752` en `execution`. Ninguna aduana de `delivery-close-cycle` ni de fusión hacia `main` es omitida.

## Auditoría de alcance e higiene DA-2

- **Alcance prohibido**: 0 cambios en `SddIA/crates/sddia-core/`, `SddIA/crates/sddia-io/`, `lancedb-memory-adapter/`, `Cargo.lock`, `.SddIA/` y `docs/todos/`.
- **Genoma y cobertura EDA**: `SddIA/tools/sddia-workspace-server.md` actualizado vía `entity-manager` (`sha256:04740a1d...`), correlacionado en `SddIA/core/eda-coverage.json` (`e8f9a0b1-c2d3-4e4f-a5b6-c7d8e9f0a1b2`) y `verify-tools-index --json` (`20/20`, `findings_count: 0`).
- **Higiene DA-2**: escaneo determinista sobre los 17 ficheros de documentación y logs (incluidos `oracle-red.log`, `oracle-green.log`, `_agent_handoff.md` y `docs/audits/AUT-328.md`) y sobre este `validacion.md` con **0 rutas absolutas de host** y **0 secretos**.
- **Coherencia documental**: `plan.md` (`T0`–`T4: done`) alineado con `execution.md` (`status: executed`, `phases_closed: T0..T4`, `phases_open: []`, 0 literales prohibidos).