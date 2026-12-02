---
feature_name: man-62-sw-cycle-persist-ola-2b
created: "2026-12-02"
process: refactorization
purpose: Blueprint de ejecución Ola 2B — migrar Bloque B (escritores/orquestadores) a sw-cycle-persist
phases:
  - ola0-red-oracles-baseline
  - writer-facade-extend
  - migrate-cluster-w1-init-orchestrators
  - migrate-cluster-w2-w3-engine-handlers
  - migrate-cluster-w4-tools-scripts-norms
  - regress-isolation-close
branch_name: refactor/man-62-sw-cycle-persist-ola-2b
persist_ref: docs/refactors/man-62-sw-cycle-persist-ola-2b
tracker_ref: MAN-62
document_id: PBI-SW-PERSIST-CLIENTS-OLA-2B
execution_id: "35859ccb-8819-41f8-ad2c-82f62a046e5e"
agent: dedalo
phase: diseno-refactor
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Plan — man-62-sw-cycle-persist-ola-2b (`MAN-62` / Ola 2B)

Blueprint alineado a `spec.md`. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`. **No tocar Bloque A** (`MAN-61`). **No reabrir** `D-B*` / `D-A*` / `D-P*`. **Reusar** `engine/cycle_persist/` existente.

## Fases declarativas

```yaml
phases:
  - id: ola0_red_oracles
    name: "Ola 0 — baseline hermético y oráculos en rojo"
    intent: "Registrar evidencia git + capturar hits de prefijo/parser en los 33 paths Bloque B y fallo de default refactor→features en workspace_init → oracle-red.log antes de migrar."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: writer_facade
    name: "Extender fachada writer sobre cycle_persist"
    intent: "Opcional write.rs (persist_file_rel / materialize_objectives / write_validacion_canonical) + tests FakeArtifactFs; sin nuevas ops de cápsula ni tocar Bloque A."
    delegates_to: ["agent:tekton"]
  - id: migrate_w1
    name: "Migrar Cluster W1 — init/orquestadores"
    intent: "workspace_init (PersistKind default incl. refactorization), phase_capsules, agent_runtime, tracker_pbi_meta, eda_bus_topology, lifecycle_phase_action → L1 tipado."
    delegates_to: ["agent:tekton"]
  - id: migrate_w2_w3
    name: "Migrar Clusters W2+W3 — engine/handlers/tests EP"
    intent: "executor, domain_authority, handlers (task_queue/tracker_stamp/forge/refine/phagocyte), materialize_*, project_binding, tracker_*, actions, capability_di, execution_registry, linear_e2e, tests/common."
    delegates_to: ["agent:tekton"]
  - id: migrate_w4
    name: "Migrar Cluster W4 — tools/scripts/normas"
    intent: "sddia-artifacts; shell lib/bundle; kalma2-* py/sh; normas starter-kit alineadas a PersistKind/canónico plural vía L2 o proyección tipada."
    delegates_to: ["agent:tekton"]
  - id: regress_close
    name: "Regresión feat/fix/refactor + aislamiento A + cierre"
    intent: "Suite verde tres prefijos + legacy alias/checks; oráculo AC-5 diff sin Bloque A; implementation/execution/validacion; Git solo skill:git-manager."
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético (`skill:git-manager`); ripgrep corpus 33 paths con hits; documentar default erróneo refactor→features; → `oracle-red.log` **antes** de cambios productivos. | AC-1..AC-4 (rojo) |
| **T1** | Extender `cycle_persist/` con helpers writer + unit Fake*; reexports en `mod.rs`. **No** mutar ficheros Bloque A. | scaffolding AC-2/AC-3 |
| **T2** | Migrar W1: `workspace_init`, `phase_capsules`, `agent_runtime`, `tracker_pbi_meta`, `eda_bus_topology`, `lifecycle_phase_action`. | AC-1, AC-2, AC-3 |
| **T3** | Migrar W2+W3 (resto engine/handlers/tests EP listados en `objectives.md` / `spec.md` §2). | AC-1, AC-2, AC-4 |
| **T4** | Migrar W4: `sddia-artifacts`, scripts shell/`kalma2-*`, normas starter-kit. | AC-1, AC-2, AC-4 |
| **T5** | Regresión `feat/`/`fix/`/`refactor/` + alias `docs/refactor/` + mapa legacy checks; checklist AC-5 (diff ≠ Bloque A); `implementation.md`/`execution.md`; Argos `validacion.md`; cero `docs/todos/` desde Tekton/Argos. | AC-1..AC-5 |

## Oráculos por ola

| Momento | Comando / chequeo | Expectativa |
|---------|-------------------|-------------|
| Ola 0 (rojo) | Ripgrep prefijos/parsers en 33 paths; init sin `persist_ref` en `refactorization` | Hits documentados → `oracle-red.log` |
| Post T1 | `cargo test -p execute-process cycle_persist::` | Verde Fake* writer helpers |
| Post T2 | Tests `workspace_init` / phase / tracker_pbi_meta | Persist refactor → `docs/refactors/…`; sin literales de resolución |
| Post T3 | `cargo test -p execute-process` (handlers/materialize) | Verde; escritura plural |
| Post T4 | Smokes `kalma2-*` + cápsula `resolve_persist_ref`; normas sin hardcode de resolución | Paths canónicos |
| Cierre T5 | Ripgrep AC-1 limpio en 33; diff aislamiento A; `validacion.md` | AC-1..AC-5 OK |

## Orden y dependencias

```text
T0 → T1 → T2 → T3 → T4 → T5
```

- `T1` desbloquea materialización tipada compartida (T2–T4).
- `T2` prioritario: mayor densidad de refs y bug de default `refactorization`.
- `T3` depende de fachada L1 estable (T1) y patrones W1 (T2).
- `T4` puede solaparse al final de `T3` si la cápsula L2 y helpers shell ya están definidos; preferir secuencia estricta.
- `T5` solo tras T2–T4 verdes y checklist AC-5.

## Corpus mutable (cerrado)

- Exactamente los **33** ficheros Bloque B listados en `objectives.md`.
- Scaffolding permitido: `engine/cycle_persist/write.rs` (+ `mod.rs` reexports) y deps Cargo menores de crates ya cableados.
- **Prohibido** modificar los **21** ficheros Bloque A (`MAN-61`).
- **Prohibido** nuevas ops en `sw-cycle-persist` / cápsula; **prohibido** reabrir `MAN-30`.

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager` (sin bypass raw destructivo).
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- Oráculo mecánico en rojo en Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- No reescribir `_agent_handoff.md` entero (runtime).
