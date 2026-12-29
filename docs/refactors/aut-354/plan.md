---

feature_name: aut-354
created: "2026-12-29"
process: refactorization
purpose: "Blueprint de ejecución — retirar atajos ELF git-manager y telegram_fallback hacia invoke_capability (AUT-354)"
phases:
  - id: ola0-red-oracles-baseline
    status: done
  - id: t1-aduana-rbac-fallback
    status: done
  - id: t2-retire-git-manager-shortcut
    status: done
  - id: t3-telegram-fallback-facade
    status: done
  - id: t4-rbac-peaje-wire
    status: done
  - id: regress-lib-ka-tor-close
    status: done
branch_name: refactor/aut-354
persist_ref: docs/refactors/aut-354
tracker_ref: AUT-354
pbi_ref: AUT-354
refinement_execution_id: "038b262d-7734-4cb9-a889-8e6be3f41067"
agent: dedalo
phase: diseno-refactor
status: blueprint-ready
norm_ref: features-documentation-pattern
related_refs: ["AUT-338", "AUT-339", "KA-TOR-01"]
project_slug: core
execution_id: "815d72b6-dc5c-4922-8598-32e4e5464d0f"
---
# Plan — aut-354 (`AUT-354`)

Blueprint alineado a `spec.md`. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`. Alcance = Motor Ola 1b. **No** reabrir laudos `L-*`. Git exclusivamente `skill:git-manager`. Oráculos `sddia-qa` / cargo canónico vía `skill:shell-executor`.

## Fases declarativas

```yaml
phases:
  - id: ola0_red_oracles
    name: "Ola 0 — baseline hermético y oráculos"
    intent: "Registrar git status + presencia de invoke_git_manager* y spawn telegram + baseline --lib de sddia-aduana/execute-process/sddia-qa + recuento P7 + diff sddia-io → oracle-red.log antes de mutar productivo."
    status: done
    delegates_to: ["agent:tekton", "skill:git-manager", "skill:filesystem-manager", "skill:shell-executor"]
  - id: t1_aduana_rbac_fallback
    name: "T1 — Cerbero contexto de cápsula y fallback WASM git-manager"
    intent: "Extender apply_pre_invoke_gates (RBAC cápsula si policies no vacías) y DefaultCapsuleRuntime (markers WASM→nativo si name==git-manager). Tests --lib aduana deny/allow/fallback. CLI policies vacías intacto."
    status: done
    delegates_to: ["agent:tekton", "skill:git-manager", "skill:filesystem-manager", "skill:shell-executor"]
  - id: t2_retire_git_manager
    name: "T2 — retirar invoke_git_manager* y migrar 45 call sites"
    intent: "Helper skill_git_invoke[_for] → invoke_capability Skill git-manager; unwrap L-ERR; D-REPO; ámbito run_process; borrar definiciones L453-520; 0 identificador bajo SddIA/engine/."
    status: done
    delegates_to: ["agent:tekton", "skill:git-manager", "skill:filesystem-manager", "skill:shell-executor"]
  - id: t3_telegram_fallback
    name: "T3 — telegram_fallback por invoke_capability Tool"
    intent: "Eliminar resolve_telegram_tool, resolve_capsule_native y Command::new en telegram_fallback.rs; prefer_wasm false; cápsula ausente Ok((false, error)); 3 call sites invoke_tool_capsule_json intactos."
    status: done
    delegates_to: ["agent:tekton", "skill:git-manager", "skill:filesystem-manager", "skill:shell-executor"]
  - id: t4_rbac_peaje
    name: "T4 — policies no vacías y peaje sin PEC anidado"
    intent: "Helpers pasan requester_policies §2.4 y request de peaje §2.5. Tests toll + deny. P7 y sddia-io."
    status: done
    delegates_to: ["agent:tekton", "skill:git-manager", "skill:filesystem-manager", "skill:shell-executor"]
  - id: regress_close
    name: "T-close — regresión lib + KA-TOR-01 + cierre documental"
    intent: "AC-1..AC-5 verdes; implementation.md/execution.md; handoff Argos validacion.md; cero docs/todos/ desde Tekton. Compilar sddia-invoke por toque de aduana."
    status: done
    delegates_to: ["agent:tekton", "agent:argos", "skill:git-manager", "skill:filesystem-manager", "skill:shell-executor"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline: `skill:git-manager` `status`; confirmar `invoke_git_manager` en `capsules.rs` y `resolve_capsule_native` en `telegram_fallback.rs`; `--lib` tres crates; recuento líneas `execute-process`; `diff_name_only` `SddIA/sddia-io/`. Escribir `oracle-red.log` con AC-1 en rojo. **Cero** cambios productivos. Fijar constante P7. | AC-1 rojo, AC-3 baseline, AC-4 baseline |
| **T1** | Mutar `invoke_capability.rs` (§2.3, §2.4). Tests aduana: deny `filesystem-ops`+git-manager sin spawn; allow `source-control`; fallback markers con doble. `-p sddia-aduana --lib` verde. | AC-2 parcial |
| **T2** | Helper + unwrap + migrar 10 módulos + borrar atajo. Test `aut354_ac1_*` (git) verde. Fail-soft PPR status intacto. `_for` de `workspace_init` conserva dos paths. | AC-1 git, AC-2 unwrap |
| **T3** | Reescribir `telegram_fallback.rs` §4. Test AC-1 telegram verde. Tests ausente/fallo/éxito. Diff vacío en los 3 OOS. | AC-1 telegram, AC-2 telegram |
| **T4** | Cablear ámbito `run_process` + policies + peaje anidado. Test toll en resultado. Recuento P7 ≤ Ola 0. `sddia-io` vacío. | AC-2 RBAC/peaje, AC-3 |
| **T-close** | `RUSTFLAGS=-Dwarnings` tres `--lib`. Rebuild+sello `execute-process`, `sddia-qa`, `sddia-invoke` release+debug. KA-TOR JSON AC-5. `implementation.md` / `execution.md`. Argos `validacion.md`. Cero `docs/todos/` desde Tekton. | AC-1..AC-5 |

## Oráculos por ola

| Momento | Comando / chequeo | Expectativa |
|---------|-------------------|-------------|
| Ola 0 | status git; lectura atajos; tres `--lib`; recuento P7; diff `sddia-io`; test AC-1 | `oracle-red.log`; AC-1 rojo |
| Post T1 | `-p sddia-aduana --lib` filtros RBAC/fallback | deny/allow/markers |
| Post T2 | `-p execute-process --lib aut354_ac1`; unwrap | 0 `invoke_git_manager` productivo |
| Post T3 | AC-1 telegram; tests handler | 0 `resolve_capsule_native` en ese fichero |
| Post T4 | tests peaje/RBAC helper; P7; diff `sddia-io` | AC-2 / AC-3 |
| Cierre | AC-4 tres `--lib` `-Dwarnings`; AC-5 KA-TOR; `validacion.md` | AC-1..AC-5 OK |

Invocación de `sddia-qa`: binario `SddIA/target/{debug,release}/sddia-qa` vía `skill:shell-executor`. Working directory resuelto por Cúmulo. Prohibido `cargo`/`git` crudos.

## Orden y dependencias

```text
T0 → T1 → T2 → T3 → T4 → T-close
```

- `T0` bloquea cualquier mutación productiva (`KZ-PRM-01`).
- `T1` deja la fachada capaz de RBAC cápsula y fallback **antes** de que el orquestador deje de spawnear.
- `T2` exige T1 (fallback git-manager ya en runtime default).
- `T3` independiente de T2 salvo T0; se serializa para un commit por tajo.
- `T4` exige T2+T3 (ambos helpers ya pasan por la fachada).
- `T-close` exige T1–T4 verdes y reseal KA-TOR (incluye `sddia-invoke`).

## Corpus mutable (cerrado)

**Aduana:**

- `SddIA/engine/sddia-aduana/src/engine/invoke_capability.rs`
- `cerbero_di_rbac.rs` solo si el allow de contexto no es reutilizable in situ

**Orquestador:**

- `capsules.rs` + 10 módulos de call sites + `telegram_fallback.rs` + ámbito en `run_process`

**Docs:** `docs/refactors/aut-354/**`

**Prohibido:** mutar `SddIA/sddia-io/**`; tocar los 3 `invoke_tool_capsule_json` telegram; reabrir IO git-manager; añadir handlers/`match process_name`; deps nuevas en `execute-process/Cargo.toml`; `sddia-core` / `sddia-core-memory` / `lancedb-memory-adapter`; binario nuevo; semillas `docs/todos/`; editar genoma de cápsulas a mano; erradicar `Command::new("git")` residual.

## Invariantes de ejecución

- Git exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: solo `agent:cumulo` o `Kaizen_Alert_Required`.
- Oráculo Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- Contrato caller git-manager `Result<Value, String>`; stdin congelado; `capsule_repo` vs `git_repo`.
- Tras mutar `execute-process` o `sddia-aduana`: recompilar y sellar `execute-process`, `sddia-qa` y `sddia-invoke`.
- Compilación selectiva `-p`, `--manifest-path SddIA/Cargo.toml`, `CARGO_TARGET_DIR=SddIA/target`, release + debug. Prohibido `--workspace`.
- Paridad KA-TOR-01 (`SDDIA_ALLOW_STALE_RUNTIME=0`) antes de `delivery-close-cycle`.
- Tekton no escribe `global: APTO` en `validacion.md` (`KZ-PRM-06`).
- P7: líneas `execute-process` no superiores al baseline Ola 0.
