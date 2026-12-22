---
feature_name: aut-334
created: "2026-12-22"
process: bug-fix
branch_name: fix/aut-334
persist_ref: docs/fixes/aut-334
tracker_ref: AUT-334
execution_id: "296e2919-446f-40db-87a3-de4274f4a991"
agent: dedalo
phase: design
status: design-ready
norm_ref: features-documentation-pattern
phases:
  - id: T0
    name: Ola 0 oráculos en rojo
    status: done
  - id: T1
    name: Import idempotente por id
    status: done
  - id: T2
    name: compact_versions en atoms y thought
    status: done
  - id: T3
    name: Despacho table en el satélite
    status: done
  - id: T4
    name: Maintain default compact y propagación de table
    status: done
  - id: T5
    name: Genoma, rebuild y oráculos verdes
    status: done
---

# Plan — AUT-334

Blueprint alineado a `spec.md`. Un commit por tarea vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: ola0_red
    name: "Ola 0 — oráculos en rojo"
    intent: "Capturar oracle-red.log con default import, envelope sin table, import sin skip y compact ausente en atoms/thought."
    delegates_to: ["agent:tekton"]
  - id: import_skip
    name: "Import idempotente por id"
    intent: "import_legacy_evolution_json salta ids existentes; vacuna aut334_ de versiones TempDir."
    delegates_to: ["agent:tekton"]
  - id: compact_atoms_thought
    name: "compact_versions atoms y thought"
    intent: "API compact+prune pin 0.37.1 en LanceDbAtomsAdapter y LanceDbThoughtRepo."
    delegates_to: ["agent:tekton"]
  - id: satellite_dispatch
    name: "Despacho table en satélite"
    intent: "evolution.compact_versions lee table y despacha evolution|memory_atoms|thought_graph_collection|all."
    delegates_to: ["agent:tekton", "tool:lancedb-memory-adapter"]
  - id: maintain_cli
    name: "Maintain Canal 1"
    intent: "Default sólo compact; propagar table; orden import luego compact."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: rebuild_close
    name: "Genoma, rebuild y oráculos verdes"
    intent: "Actualizar genomas; recompilar satélite y sddia-qa; AC-1..AC-5; implementation.md y execution.md."
    delegates_to: ["agent:tekton", "tool:sddia-qa", "action:execute-process"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0** | Baseline + `oracle-red.log` **antes** de mutar producto. Evidencia: `fs_read` de `memory_maintain.rs`, `lancedb-memory-adapter/src/main.rs`, `lancedb_evolution_repo/src/lib.rs`, crates atoms/thought; `latest_version_hint.json` de `evolution.lance`. | AC-1..AC-4 |
| **T1** | Skip por `id` en `import_legacy_evolution_json`; `LegacyImportReport`; vacuna segunda pasada sin nuevas `_versions`. | AC-4 |
| **T2** | `compact_versions` en atoms y thought; vacunas idempotencia y filas intactas. | AC-3 |
| **T3** | Satélite lee `table`; despacho; `all`; import expone `skipped_count`; vacunas `aut334_`. | AC-2, AC-3, AC-4 |
| **T4** | Default `[compact_versions]`; validar/propagar `table` (default maintain `all`); orden D7; vacunas QA. | AC-1, AC-2, AC-5 |
| **T5** | Genomas L5; `entity-manager` si hay hash; rebuild debug/release de `lancedb-memory-adapter` y `sddia-qa`; `implementation.md` / `execution.md`. Git sólo git-manager. Cero `docs/todos/`. | AC-1..AC-5 |

## Orden

```text
T0 → T1
T0 → T2
T1 + T2 → T3 → T4 → T5
```

T1 y T2 son independientes tras T0. T3 exige ambas APIs infra. T4 exige el contrato satélite. T5 cierra.

## Oráculos

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 | `fs_read` de fuentes + hint de versiones | rojo en `oracle-red.log` |
| Post T1 | `cargo test -p sddia-infrastructure-lancedb-evolution --lib aut334_` | verde skip/versiones |
| Post T2 | `cargo test -p sddia-infrastructure-lancedb-atoms --lib aut334_` y thought | compact idempotente |
| Post T3 | `cargo test -p lancedb-memory-adapter --lib aut334_` | despacho `table` |
| Post T4 | `cargo test -p sddia-qa --lib aut334_` | default compact + envelope `table` |
| Post T5 | rebuild satélite + `sddia-qa`; `verify-compiled-capsules --json` | KA-TOR-01 |
| Post T5 | porcelain entrega vía git-manager | alcance AC-5 |

## Invariantes

- Artefactos del piloto sólo vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: sólo `agent:cumulo` o `Kaizen_Alert_Required`.
- `sddia-qa` sin deps `lancedb` / `arrow` / `tokio`.
- No umbral AC sobre 904 / 2843 versiones vivas.
- JSON legado retenido.
- Nombre de op satélite `evolution.compact_versions` se conserva.
