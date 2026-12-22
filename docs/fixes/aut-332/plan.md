---
feature_name: aut-332
created: "2026-12-22"
process: bug-fix
branch_name: fix/aut-332
persist_ref: docs/fixes/aut-332
tracker_ref: AUT-332
execution_id: "809f4770-cf34-45c5-b624-fb3f226a2ee3"
agent: tekton
phase: execution
status: execution-done
norm_ref: features-documentation-pattern
phases:
  - id: T0
    name: Ola 0 oráculos en rojo
    status: done
  - id: T1
    name: Resolutor cli_inputs en lib
    status: done
  - id: T2
    name: Cablear rama seal-capsules
    status: done
  - id: T3
    name: Vacunas aut332_ y regresión
    status: done
  - id: T4
    name: Rebuild execute-process y bitácora
    status: done
---

# Plan — AUT-332

Blueprint alineado a `spec.md`. Un commit por tarea vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: ola0_red
    name: "Ola 0 — oráculos en rojo"
    intent: "Capturar oracle-red.log: rama --seal-capsules ignora --inputs-file; parse_args sí lo lee."
    delegates_to: ["agent:tekton"]
  - id: cli_inputs
    name: "Resolutor cli_inputs"
    intent: "Extraer resolve_seal_capsule_inputs: paridad --inputs/--inputs-file, fail-closed, rechazo mutuo."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: wire_main
    name: "Cablear --seal-capsules"
    intent: "main.rs delega en el helper; run_cli permanece."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: vaccines
    name: "Vacunas aut332_"
    intent: "Vacunas --lib aut332_ (--inputs, --inputs-file, fail-closed, rechazo mutuo) y regresión aut186_."
    delegates_to: ["agent:tekton", "skill:shell-executor"]
  - id: rebuild_close
    name: "Rebuild y oráculos verdes"
    intent: "Recompilar execute-process debug/release; AC-1..AC-5; implementation.md y execution.md."
    delegates_to: ["agent:tekton", "skill:shell-executor", "skill:git-manager"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0** | Baseline + `oracle-red.log` **antes** de mutar el resolutor. Evidencia: `fs_read` de `main.rs` (rama `--seal-capsules` y `parse_args`). Vacuna en rojo o humo CLI del ELF actual permitidos. | AC-1 |
| **T1** | Módulo `engine/cli_inputs.rs` + `pub mod` en `engine/mod.rs`. Algoritmo D1–D6. | AC-1..AC-4 |
| **T2** | `main.rs` rama `--seal-capsules` llama al helper; errores a stderr `exit 1`; éxito a `capsule_seal::run_cli`. | AC-1, AC-5 |
| **T3** | Vacunas `aut332_*`; regresión `aut186_` de `capsule_seal`. | AC-1..AC-4 |
| **T4** | Rebuild debug/release `execute-process`; KA-TOR-01; KZ-PRM-05; `implementation.md` / `execution.md`. Git sólo git-manager. Cero `docs/todos/`. | AC-1..AC-5 |

## Orden

```text
T0 → T1 → T2 → T3 → T4
```

T0 es puerta. T1 puede incluir vacunas que fallen en HEAD (evidencia Ola 0). El verde sólo cuenta tras T2. T4 cierra.

## Oráculos

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 | `fs_read` `main.rs` rama `--seal-capsules` + `parse_args` | rojo documentado en `oracle-red.log` |
| Post T3 | `sddia-qa run-cargo-test --json -- -p execute-process --lib aut332_` | verde |
| Post T3 | `sddia-qa run-cargo-test --json -- -p execute-process --lib aut186_` | regresión verde |
| Post T4 | rebuild `execute-process` + `sddia-qa verify-compiled-capsules --json` | KA-TOR-01 |
| Post T4 | humo CLI `--seal-capsules --inputs-file` con `dry_run: true` | payload del fichero aplicado |
| Post T4 | porcelain entrega vía git-manager | alcance AC-5 |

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
- `capsule_seal::run_cli` / inventario / `names` intactos.
- `parse_args` de `--process` no cambia precedencia en este fix.
- Otras ramas tempranas (`--publish-ecst`, query EDA) fuera de alcance.
- Fallback cápsula se conserva sólo si no hay `--inputs` ni `--inputs-file`.
