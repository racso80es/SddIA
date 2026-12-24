---
feature_name: aut-342
created: "2026-12-23"
process: bug-fix
branch_name: fix/aut-342
persist_ref: docs/fixes/aut-342
tracker_ref: AUT-342
pbi_ref: AUT-342
execution_id: "807066a3-3245-4fd4-9851-7918415d2f36"
agent: dedalo
phase: design
status: blueprint-ready
effort_est: S
value_class: HIGIENE
norm_ref: features-documentation-pattern
purpose: Blueprint — higiene tests execute-process AUT-342 (DI memoria + identidad git worktree)
phases:
  - id: t0-ola0-red
    name: Ola 0 oráculos en rojo
    status: pending
  - id: t1-aiua-capability-di
    name: Sembrar capability_di en tests aiua_stimulus
    status: pending
  - id: t2-autoseal-git-identity
    name: Aislar identidad git en tests auto-seal
    status: pending
  - id: t3-verify-close
    name: Oráculos verdes y cierre documental de ejecución
    status: pending
---

# Plan — AUT-342

Blueprint alineado a `spec.md`. Un commit por tarea vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: t0-ola0-red
    name: "Ola 0 — oráculos en rojo"
    intent: "Capturar oracle-red.log: 4 failed aiua_stimulus por capability_di.bindings; auto-seal verde con fuga [user] en .git/config."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: t1-aiua-capability-di
    name: "Sembrar DI thought-graph en TempDir de los 4 tests"
    intent: "capability_di.bindings + copia capability-bindings.md; 4 tests aiua_stimulus verdes con ELF presentes."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: t2-autoseal-git-identity
    name: "Identidad git aislada en t_auto_1 y t_aut244"
    intent: "Retirar git config user.*; commits de test con git -c; GIT_* RAII para commit git-manager; [user] del repo invariante."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: t3-verify-close
    name: "Oráculos verdes + implementation.md / execution.md"
    intent: "Filtros --lib verdes; snapshot [user] invariante; P7 tests-only; cero docs/todos/."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0** | Baseline + `oracle-red.log` **antes** de editar `.rs`. Evidencia: `aiua_stimulus::tests` 4 failed; auto-seal 6 passed; `[user]` de `.git/config`; anclas L661-666 / L733-739 / L793-799 / L863-868 y L3366-3382 / L3516-3532. | AC-1, AC-3, AC-4 |
| **T1** | Helper DI + JSON de los 4 tests en `aiua_stimulus.rs`. Conservar early-return ELF y asserts. Cero bypass `SDDIA_MEMORY_PROVIDER` / skip DI. | AC-1, AC-2 |
| **T2** | Retirar `git config` en `t_auto_1` y `t_aut244`; conservar/usar `git -c` en commits probe; guard GIT_* bajo `env_lock`. | AC-3, AC-4 |
| **T3** | Re-correr filtros `--lib`; contrastar snapshot `[user]`; `implementation.md` / `execution.md`; diff P7. Git sólo git-manager. Cero `docs/todos/`. | AC-1..AC-5 |

## Orden

```text
T0 → T1 → T2 → T3
```

T1 y T2 son independientes en código; T0 cierra el rojo de ambos. T3 exige T1 y T2.

## Oráculos

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 | `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aiua_stimulus::tests` | 4 failed; mensaje `capability_di.bindings ausente en Cúmulo` |
| Ola 0 | mismo binario, filtro `evolution_write_before_digest_auto_seal` + lectura `.git/config` | 6 passed; `[user]` mutado por el test (`aut213`/`aut244`) |
| Post T1 | filtro `aiua_stimulus::tests` | 11 passed con ELF debug presentes |
| Post T1 | filtro `memory_provider_resolve::` | regresión DI verde |
| Post T2 | filtro `evolution_write_before_digest_auto_seal` + snapshot `[user]` | 6 passed; `[user]` invariante |
| Post T3 | porcelain vía MCP `git_status` | alcance P7; `?? docs/fixes/aut-342/` documental |

## Invariantes

- Artefactos del piloto sólo vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: sólo `agent:cumulo` o `Kaizen_Alert_Required`.
- P7: sólo tests; 0 deps nuevas; 0 cambios `sddia-io` / `lancedb-memory-adapter`.
- Resolver DI y git-manager frozen I/O intactos.
- `execution.md` cierra literalmente los slugs `t0-ola0-red`, `t1-aiua-capability-di`, `t2-autoseal-git-identity`, `t3-verify-close`.
