---
feature_name: aut-337
created: "2026-12-23"
process: bug-fix
branch_name: fix/aut-337
persist_ref: docs/fixes/aut-337
tracker_ref: AUT-337
execution_id: "5e568fb7-e86c-4a50-bf94-bd00a70b5ce8"
agent: dedalo
phase: design
status: design-ready
norm_ref: features-documentation-pattern
phases:
  - id: T0
    name: Ola 0 oráculos en rojo
    status: pending
  - id: T1
    name: Cascada de slug e hidratación pbi_ref/tracker_ref
    status: pending
  - id: T2
    name: Rama y persist_ref tipados desde pr_branch
    status: pending
  - id: T3
    name: Vacunas, rebuild y oráculos verdes
    status: pending
---

# Plan — AUT-337

Blueprint alineado a `spec.md`. Un commit por tarea vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: ola0_red
    name: "Ola 0 — oráculos en rojo"
    intent: "Capturar oracle-red.log: task_slug ciego a pr_branch/pbi_ref; Rama 2 PPR sintetiza feat/ o deja anclas vacías; persist docs/features."
    delegates_to: ["agent:tekton"]
  - id: slug_aliases
    name: "Cascada de slug e hidratación de alias tracker"
    intent: "task_slug lee pr_branch y pbi_ref opaco; hidratar pbi_ref/tracker_ref con set_if_blank."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: branch_persist
    name: "Rama y persist_ref tipados"
    intent: "branch_name vacío copia pr_branch; persist_ref sigue PersistKind del prefijo; label PPR deja de caer siempre a feature."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: rebuild_close
    name: "Vacunas, rebuild y oráculos verdes"
    intent: "aut337_ verdes; regresión core::defaults; rebuild execute-process; KA-TOR-01; implementation.md y execution.md."
    delegates_to: ["agent:tekton", "skill:shell-executor", "tool:sddia-qa", "action:execute-process"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0** | Baseline + `oracle-red.log` **antes** de mutar producto. Evidencia: `fs_read` de `defaults.rs` (L59-77, L100-130, síntesis de rama), `pull_request_review.rs` L27-28, genoma PPR; tabla Reproducción; `sddia-qa run-cargo-test --lib core::defaults` (3 passed, 0 `aut337_`). | AC-1, AC-2, AC-3 |
| **T1** | Cascada D1 + hidratación D6 + helper `opaque_tracker_id`. Vacunas de slug/`pbi_ref` path. | AC-1, AC-4 |
| **T2** | D2–D5 y D8: copiar `pr_branch`, label efectivo, persist inferido o sintético tipado. Vacunas de prefijo y persist. | AC-2, AC-3, AC-5 |
| **T3** | Vacunas `aut337_` completas; regresión `core::defaults`; rebuild `execute-process` debug+release; `implementation.md` / `execution.md`. Git sólo git-manager. Cero `docs/todos/`. Cero mutación de genoma PPR. | AC-1..AC-6 |

## Orden

```text
T0 → T1 → T2 → T3
```

T1 y T2 tocan el mismo módulo; T2 asume slug/alias de T1. T3 cierra.

## Oráculos

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 | `fs_read` fuentes + tabla Reproducción + `core::defaults` | rojo en `oracle-red.log` |
| Post T1 | `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut337_ppr_rama2_pbi` | slug y alias hidratados |
| Post T2 | `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut337_ppr` | prefijo y persist tipados |
| Post T3 | `aut337_` completo + `core::defaults` | regresión verde |
| Post T3 | rebuild workspace debug+release; `verify-compiled-capsules --json` | KA-TOR-01 |
| Post T3 | porcelain entrega vía git-manager | alcance AC-6 |

## Invariantes

- Artefactos del piloto sólo vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: sólo `agent:cumulo` o `Kaizen_Alert_Required`.
- `resolve_pr_branch` y mapeo EDA Rama 1 no se reescriben.
- Defaults no pisan `branch_name` / `persist_ref` ya poblados.
- `pbi_ref` path no alimenta el slug.
- Genoma `pull-request-review.md` intacto.
