---
feature_name: aut-279-hydrate-resume
created: "2026-12-17"
updated: "2026-12-17"
process: feature
purpose: Estabilización de requisitos — hidratar persist_ref/branch_name/base_branch desde active-executions.json en --resume de bug-fix (AUT-279)
branch_name: feat/aut-279-hydrate-resume
persist_ref: docs/features/aut-279-hydrate-resume
document_id: AUT-279
tracker_ref: AUT-279
phase: mayeuta-stabilization
mayeuta_verdict: ok
norm_ref: features-documentation-pattern
agents: mayeuta
related:
  - AUT-274
  - AUT-275
  - AUT-283
  - SddIA/engine/execute-process/src/engine/execution_registry.rs
  - SddIA/engine/execute-process/src/engine/executor.rs
  - SddIA/engine/execute-process/src/engine/residual_runner.rs
  - SddIA/engine/execute-process/src/core/defaults.rs
  - .SddIA/state/active-executions.json
execution_id: "9ce57ea3-7715-485f-b41a-13a54ceabf20"
anchor_sha: "31117cb0"
effort_est: S
refine_item_id: "8386b955-f618-47a1-b0e2-8960296a20a3"
---

# Clarificación — aut-279-hydrate-resume

Transcript Mayeuta (2026-12-17). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refine-item `8386b955-f618-47a1-b0e2-8960296a20a3` (kaizen → feature; veredicto `refined`; **0** preguntas abiertas).
Fricción observada en ciclo `2026-12-J` (`AUT-274`, `AUT-275`): reinyección manual de anclas en `--resume`.

## D0 — Semilla y evidencia en fuente

| Hecho | Laudo |
|-------|-------|
| Fricción | Con `resume: true` + `execution_id` en `bug-fix`, el operador debe reinyectar `persist_ref`, `branch_name` y `base_branch` aunque ya constan en el registro activo. |
| Registro | `active_execution_entry` persiste `persist_ref` en `.SddIA/state/active-executions.json` (`execution_registry.rs` L205–L221). |
| Lookup | `lookup_active_execution` (L194–L203) existe; hoy solo alimenta waiver de seed / `resume_exempt_required_keys` (L82 vía `resolve_workspace_path_for_seed_waiver`; L97–L116 exime solo `bug_summary`). |
| Hueco | **Ninguna** hidratación de `inputs.persist_ref` desde el registro **antes** de `apply_deterministic_process_defaults` + `validate_process_inputs`. |
| Defaults | `defaults.rs` L100–L130 (`task_slug`) y L155–L195: con `persist_ref` vacío y sin slug/`branch_name`/`tracker_ref`, no hay ancla derivable → validación exige reinyección manual. |
| Orquestadores | `executor::run_generic` llama `apply_deterministic_process_defaults` **antes** de validar (L1133 tip actual; semilla citaba L1110–L1112 — **drift de líneas**). `residual_runner::run_generic` L1138–L1140 idéntico en forma. |
| Contraste AUT-283 | Hidrata `pbi_ref`/cuerpo en `workspace_init` desde `item_ref`/`tracker_ref`. **No** cubre hidratación de anclas de resume desde `active-executions.json`. |
| Talla | **S**. |
| Ancla | SHA `31117cb0` (semilla). |
| `execution_id` | `9ce57ea3-7715-485f-b41a-13a54ceabf20` |
| Rama | `feat/aut-279-hydrate-resume` |

## D1 — Matriz fricción × alcance estabilizado

| Afirmación (semilla) | Laudo |
|----------------------|-------|
| Hidratar `persist_ref` vacío desde `lookup_active_execution` en `--resume` + `execution_id` | **L-HYDRATE** |
| Momento: antes de `apply_deterministic_process_defaults` y `validate_process_inputs` | **L-ORDER** |
| Cubrir `executor` y `residual_runner` (misma precuela) | **L-DUAL** |
| Con `persist_ref` hidratado, `task_slug` + defaults derivan `branch_name` / `base_branch` | **L-DERIVE** |
| Overrides explícitos no vacíos ganan (no pisar) | **L-OVERRIDE** |
| Fail-closed si `execution_id` ausente del índice o sin `persist_ref` usable | **L-FAIL** |
| Ámbito contractual de fricción: `bug-fix` + `resume` | **L-SCOPE** |
| 0 reinyecciones manuales de las tres anclas en ese camino | **L-METRIC** |
| Vacunas unitarias + KA-TOR-01 | **L-TEST** / **L-KATOR** |

## D2 — Laudos (qué / por qué; sin diseño ejecutable)

| ID | Laudo |
|----|-------|
| **L-HYDRATE** | Cuando `resume_requested(inputs)` y hay `execution_id` no vacío, si `persist_ref` del input está vacío/blanco, rellenar desde `lookup_active_execution(repo, execution_id).persist_ref` si el registro lo aporta no vacío. |
| **L-ORDER** | La hidratación MUST ejecutarse **antes** de `apply_deterministic_process_defaults` y de `validate_process_inputs` / `validate_process_inputs_ex`, para que `task_slug` pueda leer el `persist_ref` ya materializado. |
| **L-DUAL** | Aplicar la misma precuela en ambos orquestadores que hoy llaman defaults+validate: `executor::run_generic` y `residual_runner::run_generic`. |
| **L-DERIVE** | Tras hidratar `persist_ref`, reutilizar la cadena existente (`task_slug` ← basename de `persist_ref`; `apply_deterministic_process_defaults` → `branch_name` / `base_branch` / `target_branch`). **No** exigir que el registro almacene `branch_name` (hoy `active_execution_entry` no lo persiste). |
| **L-OVERRIDE** | Si el operador ya envió `persist_ref`, `branch_name` o `base_branch` no vacíos, **no** sobrescribirlos con el registro ni con defaults agresivos. |
| **L-FAIL** | Si no hay entrada, o la entrada carece de `persist_ref` usable: **no** inventar anclas; dejar inputs como están y preservar el fail-closed actual de validación. |
| **L-SCOPE** | Criterio de aceptación primario: camino `bug-fix` + `resume: true` + `execution_id` registrado (fricción AUT-274/AUT-275). Extender a `feature`/`refactorization` solo si Dedalo demuestra simetría contractual sin inflar alcance; **fuera** del mínimo estabilizado aquí. |
| **L-REG** | Reutilizar `lookup_active_execution` / forma de `active_execution_entry`; **0** nuevo almacén; **0** fetch Linear/red en este hueco. |
| **L-ANCHOR** | Evidencia locked de refine-input; reanclar líneas en diseño (drift confirmado en `executor.rs` tip vs L1110–L1112 de semilla). |
| **L-SIZE** | Talla **S**. |
| **L-TEST** | Tests unitarios en `execute-process`: (1) resume+execution_id hidrata `persist_ref` y deriva `branch_name`/`base_branch`; (2) override explícito se preserva; (3) execution_id desconocido / sin `persist_ref` → fail-closed sin inventar. |
| **L-KATOR** | `KA-TOR-01` verde (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`). |
| **L-METRIC** | **0** reinyecciones manuales de `persist_ref`/`branch_name`/`base_branch` en `--resume` de `bug-fix` con `execution_id` presente en `active-executions.json` y `persist_ref` registrado. |
| **L-DOC** | Artefactos bajo `persist_ref` con norma `features-documentation-pattern` (un `.md` por fase + frontmatter). |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-TRACKER** | Sin semillas Kaizen bajo `docs/todos/` (jurisdicción Cumulo / `Kaizen_Alert_Required`). |
| **L-NON-GOALS** | Fuera de alcance: hidratar cuerpo PBI/`refined_requirements` (AUT-283); mutar esquema de `active_execution_entry` para persistir `branch_name`; fetch remoto Linear; materializar `spec.md`/`plan.md`/`tasks.md` en esta fase. |

## Fuera de alcance

- Hidratación de misión/`pbi_ref`/cuerpo refinado en `workspace_init` (cubierto o vecino: AUT-283).
- Ampliar el índice activo con `branch_name`/`base_branch` persistidos.
- Fetch Linear u otras redes en el camino de resume.
- Semillas Kaizen bajo `docs/todos/`.
- Edición de `_agent_handoff.md` (gestión automática del runtime).
- `spec.md` / `plan.md` / `tasks.md` (relevo Dedalo).

## AC (resumen)

| ID | Criterio |
|----|----------|
| CA-1 | Con solo `resume: true` + `execution_id` registrado (sin `persist_ref`/`branch_name`/`base_branch` en input), `bug-fix` hidrata `persist_ref` desde el registro y deriva las otras anclas vía defaults. |
| CA-2 | Inputs no vacíos de `persist_ref`/`branch_name`/`base_branch` no se pisan. |
| CA-3 | `execution_id` ausente del índice o sin `persist_ref` → 0 invención; fail-closed de validación intacto. |
| CA-4 | Misma precuela en `executor` y `residual_runner`. |
| CA-5 | Tests unitarios cubren CA-1…CA-3; `KA-TOR-01` verde. |

## Veredicto

**ok** — 0 preguntas bloqueantes; semilla `refined`; hueco confirmado en fuente; listo para Dedalo (`spec.md` / `plan.md` si aplica).
