---
feature_name: aut-325
created: "2026-12-22"
process: bug-fix
branch_name: fix/aut-325
persist_ref: docs/fixes/aut-325
tracker_ref: AUT-325
execution_id: "f893bfe5-33ca-4245-be23-f584763fc945"
agent: dedalo
phase: design
status: design-ready
norm_ref: features-documentation-pattern
phases:
  - id: T0
    name: Ola 0 oráculos en rojo
    status: done
  - id: T1
    name: Digest L1 alineado al SSOT
    status: done
  - id: T2
    name: Cableado for_persist en callers
    status: done
  - id: T3
    name: Reseal conserva cuerpo y extras
    status: done
  - id: T4
    name: Rebuild, oráculos verdes y bitácora
    status: done
---

# Plan — AUT-325

Blueprint alineado a `spec.md`. Un commit por tarea vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: ola0_red
    name: "Ola 0 — oráculos en rojo"
    intent: "Capturar oracle-red.log con digest L1 divergente, reseal destructivo e inventario de RepoGitRevResolver."
    delegates_to: ["agent:tekton"]
  - id: digest_l1
    name: "Digest L1 alineado"
    intent: "for_persist + delegación a recompute_digest_excluding_validacion; vacunas aut325_ de digest."
    delegates_to: ["agent:tekton"]
  - id: wire_callers
    name: "Cableado for_persist"
    intent: "Callers de digest/verify/reseal construyen el adaptador con persist_ref."
    delegates_to: ["agent:tekton"]
  - id: reseal_preserve
    name: "Reseal conservador"
    intent: "reseal_validacion conserva cuerpo Markdown y claves extra; vacunas aut325_ de reseal."
    delegates_to: ["agent:tekton"]
  - id: rebuild_close
    name: "Rebuild y oráculos verdes"
    intent: "Recompilar crates tocados; AC-1..AC-5; implementation.md y execution.md."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0** | Baseline + `oracle-red.log` **antes** de mutar producto. Evidencia: `fs_read` de `git_rev_resolver.rs`, `diff_seal.rs` (SSOT), `reseal_validacion.rs`; inventario de `RepoGitRevResolver::new`. | AC-1..AC-4 |
| **T1** | Adaptador: `persist_ref`, `for_persist`, `diff_digest` delegado, fail-closed sin persist; vacunas digest `aut325_`. | AC-1, AC-2 |
| **T2** | Actualizar callers productivos hallados en T0. Si no hay callers, documentar el inventario vacío. | AC-2 |
| **T3** | `reseal_validacion.rs`: fusión YAML + cuerpo; vacunas reseal `aut325_`; test legado de secuencia sigue verde. | AC-3, AC-4 |
| **T4** | `cargo test` `aut325_` / `aut191_` / `reseal_`; rebuild debug/release de `execute-process` (y `sddia-qa` si aplica); KA-TOR-01; `implementation.md` / `execution.md`. Git sólo git-manager. Cero `docs/todos/`. Cero diffs en crates prohibidos. | AC-1..AC-5 |

## Orden

```text
T0 → T1 → T2
T0 → T3
T1 + T2 + T3 → T4
```

T1 y T3 son independientes tras T0. T2 exige T1 (`for_persist` debe existir). T4 cierra.

## Oráculos

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 | `fs_read` de los tres fuentes + inventario callers | rojo documentado en `oracle-red.log` |
| Post T1 | `sddia-qa run-cargo-test -- -p execute-process --lib aut325_` | verde (digest) |
| Post T3 | `sddia-qa run-cargo-test -- -p sw-cycle-persist --lib aut325_` | verde (reseal) |
| Post T4 | `run-cargo-test` `aut191_` + `reseal_` | regresión verde |
| Post T4 | rebuild `execute-process` (+ `sddia-qa` si ELF tocado) | KA-TOR-01 |
| Post T4 | porcelain entrega vía git-manager | alcance AC-5 |

## Invariantes

- Artefactos del piloto sólo vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: sólo `agent:cumulo` o `Kaizen_Alert_Required`.
- No tocar `sddia-core`, `sddia-io`, `lancedb-memory-adapter`.
- No cambiar la firma de `GitRevResolverPort`.
- `diff_seal::recompute_digest_excluding_validacion` permanece SSOT del digest de sello.
