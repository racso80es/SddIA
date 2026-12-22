---
feature_name: aut-333
created: "2026-12-22"
process: bug-fix
branch_name: fix/aut-333
persist_ref: docs/fixes/aut-333
tracker_ref: AUT-333
execution_id: "eb2270f6-9b01-4a8a-8bdc-a3b45c888748"
agent: dedalo
phase: design
status: design-ready
norm_ref: features-documentation-pattern
phases:
  - id: T0
    name: Ola 0 oráculos en rojo
    status: done
  - id: T1
    name: Enum mapper y schema
    status: done
  - id: T2
    name: Vacunas aut333_ y regresión
    status: done
  - id: T3
    name: Rebuild consumidores y bitácora
    status: done
  - id: T4
    name: Oráculos verdes y handoff entrega
    status: done
---

# Plan — AUT-333

Blueprint alineado a `spec.md`. Un commit por tarea vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: ola0_red
    name: "Ola 0 — oráculos en rojo"
    intent: "Capturar oracle-red.log: enum/mapper/schema sin las tres señales; Pareto 2026-12-22 las deja UNCLASSIFIED."
    delegates_to: ["agent:tekton"]
  - id: enum_map_schema
    name: "Enum, mapper y schema"
    intent: "Añadir ProcessInterrupted y CapabilityProviderMismatch; mapear los tres raw_code; sincronizar el enum del schema."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: vaccines
    name: "Vacunas aut333_"
    intent: "Vacunas --lib aut333_ de los 3 casos, afijos y regresión aut225_/aut227_/aut245_/aut253_/aut261_."
    delegates_to: ["agent:tekton", "skill:shell-executor"]
  - id: rebuild_close
    name: "Rebuild y oráculos verdes"
    intent: "Recompilar workspace debug/release; AC-1..AC-5; implementation.md y execution.md."
    delegates_to: ["agent:tekton", "skill:shell-executor", "skill:git-manager"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0** | Baseline + `oracle-red.log` **antes** de mutar enum/mapper/schema. Evidencia: `fs_read` de `execution_telemetry_contracts.rs`, schema y rollup `2026-12-22`. Vacuna `aut333_` en rojo permitida. | AC-1, AC-2, AC-3, AC-4 |
| **T1** | Variantes aditivas; matchers D3/D4/D6; schema D2. Conservar builder y emisores. | AC-1..AC-4 |
| **T2** | Vacunas `aut333_*`; regresión de filtros históricos `--lib` `sddia-io`. | AC-1..AC-5 |
| **T3** | Rebuild workspace debug/release; KA-TOR-01; KZ-PRM-05; `implementation.md` / `execution.md`. Git sólo git-manager. Cero `docs/todos/`. Cero rewrite de rollups. | AC-1..AC-5 |

## Orden

```text
T0 → T1 → T2 → T3
```

T0 es puerta. T1 exige rojo capturado. T2 puede solaparse con T1 si la vacuna se añadió en T0; el verde sólo cuenta tras T1. T3 cierra.

## Oráculos

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 | `fs_read` mapper + schema + rollup | rojo documentado en `oracle-red.log` |
| Post T2 | `sddia-qa run-cargo-test --json -- -p sddia-io --lib aut333_` | verde |
| Post T2 | `sddia-qa run-cargo-test --json -- -p sddia-io --lib aut225_` (y `aut227_` `aut245_` `aut253_` `aut261_`) | regresión verde |
| Post T3 | rebuild workspace + `sddia-qa verify-compiled-capsules --json` | KA-TOR-01 |
| Post T3 | `sddia-qa verify-contracts-parity --json` | required/properties verdes |
| Post T3 | porcelain entrega vía git-manager | alcance AC-5 |

## Cruce RBAC

| `delegates_to` | Contexto | Tekton |
|----------------|----------|--------|
| `agent:tekton` | n/a (agente) | ejecutor de la fase Ejecución |
| `skill:filesystem-manager` | `filesystem-ops` | permitido |
| `skill:git-manager` | `source-control` | permitido |
| `skill:shell-executor` | `system-operations` | permitido (`sddia-qa` / cargo en host) |

## Invariantes

- Artefactos del piloto sólo vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: sólo `agent:cumulo` o `Kaizen_Alert_Required`.
- Conservar `execution_telemetry_build.rs` y emisores.
- Literales SCREAMING: match exacto tras trim.
- Prefijo YAML: `validacion.md frontmatter YAML ilegible:`.
- `SCHEMA_VERSION` permanece `1.1.0`.
- Cero rewrite de `.SddIA/telemetry/`.
