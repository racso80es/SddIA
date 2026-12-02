---
feature_name: man-61-sw-cycle-persist-ola-2a
created: "2026-12-02"
process: refactorization
branch_name: refactor/man-61-sw-cycle-persist-ola-2a
persist_ref: docs/refactors/man-61-sw-cycle-persist-ola-2a
tracker_ref: MAN-61
document_id: PBI-SW-PERSIST-CLIENTS-MIGRATION
execution_id: "6173c339-6fce-49a0-844d-12399f06037e"
norm_ref: features-documentation-pattern
---

# Objetivos — man-61-sw-cycle-persist-ola-2a

## Misión

Migrar los **21 ficheros** operativos de cierre, QA, validación y hooks (Ola 2A — Bloque A) para consumir los artefactos reales de `MAN-60` (`sw-cycle-persist`, cápsula `sw-cycle-persist`, `CycleArtifactStorePort`), erradicando prefijos hardcodeados y parsers YAML ad-hoc de `validacion.md`/`objectives.md`, y cerrando los fallos de cierre/QA sobre ramas `refactor/` evidenciados en `MAN-59`.

## Alcance

### Incluido — Bloque A (auditoría HEAD `4544c0ec`, base `MAN-60` @ `e193ee6b`)

**21 ficheros** (19 literales — 226 líneas / 267 refs — + 2 hooks dinámicos):

| Fichero | Líneas | Refs | Patrones |
| -- | -- | -- | -- |
| `SddIA/engine/execute-process/src/engine/diff_seal.rs` | 82 | 112 | `validacion.md`, `docs/features`, `docs/fixes`, `docs/refactors`, `objectives.md` |
| `SddIA/engine/execute-process/src/engine/parental_close_gate.rs` | 30 | 34 | `objectives.md`, `validacion.md`, `docs/features`, `docs/fixes`, `docs/refactors` |
| `SddIA/engine/execute-process/src/engine/apto_coherence.rs` | 26 | 26 | `validacion.md`, `docs/features` |
| `SddIA/engine/execute-process/src/engine/pull_request_review.rs` | 21 | 23 | `docs/fixes`, `validacion.md`, `docs/refactors`, `docs/features`, `objectives.md` |
| `SddIA/engine/execute-process/src/engine/done_gate.rs` | 15 | 16 | `docs/features`, `objectives.md`, `validacion.md`, `docs/fixes` |
| `SddIA/engine/execute-process/src/engine/qa_attestation.rs` | 14 | 15 | `validacion.md`, `docs/features` |
| `SddIA/engine/execute-process/src/engine/ppr_review_verdict.rs` | 8 | 8 | `validacion.md`, `docs/fixes` |
| `SddIA/engine/execute-process/src/engine/validacion_runtime_parity.rs` | 6 | 6 | `docs/features` |
| `SddIA/engine/execute-process/src/engine/accept_pr.rs` | 4 | 4 | `docs/features`, `objectives.md` |
| `SddIA/engine/execute-process/src/engine/delivery_close.rs` | 4 | 4 | `validacion.md`, `docs/refactors`, `docs/features` |
| `SddIA/engine/execute-process/src/engine/route_domain_core.rs` | 4 | 4 | `docs/fixes`, `docs/features` + `Local_QA_Requested` |
| `SddIA/tools/sddia-qa/src/gate_allowlist_ratchet.rs` | 3 | 4 | `docs/features`, `docs/fixes` |
| `SddIA/tools/sddia-qa/src/gate_evolution.rs` | 2 | 2 | `docs/fixes` |
| `SddIA/tools/sddia-qa/src/migrate_evolution_history.rs` | 2 | 2 | `docs/features` |
| `SddIA/tools/sddia-qa/src/iota_ci_smoke.rs` | 1 | 1 | `docs/features` |
| `SddIA/tools/sddia-qa/src/reseal_diff_validacion.rs` | 1 | 1 | `validacion.md` |
| `SddIA/tools/sddia-qa/src/verify_diff_digest.rs` | 1 | 1 | `validacion.md` |
| `SddIA/engine/execute-process/tests/fixtures/fracture-corpus/d8310429-accept-pr-seal-hygiene.json` | 1 | 2 | `docs/features`, `validacion.md` |
| `SddIA/scripts/qa/test-linear-todos-intake-gate.sh` | 1 | 2 | `docs/features`, `objectives.md` |
| `SddIA/scripts/qa/git-hooks/hook_common.sh` *(dinámico)* | — | — | `resolve_persist_ref()` + `Local_QA_Requested` |
| `SddIA/scripts/qa/git-hooks/pre_push_gate.sh` *(dinámico)* | — | — | `resolve_persist_ref`, `Local_QA_Requested`, `reseal-diff-validacion` |

Superficie consumida (no reabrir): `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist`, `SddIA/tools/sw-cycle-persist`, `SddIA/sddia-core/src/ports/cycle_artifact_store/port.rs`.

### Fuera de alcance

- **Bloque B** (33 ficheros escritores/orquestadores — 24 en `execute-process` + 9 tools/scripts; 214 refs): diferido a `MAN-62` (`PBI-SW-PERSIST-CLIENTS-OLA-2B`).
- Desacople total de `execute-process` respecto a cápsulas ajenas a Core (`MAN-30` — deuda explícita).
- Reabrir arquitectura/contratos de `MAN-60` (D-P1..D-P8) o `capsule-json-io` v2 (`MAN-59`).
- Reescritura masiva del histórico `docs/refactor/` → `docs/refactors/`.
- Semillas bajo `docs/todos/` por Tekton/Argos/Mayeuta.

## Criterios de aceptación

- **AC-1 (`K-PREFIX`):** Erradicación total de prefijos hardcodeados (`"docs/features/"`, `"docs/fixes/"`, `"docs/refactors/"`, `"docs/refactor/"`) y parsers YAML ad-hoc de `validacion.md` / `objectives.md` en los **21** ficheros del Bloque A.
  - **Oráculo:** búsqueda determinista sin literales de prefijo/parser ad-hoc en el corpus Bloque A; resolución vía `PersistRef` / manifiestos tipados.
- **AC-2 (`K-PARENTAL`):** Retirada definitiva de la necesidad de `SDDIA_LAB_SKIP_PARENTAL_CLOSE_GATE=1` sobre ramas `refactor/`.
  - **Oráculo:** cierre parental / suite de regresión en verde en `refactor/` sin el bypass lab.
- **AC-3 (`K-RESEAL`):** `sddia-qa reseal-diff-validacion` tipado con `GitSha40` — imposible persistir `validated_head_sha: HEAD` literal.
  - **Oráculo:** tests/construcción tipada; intento de `HEAD` rechazado; SHA 40-hex aceptado.
- **AC-4 (`K-QA-RESOLVE`):** `verify-diff-digest` y `Local_QA_Requested` (`route_domain_core.rs`, `hook_common.sh`, `pre_push_gate.sh`) resuelven rutas y manifiestos exclusivamente vía `sw-cycle-persist` / cápsula / `CycleArtifactStorePort`.
  - **Oráculo:** asserts de resolución canónica; ausencia de paths inventados o YAML crudo en esos puntos.
- **AC-5 (`K-REGRESS`):** Suite de tests de regresión en verde para ramas `feat/`, `fix/` y `refactor/` (lectura retrocompatible de históricos `docs/refactor/` y formato mapa legacy de `checks`).
  - **Oráculo:** suite relevante exit 0 en los tres prefijos de rama / fixtures de alias y legacy checks.
- **AC-6 (`K-ISOLATE-B`):** Cero modificaciones sobre los 33 ficheros del Bloque B diferidos a `MAN-62`.
  - **Oráculo:** diff de la ola sin tocar el corpus Bloque B locked.

## Dependencias

- `MAN-60` (`Done` @ `e193ee6b`) — prerequisito duro.
- `MAN-59` — evidencia de fallos que esta ola cierra en Bloque A.
- `MAN-62` — Bloque B diferido; fuera de alcance.
- `MAN-30` — deuda no bloqueante.

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Documentación de fase: un `.md` por acción con frontmatter (`features-documentation-pattern`).
- Materialización de artefactos del piloto solo vía MCP `sddia-workspace-server`.
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- Jerarquía: Acción → Agente → Skill → Tools.
