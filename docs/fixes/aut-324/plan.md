---
feature_name: aut-324
created: "2026-12-22"
process: bug-fix
branch_name: fix/aut-324
persist_ref: docs/fixes/aut-324
tracker_ref: AUT-324
execution_id: "e0df991b-c303-413b-ade2-402c973350dc"
agent: dedalo
phase: design
status: design-ready
norm_ref: features-documentation-pattern
phases:
  - id: T0
    name: Ola 0 oráculos en rojo
    status: pending
  - id: T1
    name: Contexto filesystem-ops + sello genoma
    status: pending
  - id: T2
    name: Restaurar bin Cargo sw-cycle-persist
    status: pending
  - id: T3
    name: Slug canónico en descubrimiento QA
    status: pending
  - id: T4
    name: Helper ELF en consumidores shell
    status: pending
  - id: T5
    name: Rebuild, oráculos verdes y bitácora
    status: pending
---

# Plan — AUT-324

Blueprint alineado a `spec.md`. Un commit por tarea vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: ola0_red
    name: "Ola 0 — oráculos en rojo"
    intent: "Capturar oracle-red.log con contexto, bin Cargo, manifiesto QA y búsqueda ELF actuales."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: rbac_context
    name: "Contexto filesystem-ops"
    intent: "Alinear genoma e índice; resellar hash vía entity-manager."
    delegates_to: ["agent:tekton", "action:execute-process"]
  - id: cargo_bin
    name: "Bin canónico"
    intent: "[[bin]] name = sw-cycle-persist; package capsule intacto."
    delegates_to: ["agent:tekton"]
  - id: qa_slug
    name: "Descubrimiento QA"
    intent: "capabilities_manifest y verify_compiled_capsules usan identidad canónica; vacuna aut324_."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: shell_elf
    name: "Consumidores shell"
    intent: "Helper único de ELF canónico en lib, hook y test."
    delegates_to: ["agent:tekton"]
  - id: rebuild_close
    name: "Rebuild y oráculos verdes"
    intent: "Recompilar cápsula y sddia-qa; AC-1..AC-5; implementation.md y execution.md."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0** | Baseline + `oracle-red.log` **antes** de mutar producto. Evidencia: genoma, Cargo, `capabilities-manifest`, debug sin ELF canónico, tres shell. | AC-1..AC-4 |
| **T1** | `sw-cycle-persist.md` + fila índice → `filesystem-ops`; `sddia-run.sh --process entity-manager` update tool; hash nuevo. | AC-1 |
| **T2** | `Cargo.toml` cápsula: restaurar bin `sw-cycle-persist`. | AC-2 |
| **T3** | Slug por dirname/genoma en `capabilities_manifest.rs` y `verify_compiled_capsules.rs`; vacuna TempDir `aut324_*`. | AC-3 |
| **T4** | Helper en `sddia_shell_lib.sh`; hook y test lo consumen; `_sddia_is_native_elf` + perfiles Cúmulo. | AC-4 |
| **T5** | Rebuild debug/release de `sw-cycle-persist-capsule` y `sddia-qa`; oráculos verdes; `implementation.md` / `execution.md`. Git sólo git-manager. Cero `docs/todos/`. | AC-1..AC-5 |

## Orden

```text
T0 → T1 ∥ T2 → T3 → T4 → T5
```

T1 y T2 son independientes tras T0. T3 exige T2 para que el ELF post-build coincida con el slug. T4 puede ir en paralelo a T3. T5 cierra.

## Oráculos

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 | `fs_read` + `sddia-qa capabilities-manifest --json` | rojo documentado en `oracle-red.log` |
| Post T1 | `fs_read` genoma/índice | `filesystem-ops`; hash distinto |
| Post T3/T5 | `cargo test -p sddia-qa --lib aut324_` | verde |
| Post T5 | `capabilities-manifest --json` / `verify-compiled-capsules --json` / `verify-tools-index --json` | slug/ELF `sw-cycle-persist`; verify success |
| Post T5 | `bash SddIA/scripts/qa/test-linear-todos-intake-gate.sh` | OK |
| Post T5 | stdin cápsula `resolve_persist_ref` kind `bug-fix` slug `aut-324` | `docs/fixes/aut-324` |

## Invariantes

- Artefactos del piloto sólo vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: sólo `agent:cumulo` o `Kaizen_Alert_Required`.
- Package Cargo de cápsula y de librería sin renombrar.
- Sin fallback de búsqueda al alias `sw-cycle-persist-capsule`.
