---
feature_name: man-62-sw-cycle-persist-ola-2b
created: "2026-12-02"
process: refactorization
branch_name: refactor/man-62-sw-cycle-persist-ola-2b
persist_ref: docs/refactors/man-62-sw-cycle-persist-ola-2b
tracker_ref: MAN-62
document_id: PBI-SW-PERSIST-CLIENTS-OLA-2B
execution_id: "35859ccb-8819-41f8-ad2c-82f62a046e5e"
norm_ref: features-documentation-pattern
---

# Objetivos — man-62-sw-cycle-persist-ola-2b

## Misión

Migrar los **33 ficheros** escritores y orquestadores de ciclo (Ola 2B — Bloque B; 24 en `execute-process` + 9 tools/scripts; 190 líneas / 214 refs) para consumir los artefactos reales de `MAN-60` (`sw-cycle-persist`, cápsula `sw-cycle-persist-capsule`, `CycleArtifactStorePort`), erradicando prefijos hardcodeados y parsers YAML ad-hoc de `validacion.md`/`objectives.md`, con escritura canónica plural y lectura retrocompatible de históricos.

## Alcance

### Incluido — Bloque B (auditoría HEAD `4544c0ec`, base `MAN-60` @ `e193ee6b`)

**33 ficheros** (190 líneas / 214 referencias literales):

| Fichero | Líneas | Refs | Patrones |
| -- | -- | -- | -- |
| `SddIA/engine/execute-process/src/engine/workspace_init.rs` | 28 | 33 | `docs/features` (16), `docs/fixes` (10), `objectives.md` (6), `validacion.md` (1) |
| `SddIA/engine/execute-process/src/engine/phase_capsules.rs` | 22 | 24 | `docs/features` (10), `docs/fixes` (7), `validacion.md` (4), `objectives.md` (3) |
| `SddIA/engine/execute-process/src/engine/agent_runtime.rs` | 18 | 18 | `docs/features` (11), `docs/fixes` (6), `validacion.md` (1) |
| `SddIA/engine/execute-process/src/engine/tracker_pbi_meta.rs` | 18 | 18 | `objectives.md` (6), `docs/features` (5), `docs/fixes` (4), `validacion.md` (3) |
| `SddIA/engine/execute-process/src/engine/eda_bus_topology.rs` | 13 | 15 | `docs/features` (7), `docs/fixes` (5), `docs/refactors` (3) |
| `SddIA/engine/execute-process/src/engine/lifecycle_phase_action.rs` | 12 | 16 | `docs/fixes` (11), `validacion.md` (3), `objectives.md` (2) |
| `SddIA/scripts/tools/test_kalma2_runtime_timeout.py` | 10 | 10 | `docs/fixes` (6), `docs/features` (4) |
| `SddIA/engine/execute-process/src/engine/executor.rs` | 9 | 9 | `docs/features` (5), `docs/fixes` (3), `validacion.md` (1) |
| `SddIA/engine/execute-process/src/engine/domain_authority.rs` | 6 | 6 | `docs/features` (3), `docs/fixes` (3) |
| `SddIA/engine/execute-process/src/engine/handlers/task_queue_manager.rs` | 6 | 8 | `docs/features` (5), `docs/fixes` (3) |
| `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` | 6 | 6 | `objectives.md` (3), `validacion.md` (2), `docs/fixes` (1) |
| `SddIA/engine/execute-process/src/engine/handlers/tracker_stamp.rs` | 5 | 6 | `docs/features` (4), `docs/fixes` (1), `objectives.md` (1) |
| `SddIA/engine/execute-process/src/engine/linear_direct_cycle_e2e.rs` | 5 | 6 | `docs/features` (5), `docs/fixes` (1) |
| `SddIA/scripts/starter-kit/.SddIA/library/norms/features-documentation-pattern.md` | 4 | 4 | `docs/features` (2), `objectives.md` (1), `validacion.md` (1) |
| `SddIA/engine/execute-process/src/engine/actions.rs` | 3 | 3 | `docs/features` (3) |
| `SddIA/engine/execute-process/src/engine/materialize_fracture_pbi.rs` | 3 | 3 | `docs/features` (2), `validacion.md` (1) |
| `SddIA/engine/execute-process/src/engine/materialize_kaizen_alert_doc.rs` | 3 | 3 | `docs/features` (3) |
| `SddIA/engine/execute-process/src/engine/project_binding.rs` | 3 | 5 | `docs/features` (3), `docs/fixes` (2) |
| `SddIA/engine/execute-process/src/engine/tracker_lifecycle_port.rs` | 2 | 4 | `docs/features` (2), `docs/fixes` (2) |
| `SddIA/engine/execute-process/src/engine/capability_di_reactor.rs` | 1 | 1 | `docs/features` (1) |
| `SddIA/engine/execute-process/src/engine/execution_registry.rs` | 1 | 1 | `docs/features` (1) |
| `SddIA/engine/execute-process/src/engine/tracker_outbound.rs` | 1 | 1 | `docs/features` (1) |
| `SddIA/engine/execute-process/src/engine/handlers/forge_hu.rs` | 1 | 2 | `docs/features` (1), `docs/fixes` (1) |
| `SddIA/engine/execute-process/src/engine/handlers/forge_pbi.rs` | 1 | 2 | `docs/features` (1), `docs/fixes` (1) |
| `SddIA/engine/execute-process/src/engine/handlers/phagocyte_recovered_fracture_pbis.rs` | 1 | 1 | `docs/fixes` (1) |
| `SddIA/engine/execute-process/src/engine/handlers/refine.rs` | 1 | 2 | `docs/features` (1), `docs/fixes` (1) |
| `SddIA/engine/execute-process/tests/common/mod.rs` | 1 | 1 | `docs/features` (1) |
| `SddIA/tools/sddia-artifacts/src/main.rs` | 1 | 1 | `docs/features` (1) |
| `SddIA/scripts/build-release-bundle.sh` | 1 | 1 | `docs/features` (1) |
| `SddIA/scripts/common/sddia_shell_lib.sh` | 1 | 1 | `docs/features` (1) |
| `SddIA/scripts/starter-kit/.SddIA/library/norms/openapi-contract-rest-frontend.md` | 1 | 1 | `docs/features` (1) |
| `SddIA/scripts/tools/kalma2-agent-phase-smoke.sh` | 1 | 1 | `docs/features` (1) |
| `SddIA/scripts/tools/kalma2-evidence-bridge-smoke.sh` | 1 | 1 | `docs/features` (1) |

Superficie consumida (no reabrir): `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist`, `SddIA/tools/sw-cycle-persist`, `SddIA/sddia-core/src/ports/cycle_artifact_store/port.rs`.

### Fuera de alcance

- **Bloque A** (21 ficheros cierre/QA/validación/hooks `pre-push`): acotado a `MAN-61` (Ola 2A).
- Desacople total de `execute-process` respecto a cápsulas ajenas a Core (`MAN-30` — deuda explícita).
- Reabrir arquitectura/contratos de `MAN-60` (D-P1..D-P8) o decisiones D-A1..D-A8 de `MAN-61`.
- Reescritura masiva del histórico `docs/refactor/` → `docs/refactors/`.
- Semillas bajo `docs/todos/` por Tekton/Argos/Mayeuta.

## Criterios de aceptación

- **AC-1 (`K-PREFIX`):** Erradicación total de prefijos hardcodeados (`"docs/features/"`, `"docs/fixes/"`, `"docs/refactors/"`, `"docs/refactor/"`) y parsers YAML ad-hoc de `validacion.md` / `objectives.md` en los **33** ficheros del Bloque B.
  - **Oráculo:** búsqueda determinista sin literales de prefijo/parser ad-hoc en el corpus Bloque B; resolución vía `PersistRef` / manifiestos tipados / `CycleArtifactStorePort`.
- **AC-2 (`K-WRITE-CANON`):** Escritura canónica plural bajo `docs/{features,fixes,refactors}/<slug>`.
  - **Oráculo:** asserts de materialización en rutas plurales; ausencia de escritura nueva hacia `docs/refactor/` singular.
- **AC-3 (`K-READ-LEGACY`):** Lectura retrocompatible de históricos `docs/refactor/` y formato mapa legacy de `checks` **sin mutar** el histórico.
  - **Oráculo:** fixtures/alias legacy leídos correctamente; árbol histórico intacto.
- **AC-4 (`K-REGRESS`):** Cero regresiones en la suite de tests de `execute-process`, tools y scripts auxiliares sobre ramas `feat/`, `fix/` y `refactor/`.
  - **Oráculo:** suite relevante exit 0 en los tres prefijos de rama.
- **AC-5 (`K-ISOLATE-A`):** Cero modificaciones sobre los 21 ficheros del Bloque A acotados a `MAN-61`.
  - **Oráculo:** diff de la ola sin tocar el corpus Bloque A locked.

## Dependencias

- `MAN-61` (Ola 2A / Bloque A) — prerequisito duro (`depends_on`).
- `MAN-60` (`Done` @ `e193ee6b`) — superficie DI/cápsula/puerto a consumir.
- `MAN-59` — contexto/evidencia previa; no bloqueante.
- `MAN-30` — deuda no bloqueante.

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Documentación de fase: un `.md` por acción con frontmatter (`features-documentation-pattern`).
- Materialización de artefactos del piloto solo vía MCP `sddia-workspace-server`.
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- Jerarquía: Acción → Agente → Skill → Tools.
