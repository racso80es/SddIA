---
feature_name: aut-381
created: "2027-01-01"
process: bug-fix
phase: design
agent: dedalo
branch_name: fix/aut-381
persist_ref: docs/fixes/aut-381
pbi_ref: AUT-381
tracker_ref: AUT-381
execution_id: "cd5623c5-0b37-465b-ba6f-76cb2309fd8e"
base: "624c57b7"
status: ready_for_execution
norm_ref: features-documentation-pattern
dedalo_verdict: ok
---

# Spec — AUT-381: hidratar criterios Linear ante `bug_summary` breve y rollback de init fallido

Entrada: `docs/fixes/aut-381/objectives.md` + `async_inputs.json` (semilla con AC-1..AC-3). Canal tracker: `.SddIA/state/tracker-outbound/AUT-381.jsonl` (solo operaciones `refine-item` / `bug-fix` / `lifecycle-phase-action`). No existe `AUT-381` ni `docs/audits/AUT-381.md` en el árbol; el cuerpo SSOT del PBI no está materializado como fichero local. Este ciclo de diseño arrancó porque `async_inputs.bug_summary` ya incluía `## Criterio de cierre` y `AC-*` (inyección del orquestador). El defecto permanece para el arranque con `bug_summary` breve.

Fix quirúrgico en `workspace_init` + limpieza post-peaje en `executor`. **No** se emite `plan.md`: sin blueprint genómico ni mutación de `bug-fix.md`; este `spec.md` es contrato suficiente para Tekton. Persistencia de este expediente: **V2** (`objectives.json` + `objectives.md`). `spec.md` permanece solo `.md` (slot no pareado).

Raíz de motor: `EP = SddIA/engine/execute-process/src/engine`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` / `objectives.json` | OK — misión, `persist_ref`, `execution_id`, rama `fix/aut-381` |
| Semilla orquestador (`async_inputs.json`) | OK — Catch-22 + AC-1..AC-3 + fuera de alcance |
| Canal `AUT-381.jsonl` | OK — operaciones; sin cuerpo |
| Fichero PBI `AUT-381` / `docs/audits/AUT-381.md` | **Ausente** en FS local (provider Linear) |
| Código vivo | OK — anclas abajo |
| Baseline diseño | `repo-baseline-status`: rama `fix/aut-381`, `HEAD 624c57b7`, `head_eq_main_eq_origin: true`, porcelain `docs/fixes/aut-381/` |
| Oráculos de diseño (esta sesión) | `aut237` 6 passed; `workspace_init` 41 passed; `aut354_ac3_p7_line_budget` passed; `verify-compiled-capsules` `binary_count==crate_count==43`, `stale_count: 0`, `missing_count: 0`, `success: true`; `verify-process-integrity: OK` |
| `oracle-red.log` | **No materializado** en Diseño — Ola 0 obligatoria en Ejecución (Tekton) |
| `plan.md` | **No emitido** |

## Problema

Catch-22 en génesis `bug-fix` v2:

1. `validate_process_inputs` exige `bug_summary` en arranque fresco (`aut237_bug_summary_required_on_fresh_start`). Eso se conserva.
2. `explicit_refined_body` trata cualquier `bug_summary` no vacío como cuerpo SSOT y **retorna antes** de FS local y de `fetch_issue`.
3. Un `bug_summary` breve (sin `AC-*` ni `## Criterio de cierre`) llega a `extract_criteria("bug-fix", …)` y falla `CRITERIA_EXTRACTION_EMPTY`.
4. El `?` de `wire_objectives_relative` (L939) aborta **después** de crear `branch_name`. Solo el gate dirty llama `rollback_stranded_work_branch`. La rama efímera queda.
5. Al cerrar el proceso fallido, `thermodynamic::run` invoca `maybe_record_process_peaje` → `ensure_audit_shell` crea `docs/audits/<PBI>.md` untracked. Ese residuo tampoco se retira.

Reproducción locked:

1. Persistencia v2 por defecto (`resolve_genesis_schema_from(None, Absent) → V2`).
2. `bug-fix` fresco con `tracker_ref` + `bug_summary` breve sin `AC-*` ni `Criterio de cierre`.
3. Observar `CRITERIA_EXTRACTION_EMPTY`.
4. Quedan HEAD en la rama de trabajo (o rama huérfana) y, tras el peaje de cierre, `docs/audits/<tracker_ref>.md` si no existía.

Este ciclo AUT-381 no reprodujo el rojo porque la semilla inyectada ya traía ACs; `objectives.md` muestra Misión breve + tabla AC-1..AC-3.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Cortocircuito | `explicit_refined_body` L561–573 recorre `pbi_body`, `refined_requirements`, `refactor_goal`, `bug_summary`, `description`. `hydrate_refined_body` L588–590 retorna ese cuerpo y no alcanza L608–628 (`fetch_issue`). |
| Fetch remoto | AUT-286 ya hidrata Linear si **no** hay cuerpo explícito y `LifecycleTarget::Remote`. El `bug_summary` breve impide ese camino. |
| Criterios v2 | `extract_criteria` (`sw-cycle-persist` `ops/criteria.rs`): `bug-fix` sin AC ni sección `criterio(s) de cierre` → `CRITERIA_EXTRACTION_EMPTY`. API pública `sw_cycle_persist::ops::extract_criteria`. |
| Cableado | `workspace_init::run` L753 hidrata; L926–939 pasa `refined_body` a `wire_objectives_relative`. |
| Rollback parcial | `rollback_stranded_work_branch` L411–437 solo se invoca en dirty-worktree L806–816. L939 usa `?` sin rollback. Otros `?` post-checkout (fetch/pull/recreate, génesis, `apply_forge_started`) igual. |
| Peaje audit | `llm_interaction_audit::ensure_audit_shell` crea `docs/audits/{tracker}.md` si falta. El dirty-gate ya trata esa ruta como in-scope (`path_in_scope` L216–221). El peaje corre en `thermodynamic::run` **después** de `workspace_init`, también en fallo (`executor` L58–67 y L1719–1729). |
| AUT-237 | `bug_summary` sigue required en fresco; **prohibido** relajarlo cuando no hay `tracker_ref`. |

## Directrices (D1–D7)

| ID | Decisión |
|----|----------|
| **D1** | En `bug-fix`, si hay `tracker_ref` (o ancla opaca hidratable) y `bug_summary` **no** aporta criterios (`extract_criteria("bug-fix", bug_summary, …)` es `Err`), **no** usar `bug_summary` como cuerpo SSOT. Seguir el pipeline actual: FS local por tracker → `fetch_issue`. `bug_summary` puede seguir alimentando la Misión (`distill_mission`). |
| **D2** | Si `bug_summary` sí contiene `AC-*` o `## Criterio(s) de cierre`, el cortocircuito explícito se mantiene (cuerpo local gana). `pbi_body` / `refined_requirements` / `description` no cambian de precedencia salvo que el único explícito sea el `bug_summary` breve. |
| **D3** | Feature / refactorization: **0** cambio de hidratación. `aut286_explicit_refined_wins_over_remote` y `aut283_explicit_refined_wins` siguen verdes. |
| **D4** | Tras `checkout_work_branch` exitoso, **todo** `Err` posterior de `run` (dirty, sync, `wire_objectives_relative`, forge_started, parse V2) ejecuta rollback: volver a `prior_branch`, borrar solo la rama efímera recién creada sin commits (`!resume && !branch_existed` y tip sin commits propios — reutilizar `rollback_stranded_work_branch` + guarda `may_force_delete_ephemeral_work_branch`). |
| **D5** | Snapshot al entrar en `run`: existencia de `docs/audits/<tracker>.md` (ruta `auditsPath`). En rollback, retirar ese fichero **solo** si no existía al inicio **y** está untracked (`??`). No tocar audits preexistentes, `main`, `stash@{*}`, ni otros untracked. |
| **D6** | Como el peaje escribe el audit **después** de un init fallido, `executor` reinvoca la limpieza D5 tras `thermodynamic::run` cuando la fase `workspace_init` quedó `failed`. Sin esa segunda pasada AC-2 no cierra. |
| **D7** | Vacunas `aut381_*`. Ola 0: capturar rojo **antes** del parche. Tests largos de git/rollback preferibles en `execute-process/tests/` (fuera de `walkdir_rs`); helpers/`--lib` compactos permitidos. **0** cambios en `SddIA/sddia-core/`, `0 B` en `SddIA/sddia-io/`, **0** handlers/deps nuevas en `execute-process/Cargo.toml`. No relajar AUT-237. No mutar genoma. |

## Solución

### L1 — No cortocircuitar `bug_summary` breve (AC-1)

En `hydrate_refined_body` / `explicit_refined_body`:

```text
si process_name == "bug-fix"
   y hay tracker_ref (o pbi_ref opaco no-ruta)
   y bug_summary no vacío
   y extract_criteria("bug-fix", bug_summary, seed).is_err():
       ignorar bug_summary como explicit_refined_body
       continuar FS → fetch_issue (camino AUT-286)
si bug_summary sí extrae criterios:
       comportamiento actual (explícito gana)
```

- Reutilizar `sw_cycle_persist::ops::extract_criteria` (ya dependencia de `execute-process`). No duplicar el parser AC.
- `pbi_body` no vacío sigue ganando (cuerpo SSOT explícito de laboratorio).
- Tras hidratar Linear, `refined_body` (L926) alimenta `wire_objectives_relative`; `summary` (L908–912) puede seguir destilando `bug_summary` breve como Misión complementaria.
- Fetch miss: fail-soft actual (cuerpo vacío) puede seguir derivando en `CRITERIA_EXTRACTION_EMPTY`; el rollback L2 limpia residuos. No inventar criterios.

### L2 — Rollback determinista post-rama (AC-2)

Reestructurar `run` para que el tramo posterior al alta de rama no escape por `?` sin cleanup:

```text
capturar prior_branch, branch_existed, audit_existed_before
checkout_work_branch
match { dirty | sync | hydrate ya hecho | wire_objectives | forge_started } {
  Ok(v) => Ok(v),
  Err(e) => {
    rollback_stranded_work_branch(...);
    retirar audit untracked creado en esta corrida;
    Err(e)  // si rollback falla: "{e}; rollback: {restore_err}"
  }
}
```

- `SDDIA_LAB_SKIP_GIT` / perfil sin git: no hay rama que revertir; sí aplica limpieza de audit si el peaje posterior lo crea (D6).
- Resume / rama preexistente: **no** borrar la rama; sí volver a `prior_branch` si se cambió HEAD.
- Commits propios en la rama efímera: **no** `delete_branch` (misma guarda que recreate L855–880).
- Git solo vía `skill_git_invoke_for` (`checkout`, `delete_branch`, `status`). Prohibido `git` raw en producto.

### L3 — Limpieza post-peaje (AC-2)

En `executor` (ambos call sites de `run_workspace_init` L789 y L986, y el cierre con `thermodynamic::run`):

1. Si `workspace_init` falló, tras peaje llamar `cleanup_untracked_audit_created_this_run(repo, tracker_ref, audit_existed_before)`.
2. Borrar solo `docs/audits/<safe(tracker_ref)>.md` si `!audit_existed_before` y porcelain `??`.
3. `maybe_record_friction_on_failure` puede reescribir el audit en fallos posteriores a init exitoso: **fuera de alcance** (init ya OK).

Exponer helpers `pub(crate)` desde `workspace_init` para no duplicar reglas de path/`safe` tracker (`llm_interaction_audit` filtra alfanumérico + `-`).

### L4 — Vacunas (AC-1, AC-2, AC-3 + Ola 0)

| ID | Estímulo | Expectativa |
|----|----------|-------------|
| **T-HYDRATE-1** | `bug-fix` v2 + Linear mock (mismo harness `aut286_*`) + `tracker_ref` + `bug_summary` breve sin AC | `run` Ok; `objectives.json` criteria extraídos del `description` remoto; sin `CRITERIA_EXTRACTION_EMPTY` |
| **T-HYDRATE-2** | Igual pero `bug_summary` con `AC-1:` | no exige fetch; criteria del summary; regresión explícito |
| **T-HYDRATE-3** | `feature` + `refined_requirements` + remoto | `aut286_explicit_refined_wins_over_remote` intacto |
| **T-ROLL-1** | Repo git fixture (estilo `aut174` / dirty abort) + init que fuerce fallo en `wire_objectives_relative` (p. ej. `bug-fix` v2 sin criterios hidratables, fetch miss) | HEAD = rama previa; `refs/heads/<branch_name>` ausente si era efímera; `stash` OID intacto |
| **T-ROLL-2** | Tras T-ROLL-1, simular peaje (`append_interaction` / `ensure_audit_shell`) y limpieza D6 | `docs/audits/<PBI>.md` ausente si no existía; si existía tracked/untracked previo, bytes intactos |
| **T-ROLL-3** | Fallo dirty actual | `run_dirty_outside_scope_aborts_without_system_fracture` sigue verde |
| **T-237** | Suite `aut237` | 6 tests verdes; fresco sin `bug_summary` → `INPUT_VALIDATION` |

Nombres sugeridos: `aut381_bugfix_brief_summary_hydrates_linear_criteria`, `aut381_bugfix_summary_with_acs_skips_fetch`, `aut381_wire_objectives_failure_rolls_back_ephemeral_branch`, `aut381_failed_init_removes_untracked_audit_created_this_run`.

**Ola 0 (KZ-PRM-01):** antes del parche productivo, Tekton captura rojo de los filtros `aut381` (los tests nuevos deben fallar sobre HEAD actual):

```text
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut381
```

Si los tests de rollback viven en `tests/`, filtrar por nombre (`run-cargo-test` deniega `--test`; AUT-373). Log → `docs/fixes/aut-381/oracle-red.log`.

### L5 — Higiene de entrega (AC-3)

| Gate | Criterio |
|------|----------|
| Tests | `aut381_*` verdes; `aut237` 6/6; `workspace_init` regresión; `--lib` execute-process filtrado |
| P7 | `0` `SddIA/sddia-core/`; `0 B` `SddIA/sddia-io/`; `0` handlers/deps `execute-process/Cargo.toml`; `aut354_ac3_p7_line_budget` ≤ 109000 (base PBI `106704`) |
| KA-TOR-01 | `verify-compiled-capsules --json`: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. Blast: recompilar `execute-process` (+ `sddia-qa` si se toca) release+debug |
| Genoma | `0` mutación `bug-fix.md` / agents / norms |
| Git producto | solo `skill:git-manager` |

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | `bug-fix` v2 con `tracker_ref` + `bug_summary` breve sin `AC-*` / `Criterio de cierre` hidrata SSOT desde Linear (`fetch_issue`) y `extract_criteria("bug-fix", …)` no devuelve `CRITERIA_EXTRACTION_EMPTY`. L561–590 no cortocircuita en ese caso. `bug_summary` puede quedar como Misión complementaria. | T-HYDRATE-1 (+ T-HYDRATE-2 contraste) |
| **AC-2** | Fallo en `wire_objectives_relative` (L939) o cualquier init posterior al alta de rama/peaje: HEAD = rama previa; solo se borra la rama efímera nueva sin commits; se retira `docs/audits/<PBI>.md` untracked creado en esa corrida; `main`, `stash@{*}` y ficheros preexistentes intactos. | T-ROLL-1 + T-ROLL-2 |
| **AC-3** | `aut237_bug_summary_required_on_fresh_start` y regresión `--lib` / `execute-process/tests/` verdes; Barrera P7 intacta; KA-TOR-01. | `sddia-qa run-cargo-test -- -p execute-process --lib aut237`; filtros `aut381` / `workspace_init`; `aut354_ac3_p7_line_budget`; `verify-compiled-capsules --json` |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `EP/workspace_init.rs` | D1–D5: no cortocircuitar summary breve; rollback unificado post-rama; snapshot/limpieza audit; tests `aut381_*` compactos |
| `EP/executor.rs` | D6: limpieza post-peaje si init falló |
| `EP/llm_interaction_audit.rs` | **Sin cambio** de peaje; solo reutilizar path/`ensure` en tests |
| `SddIA/engine/execute-process/tests/aut381_*.rs` | Rollback git + peaje (fuera de P7) |
| `sw-cycle-persist` `ops/criteria.rs` | **Sin cambio** de `extract_criteria`; solo consumo |
| `SddIA/sddia-core/`, `SddIA/sddia-io/`, `execute-process/Cargo.toml` | **0** |
| `docs/fixes/aut-381/` | `oracle-red.log` en Ola 0; `implementation.md` / `execution.md` / `validacion.md` en fases posteriores |

## Fuera de alcance

- Relajar `aut237_bug_summary_required_on_fresh_start` en arranques sin `tracker_ref`.
- Cambios en `SddIA/sddia-core/` o `SddIA/sddia-io/`.
- Handlers o dependencias nuevas en `execute-process/Cargo.toml`.
- Reescribir `extract_criteria` / umbral `NAME_MAX_CHARS`.
- Convertir este persist ni mutar genoma `bug-fix.md`.
- Semillas Kaizen bajo `docs/todos/`.
- Borrar audits preexistentes o revertir appends de peaje sobre ficheros que ya existían.
- Rollback de fases posteriores a un `workspace_init` exitoso.

## Riesgos / no-regresión

- Summary breve **con** `tracker_ref` ahora pega a Linear: tests lab deben mockear fetch (`LabOutboundEnvGuard` / store AUT-286); sin mock, fail-soft + EMPTY + rollback (aceptable).
- `extract_criteria` sobre summary breve es `Err`; no usar ese `Err` como único detector si el summary trae prosa `AC-1` accidental — el parser ya ignora menciones en prosa (`criteria_bold_ac_prefix_and_prose_mention_ignored`).
- Segunda pasada post-peaje: si se omite, AC-2 queda rojo aunque la rama se restaure.
- `delete_branch --force` solo si la guarda de commits efímeros lo permite; un falso positivo destruiría trabajo.
- P7: no inflar `workspace_init.rs` con fixtures git largos; moverlos a `tests/`.
- Recuento P7 de esta sesión: oráculo verde; el total exacto no lo imprime `aut354` (Tekton lo mide en T0).

## Dependencias

| Ítem | Relación |
|------|----------|
| AUT-237 | `bug_summary` required en fresco |
| AUT-283 / AUT-286 | hidratación FS / Linear |
| AUT-373 | génesis v2 por defecto |
| AUT-174 | fixtures git / stash / rama efímera |
| `depends_on: []` | origen: desvío P.X en frío sobre AUT-373 detectado en AUT-379 |

## Remisiones

| Ítem | Destino |
|------|---------|
| Cortocircuito | `workspace_init.rs` L561–590, L753 |
| Fetch | L608–628 |
| Wire / EMPTY | L929–939; `ops/criteria.rs` `ERR_EMPTY` |
| Rollback dirty | L411–437, L806–816 |
| Peaje audit | `llm_interaction_audit.rs` `ensure_audit_shell`; `thermodynamic::run` |
| Oráculo | `sddia-qa run-cargo-test -- -p execute-process --lib aut381` / `aut237` |

## Nota blueprint

No se emite `plan.md`: cambio acotado a hidratación condicionada + rollback de init/peaje + vacunas. Contrato completo (Ola 0/1, L1–L5, AC-1..3) en este `spec.md`.

## Ley aplicada

- `features-documentation-pattern`; proceso `bug-fix`; Dedalo no produce código de producto.
- Git de producto exclusivamente vía `skill:git-manager`.
- KM / `docs/todos/`: esta fase no escribe semillas.
- Aduana MCP `sddia-workspace-server` para artefactos bajo `persist_ref`.
