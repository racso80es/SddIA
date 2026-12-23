---
feature_name: aut-338-sddia-aduana-core
created: "2026-12-23"
process: refactorization
purpose: "Blueprint de ejecución — extraer núcleo puro de Aduana a crate lib sddia-aduana (AUT-338)"
phases:
  - id: ola0-red-oracles-baseline
    status: done
  - id: t1-create-sddia-aduana-crate
    status: done
  - id: t2-move-core-kator-envelope
    status: done
  - id: t3-split-capsules-reexport
    status: done
  - id: t4-qa-compat-io-intact
    status: done
  - id: regress-lib-ka-tor-close
    status: done
branch_name: refactor/aut-338-sddia-aduana-core
persist_ref: docs/refactors/aut-338-sddia-aduana-core
tracker_ref: AUT-338
pbi_ref: AUT-338
document_id: PBI-CORE-MOTOR-OLA1-SDDIA-ADUANA-CORE
execution_id: "0923ca58-715a-464d-a9df-ec8505ec743f"
refinement_execution_id: "ecc372d4-50db-4a84-be08-9168cdb545a0"
agent: dedalo
phase: diseno-refactor
status: blueprint-ready
norm_ref: features-documentation-pattern
related_refs: ["AUT-335", "AUT-336", "AUT-337", "MAN-36", "KA-TOR-01"]
project_slug: core
---

# Plan — aut-338-sddia-aduana-core (`AUT-338`)

Blueprint alineado a `spec.md`. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`. Alcance = Motor Ola 1 **(1/4)**. **No** reabrir laudos `L-*`. Git exclusivamente `skill:git-manager`. Oráculos `sddia-qa` / `cargo` vía `skill:shell-executor`.

## Fases declarativas

```yaml
phases:
  - id: ola0_red_oracles
    name: "Ola 0 — baseline hermético y oráculos en rojo"
    intent: "Registrar git status + ausencia de SddIA/engine/sddia-aduana + fallo -p sddia-aduana --lib + baseline --lib execute-process/sddia-qa + gate-no-env-bypass + diff sddia-io → oracle-red.log antes de mutar productivo."
    delegates_to: ["agent:tekton", "skill:git-manager", "skill:filesystem-manager", "skill:shell-executor"]
  - id: t1_create_crate
    name: "T1 — crear crate lib sddia-aduana"
    intent: "Alta SddIA/engine/sddia-aduana (Cargo.toml, lib.rs, módulos vacíos o stubs mínimos), default-members, 0 deps prohibidas, sin src/main.rs."
    delegates_to: ["agent:tekton", "skill:git-manager", "skill:filesystem-manager", "skill:shell-executor"]
  - id: t2_move_core_kator_envelope
    name: "T2 — trasladar env/paths/repo/KA-TOR/envelope"
    intent: "Mover core/{env,env_parse,paths,repo}, engine/{capsule_digest,capsule_paths}, envelope; aplicar D-PATHS, D-FM, D-LAB."
    delegates_to: ["agent:tekton", "skill:git-manager", "skill:filesystem-manager", "skill:shell-executor"]
  - id: t3_split_reexport
    name: "T3 — partir capsules.rs y reexportar"
    intent: "D-SPLIT: primitivas spawn/parse/wasmtime al crate; F5/Cerbero/tracker/git-manager permanecen; shims L-REEXPORT en execute-process; path-dep sddia-aduana."
    delegates_to: ["agent:tekton", "skill:git-manager", "skill:filesystem-manager", "skill:shell-executor"]
  - id: t4_qa_compat_io
    name: "T4 — compat sddia-qa y sddia-io intacto"
    intent: "Confirmar que sddia-qa --lib compila con imports execute_process::*; git diff SddIA/sddia-io/ vacío; sddia-qa/Cargo.toml sin cambio."
    delegates_to: ["agent:tekton", "skill:git-manager", "skill:filesystem-manager", "skill:shell-executor"]
  - id: regress_close
    name: "T-close — regresión lib + KA-TOR-01 + cierre documental"
    intent: "AC-1..AC-6 verdes; implementation.md/execution.md; handoff a Argos validacion.md; cero docs/todos/ desde Tekton."
    delegates_to: ["agent:tekton", "agent:argos", "skill:git-manager", "skill:filesystem-manager", "skill:shell-executor"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético: `skill:git-manager` `status`; listar `SddIA/engine`; `sddia-qa run-cargo-test --json -- -p sddia-aduana --lib` (rojo: package inexistente); baseline `--lib` de `execute-process` y `sddia-qa`; `sddia-qa gate-no-env-bypass --json`; `skill:git-manager` `diff_name_only` de `SddIA/sddia-io/`. Escribir `oracle-red.log`. **Cero** cambios productivos. | AC-1..AC-2 (rojo) |
| **T1** | Crear `SddIA/engine/sddia-aduana/{Cargo.toml,src/lib.rs}` lib-only; deps permitidas §2.2; `SddIA/Cargo.toml` `default-members`; actualizar `SddIA/Cargo.lock`. Oráculo: `-p sddia-aduana --lib` deja de fallar por package ausente (puede ser suite vacía/mínima). | scaffolding AC-1 / AC-2 |
| **T2** | Trasladar L-MOVE salvo núcleo `capsules.rs`: `core/{env,env_parse,paths,repo}`, `engine/{capsule_digest,capsule_paths}`, `envelope`. Cerrar D-PATHS, D-FM, D-LAB. Shims de esos módulos en `execute-process`. Tests colocalizados verdes en `-p sddia-aduana --lib`. | AC-1 parcial, AC-5 envelope |
| **T3** | Partir `capsules.rs` (D-SPLIT). Reexport 1:1 en `execute-process` (`core/mod.rs`, `engine/mod.rs`, `envelope.rs`, `lib.rs` íntegro). `execute-process/Cargo.toml` gana path-dep. Fachada `invoke_tool*` / F5 / Cerbero / `invoke_git_manager*` permanece. `-p execute-process --lib` verde. | AC-1, AC-5, AC-6 scaffolding |
| **T4** | `sddia-qa/Cargo.toml` sin diff; `-p sddia-qa --lib` verde; `git diff -- SddIA/sddia-io/` vacío; lectura `sddia-aduana/Cargo.toml` sin deps prohibidas. | AC-2, AC-6 |
| **T-close** | Rebuild+sello `execute-process` y `sddia-qa` (cierre inverso path-deps). `verify-compiled-capsules --json` AC-4. `gate-no-env-bypass`. Tres `--lib` AC-1. `implementation.md` / `execution.md`. Argos `validacion.md`. Cero `docs/todos/` desde Tekton. | AC-1..AC-6 |

## Oráculos por ola

| Momento | Comando / chequeo | Expectativa |
|---------|-------------------|-------------|
| Ola 0 (rojo) | `sddia-qa run-cargo-test --json -- -p sddia-aduana --lib`; listado `SddIA/engine`; lectura manifiesto destino | Package/directorio ausente → `oracle-red.log` |
| Ola 0 baseline | `-p execute-process --lib`; `-p sddia-qa --lib`; `gate-no-env-bypass --json`; `diff_name_only` `SddIA/sddia-io/` | Baseline documentado; I/O ya vacío |
| Post T1 | `-p sddia-aduana --lib`; lectura `SddIA/engine/sddia-aduana/Cargo.toml` | Crate visible; 0 deps prohibidas |
| Post T2 | `-p sddia-aduana --lib` filtros `env` / `capsule_paths` / `envelope` / `repo` / `paths` | Tests movidos verdes; digest genoma coherente |
| Post T3 | `-p execute-process --lib` | Reexport + D-SPLIT; `invoke_git_manager*` semántica intacta |
| Post T4 | `-p sddia-qa --lib`; diff `SddIA/sddia-io/` | AC-2 / AC-6 |
| Cierre | AC-1 tres `--lib`; AC-3 gate; AC-4 KA-TOR JSON; AC-5 envelope+DA-2; `validacion.md` | AC-1..AC-6 OK |

Invocación de `sddia-qa`: binario `SddIA/target/{debug,release}/sddia-qa` vía `skill:shell-executor`. Working directory resuelto por Cúmulo. Prohibido `cargo`/`git` crudos.

## Orden y dependencias

```text
T0 → T1 → T2 → T3 → T4 → T-close
```

- `T0` bloquea cualquier mutación productiva (`KZ-PRM-01`).
- `T1` desbloquea el destino del traslado.
- `T2` deja el núcleo puro compilable en el crate nuevo.
- `T3` reconecta el orquestador y la fachada pública.
- `T4` mide consumidores sin ampliar alcance.
- `T-close` exige T2–T4 verdes y reseal KA-TOR.

## Corpus mutable (cerrado)

**Alta:**

- `SddIA/engine/sddia-aduana/**`
- `SddIA/Cargo.toml` (`default-members`)
- `SddIA/Cargo.lock`

**Mutación de orquestador:**

- `SddIA/engine/execute-process/Cargo.toml`
- `SddIA/engine/execute-process/src/lib.rs` (solo alineación; bloque público íntegro)
- `SddIA/engine/execute-process/src/core/{mod.rs,env.rs,env_parse.rs,paths.rs,repo.rs}`
- `SddIA/engine/execute-process/src/engine/{mod.rs,capsule_digest.rs,capsule_paths.rs,capsules.rs,workspace.rs}`
- `SddIA/engine/execute-process/src/envelope.rs`
- `SddIA/engine/execute-process/src/main.rs` (imports; CLI intacto)
- Call-sites internos que dejen de resolver tras el shim (`use` únicamente)
- Docs bajo `persist_ref`

**Prohibido:** mutar `SddIA/sddia-io/**`; cambiar imports de `sddia-qa` en este PBI; añadir `src/main.rs` al crate nuevo; mover `parser` / `workspace` / F5 / Cerbero / tracker; alterar semántica `invoke_git_manager*`; semillas `docs/todos/`; editar genoma de cápsulas a mano.

## Invariantes de ejecución

- Git exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: solo `agent:cumulo` o `Kaizen_Alert_Required`.
- Oráculo en rojo Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- `sddia-aduana` no depende de `execute-process`.
- Un crate `lib` sin `src/main.rs` no incrementa `crate_count` KA-TOR.
- Tras mutar fuentes de `execute-process` o path-dep nueva: recompilar y sellar `execute-process` y `sddia-qa`.
- Paridad KA-TOR-01 (`SDDIA_ALLOW_STALE_RUNTIME=0`) antes de `delivery-close-cycle`.
- Tekton no escribe `global: APTO` en `validacion.md` (`KZ-PRM-06`).
