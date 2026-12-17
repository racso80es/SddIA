---
feature_name: aut-279-hydrate-resume
created: "2026-12-17"
updated: "2026-12-17"
process: feature
purpose: Especificación — hidratar persist_ref desde active-executions en resume (AUT-279)
branch_name: feat/aut-279-hydrate-resume
persist_ref: docs/features/aut-279-hydrate-resume
document_id: AUT-279
tracker_ref: AUT-279
base: main
scope: SddIA/engine/execute-process
norm_ref: features-documentation-pattern
execution_id: "9ce57ea3-7715-485f-b41a-13a54ceabf20"
anchor_sha: "31117cb0"
effort_est: S
agent: dedalo
phase: diseno-blueprint
related:
  - AUT-274
  - AUT-275
  - AUT-283
refine_item_id: "8386b955-f618-47a1-b0e2-8960296a20a3"
---

# Spec — aut-279-hydrate-resume

Consumir `objectives.md` + `clarify.md` (solo lectura). Laudos L-HYDRATE…L-NON-GOALS cerrados; no reabrir.

## Problema

Con `resume: true` + `execution_id`, `bug-fix` exige reinyectar `persist_ref` / `branch_name` / `base_branch` aunque `active_execution_entry.persist_ref` ya está en `.SddIA/state/active-executions.json`. `lookup_active_execution` existe; **no** hidrata inputs antes de `apply_deterministic_process_defaults`.

Anclas tip (drift vs semilla L1110–L1112):

| Locus | Tip |
|-------|-----|
| `executor::run_generic` | defaults → validate ~L1133–L1136 |
| `residual_runner::run_generic` | idéntico ~L1138–L1141 |
| `lookup_active_execution` | `execution_registry.rs` ~L194–L203 |
| `active_execution_entry.persist_ref` | ~L205–L221 |
| `task_slug` ← basename `persist_ref` | `defaults.rs` ~L123–L126 |
| `set_if_blank` branch/base | `defaults.rs` ~L168–L192 |

## Contrato

### D-HYDRATE — Precuela única

Función pública en `execution_registry` (nombre canónico Tekton: `hydrate_persist_ref_from_active_execution`):

```text
fn hydrate_persist_ref_from_active_execution(repo: &Path, inputs: &mut Value) -> Result<(), String>
```

Precondiciones (todas):

1. `resume_requested(inputs) == true`
2. `execution_id` string no vacío (trim)
3. `persist_ref` del input **blank** (`None` / `Null` / `""` / solo whitespace) — misma semántica que `is_blank` de defaults

Acción: `lookup_active_execution(repo, eid)`. Si `Some(entry)` y `entry.persist_ref` usable (string trim no vacío) → `inputs["persist_ref"] =` ese valor. En cualquier otro caso: **no-op** (no inventar; no error de hidratación).

Errores I/O de lookup: propagar `Err` (fail-closed de lectura del índice); ausencia de entrada = no-op.

### D-ORDER — Momento

En **ambos** `run_generic` (`executor`, `residual_runner`):

```text
hydrate_persist_ref_from_active_execution(repo, &mut inputs)?;
apply_deterministic_process_defaults(repo, process_name, process_def, &mut inputs)?;
… resume_exempt_required_keys …
validate_process_inputs_ex(…)?;
```

Prohibido hidratar **después** de defaults.

### D-DERIVE — Anclas derivadas

Tras O1, la cadena existente basta:

- `task_slug` ← basename de `persist_ref` hidratado
- `apply_deterministic_process_defaults` → `branch_name` (`fix|feat|refactor/{slug}`), `base_branch`/`target_branch` (`main` si blank)

**0** ampliación de `active_execution_entry` (no persistir `branch_name`/`base_branch`).

### D-OVERRIDE

Si `persist_ref` / `branch_name` / `base_branch` ya no-blank en input → no pisar (hydrate solo toca `persist_ref` blank; defaults ya usan `set_if_blank`).

### D-FAIL

`execution_id` desconocido o entrada sin `persist_ref` usable → inputs intactos → `validate_process_inputs_ex` falla como hoy.

### D-SCOPE — Agnóstico de proceso en call-site

La precuela **no** filtra por `process_name`. El índice ya guarda `persist_ref` para cualquier proceso; el call-site es compartido. Criterio contractual primario de fricción: **bug-fix** (AC-1). Simetría feature/refactorization = mismo código, sin ACs extra ni inflado.

Contraste AUT-283: hidrata `pbi_ref`/cuerpo en `workspace_init`; **fuera** de este hueco.

### D-TEST / D-KATOR

Vacunas unitarias en crate `execute-process` (módulo `execution_registry` y/o test de integración ligera de la precuela+defaults). `KA-TOR-01`: `sddia-qa verify-compiled-capsules --json` → `success: true`, `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`.

## Criterios de aceptación + oráculos

| AC | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | `resume: true` + `execution_id` en índice con `persist_ref` registrado; input **sin** las tres anclas → tras precuela+defaults, `persist_ref`/`branch_name`/`base_branch` materializados | Test unitario: fixture temp `active-executions.json` + llamada hydrate+`apply_deterministic_process_defaults` (label bug-fix); assert tres claves. Captura rojo Ola 0 → `oracle-red.log`. |
| **AC-2** | Inputs no-blank de las tres anclas no se sobrescriben | Test: input con valores explícitos + registro distinto → valores de input intactos post-hydrate+defaults. |
| **AC-3** | `execution_id` ausente / sin `persist_ref` usable → 0 invención; validación fail-closed | Test: lookup miss o `persist_ref: null` → keys blank permanecen; `validate_process_inputs` (o ex) falla si el contrato exige anclas. |
| **AC-4** | Precuela en `executor::run_generic` **y** `residual_runner::run_generic` **antes** de defaults | Test/assert estructural: ambos call-sites invocan hydrate; orden previo a `apply_deterministic_process_defaults` (unit del helper + grep/símbolos en diff o test que falle si se omite el call). |
| **AC-5** | Tests AC-1…AC-3 verdes; KA-TOR-01 verde | `cargo test --manifest-path SddIA/Cargo.toml -p execute-process --lib` (filtro tests AUT-279) + `sddia-qa verify-compiled-capsules --json`. |

## Fuera de alcance

- Hidratar cuerpo PBI / `refined_requirements` (AUT-283).
- Ampliar esquema `active_execution_entry` con `branch_name`/`base_branch`.
- Fetch Linear / red.
- Semillas bajo `docs/todos/`.
- Mutación genoma process/agents (solo motor `execute-process`).

## Ley de forja

- Git: solo `skill:git-manager`.
- Docs: `features-documentation-pattern` (un `.md` por fase).
- Oráculo primero (KZ-PRM-01): `oracle-red.log` en Ola 0 antes de mutación productiva.
- KM: solo Cumulo / `Kaizen_Alert_Required`.
