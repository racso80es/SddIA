---
feature_name: aut-372-diff-seal-v2
created: "2027-01-01"
updated: "2027-01-01"
process: feature
purpose: "Objetivos estabilizados de AUT-372 (PBI-4d): sellado criptográfico diff_seal v2, delivery_close, accept_pr y CI sddia-diff-digest"
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/aut-372-diff-seal-v2
persist_ref: docs/features/aut-372-diff-seal-v2
pbi_ref: AUT-372
tracker_ref: AUT-372
refinement_execution_id: "2bb45f3d-f6a0-4187-ae85-6e4ffe8f84dc"
norm_ref: features-documentation-pattern
value_class: SEGURIDAD
effort_est: M
priority: high
mayeuta_verdict: ok
audit_source: .SddIA/audits/1970-01/9c8b5eb8-0dc5-46ba-b897-35ac4bd4bf6e/audit-report.json
audit_findings:
  - WZ-E3-01
  - WZ-E3-02
depends_on:
  - AUT-370
  - AUT-371
execution_id: "ba6cedb9-8c24-452f-8b42-421d74e25de1"
---
# Objetivos — aut-372-diff-seal-v2

## Misión

Persistencia v2 (**PBI-4d**, hallazgos `WZ-E3-01` y `WZ-E3-02`): habilitar el sellado criptográfico v2 en `diff_seal`, `delivery_close`, `accept_pr`, `sddia-qa` y el workflow CI `sddia-diff-digest`, invirtiendo la exclusión de diff en expedientes v2 (`validacion.json` excluido / `validacion.md` incluido), garantizando convergencia `sealed.payload_sha256 == integrity.state_sha256`, sellando y commiteando `validacion.json` sin mutar la narrativa, y resolviendo anclas `orphan_merge` sin frontmatter YAML, sin regresiones `V1ReadOnly` y respetando íntegramente la Barrera P7.

## Objetivos

| ID | Objetivo | Métrica |
|----|----------|---------|
| **O-1** | Digest epoch-aware | En `V2Strict`, `recompute_digest_excluding_validacion` excluye `docs/**/validacion.json` e incluye `validacion.md`; tamper de `validacion.md` o `MixedSchemaVersion` fallan cerrado en verificación HEAD y `sddia-qa verify-diff-digest` |
| **O-2** | Sello y reseal v2 sobre JSON | DCC y `reseal_validacion_for_branch` usan `patch_state` + `seal` sobre `validacion.json`, convergen `sealed.payload_sha256 == integrity.state_sha256`, preservan `narrative_sha256` y no mutan `validacion.md` |
| **O-3** | Anclas `orphan_merge` v2 | `accept_pr` / `tracker_pbi_meta` / `pr_cycle_proofs` mantienen `.SddIA/proofs/` como primario y añaden fallback epoch-aware (`producer.execution_id` / metadata del sobre) sin YAML en `validacion.md` |
| **O-4** | CI y accept-pr dual v1/v2 | Job `sddia-diff-digest` y `verify-diff-digest` verdes en v1 y v2; rojo ante tamper de narrativa o mezcla de épocas; `validate_for_accept_pr_merge` epoch-aware |
| **O-5** | Calidad, gobernanza y Barrera P7 | Tests filtrados `--lib` + integración `aut372_diff_seal_v2` y `--lib` de `sddia-qa` verdes; `verify-contracts-parity` verde; `KA-TOR-01` (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`); 0 cambios en `sddia-core/`, 0 B en `sddia-io/`, 0 handlers/deps nuevas, presupuesto LOC `<= 109_000` |

## Alcance

**Dentro:**

- `SddIA/engine/execute-process/src/engine/diff_seal.rs` (digest, lectura/verificación de sello, listado CI, reseal, `validate_for_accept_pr_merge`).
- `SddIA/engine/execute-process/src/engine/delivery_close.rs` (`capsule_diff_seal_validacion`: sello y commit de `validacion.json` en v2).
- `SddIA/engine/execute-process/src/engine/accept_pr.rs` (`orphan_merge_for_branch`, gate `diff_seal` de fusión).
- `SddIA/engine/execute-process/src/engine/tracker_pbi_meta.rs` y `pr_cycle_proofs.rs` (fallback de anclas v2).
- `SddIA/engine/execute-process/src/engine/qa_attestation.rs` (`worktree_violations_except_validacion` epoch-aware; paridad de digest con PPR/QA ya cableados en AUT-371).
- `SddIA/engine/execute-process/src/engine/cycle_persist/git_rev_resolver.rs` (digest compartido).
- `SddIA/tools/sddia-qa/src/verify_diff_digest.rs` y `reseal_diff_validacion.rs` (delegan en `diff_seal`; deben observar el comportamiento epoch-aware).
- `.github/workflows/sddia-index-qa.yml` (compatibilidad dual del job `sddia-diff-digest`).
- Helpers de sello/reseal v2 en `sw-cycle-persist` si Dedalo los necesita para **L-RESEAL** / P7 (0 deps nuevas).
- Suite `SddIA/engine/execute-process/tests/aut372_diff_seal_v2.rs` (fuera de P7).

**Fuera:**

- `SddIA/sddia-core/`, `SddIA/sddia-io/`, nuevos handlers y nuevas dependencias en `Cargo.toml`.
- Suite E2E completa v1/v2 (`PBI-4e`) y retirada de scraping v1 (`PBI-5`).
- Escritores v2 de agentes (`plan`, `execution`), cambios de esquema DTO v2, migración de históricos y semillas Kaizen en `docs/todos/`.

## Criterios de aceptación

AC-1 a AC-4 y oráculos de cierre detallados en `clarify.md` (sección **D4**); decisiones vinculantes en **D3** y handoff técnico a Dedalo en **D6**.

## Ley aplicada

- `features-documentation-pattern`.
- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- KM exclusivamente vía `agent:cumulo` o `Kaizen_Alert_Required`.
- Escritura en piloto exclusivamente vía aduana MCP `sddia-workspace-server`.
