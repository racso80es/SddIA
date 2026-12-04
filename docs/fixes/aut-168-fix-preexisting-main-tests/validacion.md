---
feature_name: aut-168-fix-preexisting-main-tests
created: 2026-12-04
process: bug-fix
phase: Verificación
agent: argos
branch_name: fix/aut-168-fix-preexisting-main-tests
persist_ref: docs/fixes/aut-168-fix-preexisting-main-tests
document_id: PBI-CORE-FIX-PREEXISTING-MAIN-TESTS
tracker_ref: AUT-168
execution_id: fc150a90-bed3-4a74-8891-aa20299e3a22
verdict: ok
global: APTO
validated_base_sha: a76b12a3b63cb49568b6c415c2604fe60b91318d
validated_head_sha: 80cffbb271028248d2f87d1aa430db8788afa22f
validated_tree_sha: da42ad6cde18903dd3a2a261e3e0e491e3906da0
diff_digest: sha256:cf6ee502456235e802f1fd8e84a424008731c0fb1c9ffd478982ecb1da874607
---

# Validación — AUT-168

## global

| Campo | Valor |
|-------|-------|
| veredicto | **ok** |
| process | bug-fix |
| phase | Verificación |
| agent | argos |
| persist_ref | `docs/fixes/aut-168-fix-preexisting-main-tests` (PersistKind::Fix) |
| base_sha (spec) | `3c6bb821` |
| execution_id | `fc150a90-bed3-4a74-8891-aa20299e3a22` |

Entrega Tekton cubre F1–F4 del spec: RAII + seed `tracker_ref` en E2E linear, fixture `split_md` desacoplada, paridad contratos sin literal `17`, schemas memory + `index.md` para taxonomy↔disco. Sin mutación de `capability-taxonomy.md` (MAN-30). Sin `#[ignore]` debilitante en los tests del fix (Filtro A).

## checks

### Aduana Evidence Bridge (R1/R2/R3)

Fuente: bloque `### Runtime evidence (machine)` en `_agent_handoff.md` (último, `prosthesis_subprocess` @ `2026-12-04T12:52:22Z`) + sesión prompt.

| Check | Veredicto | Evidencia |
|-------|-----------|-----------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | handoff: `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`; notes `handoff-git-apto` |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | handoff: `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `git_manager_invoked: true`; cápsula MCP `git_status` materializada (no inventada) |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | porcelain git-manager: **cero** paths bajo `docs/todos/**`; Argos/Tekton/Dedalo no materializaron semillas KM (Cumulo / `Kaizen_Alert_Required` no requeridos) |

Nota: bloque Tekton previo (`2026-12-04T12:52:05Z`) tenía `TECH_FORMAL_EXECUTE_PROCESS: NO_APTO` / `formal_execute_process: false`; se copia el veredicto del bloque **posterior** prosthesis (y sesión), no el intermedio.

### Criterios de aceptación (re-oráculos Argos vía MCP `run_check` → `sddia-qa`)

| ID | Check | Veredicto | Evidencia |
|----|-------|-----------|-----------|
| AC-1 | `linear_direct_cycle_e2e` | **APTO** | `5 passed` (ac7–ac10 + `ac7_panic_leaves_porcelain_clean_of_lab_residues`); sin residuos slug `linear-e2e-ac7*` en porcelain |
| AC-2 | `split_md_frontmatter_preserves_capability_taxonomy_catalog` | **APTO** | `1 passed`; fixture inline (`catalog:` / `eda:event-manager` / `## Propósito`); sin ancla `## Directriz Core` |
| AC-3 | `repo_capability_contracts_pass_qa_gate` | **APTO** | `1 passed`; paridad `checked_contracts == indexed_rows` (`>= 1`); sin literal `17` |
| AC-4a | `execute-process --lib` | **APTO** | `1060 passed; 0 failed; 1 ignored` (`--test-threads=1`); ignore preexistente `refresh_process_hash_feature_bugfix` (one-off), no del fix |
| AC-4b | `sddia-qa` (bin; `--lib` N/A) | **APTO** | `60 passed; 0 failed` |
| Filtro A | sin `ignore` debilitante del fix | **APTO** | tests AUT-168 sin `#[ignore]` |
| MAN-30 | taxonomy no mutada a mano | **APTO** | `capability-taxonomy.md` ausente del delta git |
| DA-2 / porcelain lab store | **HALLAZGO** | ver abajo |

**Hallazgo DA-2 (no bloquea veredicto global):** post-suite, git-manager reporta `M .SddIA/lab-linear-store.json` (y en ventanas intermedias `D`). El RAII hace `wipe` del store (testigo panic aserta ausencia), no restore del blob versionado; aislamiento `tempdir`+`SDDIA_REPO_ROOT` quedó fuera del corte (spec: mínimo RAII). Residuo de store lab / `eda-coverage.json` alineado con deuda AUT-148 (fuera de alcance). No hay residuos de slug ac7 en porcelain.

## git_changes

Cápsula nativa MCP `git_status` (git-manager). `gitStdout` observado (no inventado):

```
 M .SddIA/lab-linear-store.json
 M SddIA/core/eda-coverage.json
 M SddIA/engine/execute-process/src/engine/linear_direct_cycle_e2e.rs
 M SddIA/engine/execute-process/src/forges/capability_contract.rs
 M SddIA/engine/execute-process/src/forges/common.rs
 M SddIA/library/norms/capability-contracts/index.md
 M SddIA/tools/sddia-qa/src/verify_capability_contracts.rs
?? SddIA/library/norms/capability-contracts/memory.evolution_store.schema.json
?? SddIA/library/norms/capability-contracts/memory.pref_vector.schema.json
?? SddIA/library/norms/capability-contracts/memory.thought_graph.schema.json
?? docs/audits/AUT-168.md
?? docs/fixes/aut-168-fix-preexisting-main-tests/
```

Clasificación:

| Path | Rol |
|------|-----|
| `linear_direct_cycle_e2e.rs` | producto F1/F2 (RAII, seed tracker_ref, wipe client) |
| `forges/common.rs` | producto F3 (fixture split_md) |
| `verify_capability_contracts.rs` | producto F4 (paridad) |
| `capability_contract.rs` | quita literal rígido de identidad |
| `capability-contracts/index.md` + 3× `memory.*.schema.json` | alineación taxonomy↔disco |
| `docs/fixes/aut-168-…/` | persist Fix (spec/implementation/execution/validacion) |
| `docs/audits/AUT-168.md` | documental auxiliar (no KM) |
| `.SddIA/lab-linear-store.json`, `eda-coverage.json` | ruido lab / suite (no entregable) |

## branch

| Campo | Valor |
|-------|-------|
| branch_name (contrato) | `fix/aut-168-fix-preexisting-main-tests` |
| fuente | frontmatter `execution.md` / prompt runtime |
| base | `main` @ `3c6bb821` (spec) |
| delivery_mode | `branch_pr` |

La cápsula `git_status` no expone nombre de rama; no se inventa `git branch`/`rev-parse` fuera de git-manager.

## Veredicto

**ok** — Evidence Bridge APTO (formal + git + KM); AC-1/2/3/4 re-oraculados en verde; hallazgo no bloqueante de dirty lab-store por wipe RAII (AUT-148 / tempdir pendiente).