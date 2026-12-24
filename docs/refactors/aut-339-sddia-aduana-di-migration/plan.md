---
feature_name: aut-339-sddia-aduana-di-migration
created: "2026-12-24"
process: refactorization
purpose: "Blueprint de ejecución — migrar Cerbero DI, capability DI, execution_guard y peaje a sddia-aduana (AUT-339)"
phases:
  - id: ola0-red-oracles-baseline
    status: done
  - id: t1-deps-ports-helpers
    status: done
  - id: t2-move-di-cerbero-guard-peaje
    status: done
  - id: t3-invoke-capability-facade
    status: done
  - id: t4-reexport-gate-qa-compat
    status: done
  - id: regress-lib-ka-tor-close
    status: done
branch_name: refactor/aut-339-sddia-aduana-di-migration
persist_ref: docs/refactors/aut-339-sddia-aduana-di-migration
tracker_ref: AUT-339
pbi_ref: AUT-339
document_id: PBI-CORE-MOTOR-OLA1-ADUANA-CERBERO-DI-PEAJE
refinement_execution_id: "42fe1cf3-6cc4-4883-afb6-6e648736fa56"
agent: dedalo
phase: diseno-refactor
status: blueprint-ready
norm_ref: features-documentation-pattern
related_refs: ["AUT-338", "KA-TOR-01", "AUT-163", "AUT-169"]
project_slug: core
execution_id: "9d9e5f15-1b14-4b18-9bd8-38057eab7081"
---
# Plan — aut-339-sddia-aduana-di-migration (`AUT-339`)

Blueprint alineado a `spec.md`. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`. Alcance = Motor Ola 1 **(2/4)**. **No** reabrir laudos `L-*`. Git exclusivamente `skill:git-manager`. Oráculos `sddia-qa` / cargo canónico vía `skill:shell-executor`.

## Fases declarativas

```yaml
phases:
  - id: ola0_red_oracles
    name: "Ola 0 — baseline hermético y oráculos"
    intent: "Registrar git status + inventario sddia-aduana sin DI/guard/peaje/fachada + baseline --lib de los tres crates + gate-no-env-bypass + diff sddia-io → oracle-red.log antes de mutar productivo."
    delegates_to: ["agent:tekton", "skill:git-manager", "skill:filesystem-manager", "skill:shell-executor"]
  - id: t1_deps_ports_helpers
    name: "T1 — deps, puertos y helpers residuales"
    intent: "Declarar sddia-process-guard, sddia-io, chrono, uuid, jsonschema. Alta core/frontmatter, engine/{ports,radamanto_cfg,cancel_flag}. execute-process: OrchestratorAduanaPorts + boot_aduana_ports. Cero traslado aún."
    delegates_to: ["agent:tekton", "skill:git-manager", "skill:filesystem-manager", "skill:shell-executor"]
  - id: t2_move_corpus
    name: "T2 — trasladar DI/Cerbero, execution_guard y peaje"
    intent: "Mover los 8 orígenes + tests; aplicar D-FM/D-PATHS/D-RAD/D-PROCDEF/D-PORTS/D-CANCEL/D-LAB/D-SKIP. Shims pub use. aut233_event_1 permanece en execute-process."
    delegates_to: ["agent:tekton", "skill:git-manager", "skill:filesystem-manager", "skill:shell-executor"]
  - id: t3_facade
    name: "T3 — fachada invoke_capability"
    intent: "Exponer invoke_capability(Skill|Tool|Action|Nft) con pipeline §5.1 de spec.md y cuatro tests < 1 ms sobre TempDir/dobles."
    delegates_to: ["agent:tekton", "skill:git-manager", "skill:filesystem-manager", "skill:shell-executor"]
  - id: t4_reexport_gate
    name: "T4 — reexport, LEGACY_SKIP y compat QA"
    intent: "Confirmar reactor y sddia-qa --lib; reescribir 6 rutas LEGACY; invoke_git_manager* intacto; sddia-io diff vacío."
    delegates_to: ["agent:tekton", "skill:git-manager", "skill:filesystem-manager", "skill:shell-executor"]
  - id: regress_close
    name: "T-close — regresión lib + KA-TOR-01 + cierre documental"
    intent: "AC-1..AC-6 verdes; implementation.md/execution.md; handoff a Argos validacion.md; cero docs/todos/ desde Tekton."
    delegates_to: ["agent:tekton", "agent:argos", "skill:git-manager", "skill:filesystem-manager", "skill:shell-executor"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético: `skill:git-manager` `status`; listar `SddIA/engine/sddia-aduana/src/engine`; confirmar ausencia de `invoke_capability` y de módulos DI en destino; baseline `--lib` de `sddia-aduana`, `execute-process`, `sddia-qa`; `gate-no-env-bypass --json`; `diff_name_only` de `SddIA/sddia-io/`. Escribir `oracle-red.log`. **Cero** cambios productivos. | AC-1..AC-3 baseline |
| **T1** | Mutar `sddia-aduana/Cargo.toml` (deps §2). Alta helpers D-FM/D-PORTS/D-RAD/D-CANCEL. Implementar `OrchestratorAduanaPorts` + `boot_aduana_ports` en `execute-process`. Oráculo: `-p sddia-aduana --lib` sigue verde; lectura de manifiesto con path-deps autorizadas y sin `execute-process`. | AC-2 scaffolding |
| **T2** | Trasladar L-MOVE-DI + L-GUARD + L-PEAJE. Cerrar residuales §4. Shims en origen. Reescribir tests D-LAB. `-p sddia-aduana --lib` y `-p execute-process --lib` verdes. | AC-1 parcial, AC-6 scaffolding |
| **T3** | Materializar `invoke_capability` + runtime inyectable. Cuatro tests `< 1 ms`. Reexport opcional desde `execute-process` sin cambiar CLI. | AC-1 fachada |
| **T4** | Sincronizar 6 rutas LEGACY a `SddIA/engine/sddia-aduana/src/engine/...`. `sddia-qa/Cargo.toml` sin diff. `-p sddia-qa --lib` verde. `git diff -- SddIA/sddia-io/` vacío. `invoke_git_manager*` semántica intacta. | AC-2, AC-3, AC-5, AC-6 |
| **T-close** | Rebuild+sello `execute-process` y `sddia-qa`. `verify-compiled-capsules --json` AC-4. Tres `--lib` AC-1. Gate AC-3. `implementation.md` / `execution.md`. Argos `validacion.md`. Cero `docs/todos/` desde Tekton. | AC-1..AC-6 |

## Oráculos por ola

| Momento | Comando / chequeo | Expectativa |
|---------|-------------------|-------------|
| Ola 0 | listado destino; filtro `invoke_capability`; tres `--lib`; gate; diff `sddia-io` | Baseline en `oracle-red.log`; fachada ausente |
| Post T1 | lectura `SddIA/engine/sddia-aduana/Cargo.toml` | path-deps `sddia-process-guard` + `sddia-io`; 0 `execute-process` |
| Post T2 | `-p sddia-aduana --lib`; `-p execute-process --lib` | corpus movido + shims; reactor compila |
| Post T3 | `-p sddia-aduana --lib` filtros `invoke_capability` | 4 kinds; cada test `< 1 ms` |
| Post T4 | `-p sddia-qa --lib`; `gate-no-env-bypass --json`; diff `sddia-io` | AC-2 / AC-3 / AC-6 |
| Cierre | AC-1 tres `--lib`; AC-3; AC-4 KA-TOR JSON; AC-5 git-manager; `validacion.md` | AC-1..AC-6 OK |

Invocación de `sddia-qa`: binario `SddIA/target/{debug,release}/sddia-qa` vía `skill:shell-executor`. Working directory resuelto por Cúmulo. Prohibido `cargo`/`git` crudos.

## Orden y dependencias

```text
T0 → T1 → T2 → T3 → T4 → T-close
```

- `T0` bloquea cualquier mutación productiva (`KZ-PRM-01`).
- `T1` desbloquea puertos y deps antes del traslado.
- `T2` deja el corpus compilable en el crate y shims en el orquestador.
- `T3` exige T2 (Cerbero, guard, peaje, spawn ya en el crate).
- `T4` mide consumidores y el gate.
- `T-close` exige T2–T4 verdes y reseal KA-TOR.

## Corpus mutable (cerrado)

**Alta / crate:**

- `SddIA/engine/sddia-aduana/**`
- `SddIA/Cargo.lock`

**Orquestador:**

- `SddIA/engine/execute-process/src/{lib.rs,main.rs}`
- shims de `cerbero_di_{rbac,envelope}`, `capability_di_{resolver,gate,output_validator}`, `execution_guard/**`, `thermodynamic.rs`, `execution_telemetry_peaje.rs`
- `engine/{mod.rs,process_signals.rs}` + módulo de puertos orquestador
- test `aut233_event_1_*` retenido en `execute-process`
- call-sites `use` / boot

**QA / docs:**

- `SddIA/tools/sddia-qa/src/gate_no_env_bypass.rs`
- docs bajo `persist_ref`

**Prohibido:** mutar `SddIA/sddia-io/**`; reescribir `sddia-process-guard`; cambiar `sddia-qa/Cargo.toml`; añadir `src/main.rs` al crate; mover reactor/batch; alterar semántica `invoke_git_manager*`; semillas `docs/todos/`; editar genoma de cápsulas a mano; añadir filas a `LEGACY_SKIP_PENDING_DI`.

## Invariantes de ejecución

- Git exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: solo `agent:cumulo` o `Kaizen_Alert_Required`.
- Oráculo Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- `sddia-aduana` no depende de `execute-process` ni de `sddia-core` / `sddia-eda-catalog`.
- Un crate `lib` sin `src/main.rs` no incrementa `crate_count` KA-TOR.
- Tras mutar fuentes de `execute-process` o path-dep: recompilar y sellar `execute-process` y `sddia-qa`.
- Paridad KA-TOR-01 (`SDDIA_ALLOW_STALE_RUNTIME=0`) antes de `delivery-close-cycle`.
- Tekton no escribe `global: APTO` en `validacion.md` (`KZ-PRM-06`).
