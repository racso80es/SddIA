---
feature_name: aut-283
created: "2026-12-17"
process: bug-fix
phase: design
branch_name: fix/aut-283
persist_ref: docs/fixes/aut-283
tracker_ref: AUT-283
execution_id: "b4f6e0dd-3eac-4fee-a587-0502c2d6955a"
priority: high
effort_est: S
value_class: FRICCION
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-235
  - AUT-65
  - AUT-75
---

# Spec — AUT-283: hidratar `pbi_ref` y cuerpo refinado en `workspace_init` desde `item_ref`/`tracker_ref`

Entrada: `objectives.md` + semilla orquestador (anclas L620–L633 / L770–L783) + código vivo.
Fix quirúrgico en handler nativo `workspace_init`. **No** se emite `plan.md`: sin blueprint genómico ni mutación de proceso; `bug-fix` no exige plan; este `spec.md` es contrato suficiente para Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión / `persist_ref` / `execution_id` / `branch_name` / proceso alineados (instance-root; no legible vía `fs_read` MCP cache-root — consumido por proyección PersistKind::Fix / lectura de diseño) |
| Semilla orquestador | OK — hidratar `pbi_ref` + cuerpo refinado cuando `feature` recibe `item_ref`/`tracker_ref` sin `refined_requirements` |
| Código vivo | OK — anclas abajo; cadena de resolución local ya existe fuera de `workspace_init` |
| Precedentes | OK — AUT-235 (persist_ref relativo); `task_queue_manager::load_pbi_body`; `tracker_markdown_apply::resolve_markdown_by_tracker_ref`; `lifecycle_phase_action::resolve_local_item_path`; `distill_mission` |
| `plan.md` | **No emitido** — 1 touchpoint productivo (`workspace_init.rs`) + vacunas `#[cfg(test)]` |

Nota MCP 1×N: `fs_*` materializa bajo el `project_root` del piloto (cwd Core / cache workspace). `objectives.md` vive en instance-root `docs/fixes/aut-283/`; este `spec.md` se proyecta al mismo `persist_ref` relativo (PersistKind::Fix / AUT-278). No editar `_agent_handoff.md`.

## Problema

`workspace_init::run` construye la misión y el frontmatter de `objectives.md` solo desde inputs de cuerpo explícitos y `pbi_ref`:

1. **Cuerpo (`refined`)** — L620–L627 toma, en orden, `pbi_body` → `refined_requirements` → `refactor_goal` → `bug_summary` → `description`. **No** contempla `item_ref` / `tracker_ref` / `issue_ref`, ni carga el markdown local del ítem.
2. **`pbi_ref_meta`** — L629–L633 solo lee `inputs.pbi_ref`. Si el operador (o un despacho post-`refine-item`) pasa `item_ref`/`tracker_ref` opacos (`AUT-…`) **sin** `pbi_ref` ni `refined_requirements`, `pbi_ref_meta` queda `None`.
3. **Materialización** — L770–L783: con `refined` vacío, `summary = "{process_label} {task_name}"` (misión genérica); `pbi_line` ausente → `objectives.md` sin `pbi_ref:` y sin misión del PBI.

Efecto en `feature` (y simétrico en `bug-fix`/`refactorization` si usan las mismas claves de cuerpo): Fase 1 «éxito» con contexto hueco; Mayeuta/Dedalo reciben semilla trivial; peaje dirty / `lifecycle_forge_started` / `Work_Initiated` no ven ancla de ítem (`resolve_tracker_ref` tampoco incluye `item_ref`).

Cadena típica:

```text
./sddia-run.sh --process feature \
  --input item_ref=AUT-NNN   # o tracker_ref=AUT-NNN
  # sin refined_requirements / pbi_body / pbi_ref

workspace_init::run
  → refined = ""
  → pbi_ref_meta = None
  → objectives.md misión = "feature <slug>"   ★
  → sin línea pbi_ref:                        ★
```

Contraste: `task_queue_manager::build_child_inputs` sí carga `pbi_body` cuando hay `pbi_ref` fichero y rellena `refined_requirements`/`bug_summary`. El hueco es el camino **directo** a `workspace_init` con refs opacas de tracker.

## Reproducción (locked)

```text
# Lab (SDDIA_LAB_SKIP_GIT=1)
# TempRepo con docs/todos/pending/<slug>.md cuyo frontmatter trae tracker_ref: AUT-283-FIXTURE
# (o artifact_path resoluble vía file_tracker_adapter fetch_issue)

workspace_init::run(repo, json!({
  "feature_name": "aut283-hydrate",
  "branch_name": "feat/aut283-hydrate",
  "persist_ref": "docs/features/aut283-hydrate",
  "item_ref": "AUT-283-FIXTURE",   // sin refined_requirements ni pbi_ref
  "base_branch": "main"
}), "feature")

# Pre-fix (rojo):
#   objectives.md → Misión == "feature aut283-hydrate" (o equivalente genérico)
#   frontmatter sin pbi_ref:
# Post-fix (verde):
#   frontmatter pbi_ref: AUT-283-FIXTURE (o ruta relativa del markdown si se elige D3-path)
#   Misión = distill_mission(cuerpo del markdown del ítem) no vacía / no genérica
```

Anclas de código (Tekton ancla a símbolos; líneas = tipado al diseño):

| Símbolo / zona | Rol |
|----------------|-----|
| `workspace_init::run` L620–L633 | ★ Lectura `refined` + `pbi_ref_meta` sin hidratar refs opacas |
| `workspace_init::run` L770–L783 | Consume `refined`/`pbi_ref_meta` → `objectives_body` |
| `distill_mission` | Ya destila cuerpo PBI (FM + título + primer párrafo) |
| `tracker_markdown_apply::resolve_markdown_by_tracker_ref` | Resuelve markdown local por issue opaco |
| `task_queue_manager::load_pbi_body` | Lee cuerpo si `pbi_ref` es ruta de fichero |
| `llm_interaction_audit::resolve_tracker_ref` | `tracker_ref`/`pbi_ref`/`issue_ref` — **sin** `item_ref` |
| `pbi_ref_from_inputs` / `emit_work_initiated_fail_soft` | Solo `pbi_ref` explícito |

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Contrato de entrada | `feature` documenta `refined_requirements`; operadores / puentes post-refine usan `item_ref`/`tracker_ref` opacos. |
| Handler | `workspace_init` asume cuerpo ya materializado en inputs; no reutiliza el resolutor local de ítem. |
| Alias incompleto | `item_ref` no entra en `resolve_tracker_ref` ni en `pbi_ref_from_inputs`. |
| Consecuencia documental | `objectives.md` nace sin ancla PBI ni misión destilada → cascada Dedalo/Tekton degradada. |

## Directrices (D1–D6)

| ID | Decisión |
|----|----------|
| **D1** | Hidratar **antes** de construir `objectives_body`, en `workspace_init::run` (mismo sitio L620–L633). No mover la lógica a Mayeuta ni al runtime Python. |
| **D2** | Precedencia de cuerpo: inputs explícitos (`pbi_body` → `refined_requirements` → `refactor_goal` → `bug_summary` → `description`) **ganan**. Solo si el resultado trim está vacío y hay ancla de ítem, cargar cuerpo local. |
| **D3** | Precedencia de `pbi_ref` documental: `pbi_ref` explícito **gana**. Si ausente: `item_ref` → `tracker_ref` → `issue_ref` (primer no vacío). Valor opaco `AUT-…` es válido en frontmatter (paridad `looks_like_issue_identifier` / emit Work_Initiated). Si `pbi_ref` es ruta `.md` existente, usarla también como fuente de cuerpo vía `load_pbi_body`. |
| **D4** | Carga de cuerpo: (a) si ancla es ruta fichero → `load_pbi_body`; (b) si es issue opaco → `resolve_markdown_by_tracker_ref` + `read_to_string`. **Fail-soft**: si no hay fichero / adapter falla → conservar misión genérica actual; **no** tumbar `workspace_init`. Sin fetch Linear de red en este fix (lab + file-provider primero). |
| **D5** | Propagar anclas hidratadas al peaje y lifecycle de la misma invocación: vista local `inputs` (clone o parches en `Value`) con `pbi_ref` y, si faltaba, `tracker_ref` (= ancla opaca), pasada a dirty-gate / `apply_forge_started_fail_soft`. Ampliar `resolve_tracker_ref` (y/o helper compartido) para incluir `item_ref` en la cadena. |
| **D6** | Vacunas `aut283_*` en `workspace_init` tests. Oráculo: `sddia-qa run-cargo-test -- -p execute-process --lib aut283`. Ola 0: `oracle-red.log` bajo este `persist_ref` antes del parche. Git solo `skill:git-manager`. KM/`docs/todos/` solo Cúmulo / `Kaizen_Alert_Required`. |

## Solución

### L1 — Resolver ancla + cuerpo (AC-1, AC-2)

Añadir helper(s) privados en `workspace_init.rs` (nombres orientativos):

```text
fn opaque_item_anchor(inputs) -> Option<&str>
  // item_ref | tracker_ref | issue_ref | pbi_ref-si-opaco

fn hydrate_pbi_ref(inputs) -> Option<String>
  // D3

fn hydrate_refined_body(repo, inputs, pbi_ref_opt) -> String
  // D2 + D4; si ya hay cuerpo explícito, devolverlo; si no, cargar FS
```

En `run`, sustituir el bloque L620–L633 por:

1. `let pbi_ref_owned = hydrate_pbi_ref(inputs);`
2. `let refined = hydrate_refined_body(repo, inputs, pbi_ref_owned.as_deref());`
3. `let pbi_ref_meta = pbi_ref_owned.as_deref();`
4. Construir `inputs_for_peaje` (clone) con `pbi_ref` / `tracker_ref` rellenados si faltaban (D5); usar esa vista en dirty-worktree + `lifecycle_forge_started`.

L770–L783 **sin cambio de forma**: siguen usando `refined` / `pbi_ref_meta` ya hidratados → `distill_mission` + `pbi_line`.

Reutilizar APIs existentes (`load_pbi_body`, `resolve_markdown_by_tracker_ref`, `looks_like_issue_identifier`); no duplicar scrape de `docs/todos/**`.

### L2 — Alias `item_ref` en resolución tracker (AC-3)

En `llm_interaction_audit::resolve_tracker_ref` (y alinear `tracker_pbi_meta::resolve_tracker_ref_for_lifecycle` si hace falta): insertar `item_ref` en la cadena de claves (`tracker_ref`, `item_ref`, `pbi_ref`, `issue_ref` — orden documentado en spec/impl). Evita peaje/lifecycle ciegos cuando solo llega `item_ref`.

### L3 — Vacunas (AC-4 + Ola 0)

| ID | Estímulo | Expectativa |
|----|----------|-------------|
| **T1** | `feature` + `item_ref` opaco + markdown local con cuerpo; sin `refined_requirements`/`pbi_ref` | `objectives.md` tiene `pbi_ref: <ancla>`; Misión = destilado del cuerpo (no `feature <slug>` genérico) |
| **T2** | `tracker_ref` opaco (sin `item_ref`) + mismo fixture | Igual que T1 |
| **T3** | `refined_requirements` explícito + `item_ref` | Cuerpo explícito gana; `pbi_ref` hidratado desde `item_ref` si faltaba |
| **T4** | `item_ref` sin markdown resoluble | Init OK; misión genérica (fail-soft); no panic |
| **T5** | `pbi_ref` ruta fichero sin `refined_*` | Cuerpo vía `load_pbi_body`; frontmatter conserva la ruta |

Nombres sugeridos: `aut283_hydrate_from_item_ref`, `aut283_hydrate_from_tracker_ref`, `aut283_explicit_refined_wins`, `aut283_missing_markdown_fail_soft`, `aut283_pbi_path_body`.

**Ola 0 (KZ-PRM-01):** capturar rojo del filtro `aut283` **antes** del parche → `{persist_ref}/oracle-red.log`.

```text
sddia-qa run-cargo-test -- -p execute-process --lib aut283
```

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | Con solo `item_ref`/`tracker_ref` (sin `refined_requirements`), `objectives.md` declara `pbi_ref:` no vacío (ancla opaca o ruta). | T1/T2 parse frontmatter |
| **AC-2** | La sección Misión no es el fallback genérico `{process} {task}` cuando el markdown del ítem tiene cuerpo destilable. | T1/T2 assert misión |
| **AC-3** | Dirty-gate / lifecycle de la misma corrida ven ancla (`item_ref` cuenta como tracker). | T1 + assert peaje no ignora ítem; o unit de `resolve_tracker_ref` |
| **AC-4** | Vacunas `aut283_*` verdes; inputs explícitos de cuerpo no se pisan; ausencia de fichero es fail-soft. | filtro `aut283` + T3/T4 |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/workspace_init.rs` | Helpers hidratar + cablear L620–L633; tests `aut283_*`; peaje/lifecycle con inputs hidratados |
| `SddIA/engine/execute-process/src/engine/llm_interaction_audit.rs` | `resolve_tracker_ref`: incluir `item_ref` |
| `SddIA/engine/execute-process/src/engine/tracker_pbi_meta.rs` | Alinear `resolve_tracker_ref_for_lifecycle` con la misma cadena si aún omite `item_ref` |
| `docs/fixes/aut-283/` | `implementation.md` / `execution.md` / `validacion.md` en fases posteriores; `oracle-red.log` en Ola 0 |

## Fuera de alcance

- Fetch Linear/remoto para hidratar cuerpo (solo FS / file-tracker local en este fix).
- Mutar genoma `process/feature.md` o contratos de agente (documentar comportamiento en impl/validacion basta).
- Reescribir históricos `objectives.md` ya materializados.
- Cambiar `distill_mission` / AUT-235 relativización.
- Dual-write MCP cache→instance (AUT-278).
- Semillas bajo `docs/todos/` (solo Cúmulo / Kaizen_Alert).

## Riesgos / no-regresión

- No pisar `refined_requirements` / `pbi_body` explícitos (D2).
- Identificadores opacos en `pbi_ref:` son intencionales; no forzar ruta si el adapter no resuelve.
- Fail-soft si no hay markdown: no convertir init en hard-fail (rompe lab sin fixture).
- Dirty-worktree: tras hidratar, el peaje debe aceptar cambios bajo el path del PBI resuelto (si hay ruta) sin ampliar escape de scope.
- Tests con `SDDIA_LAB_SKIP_GIT=1`; no exigir git-manager en vacunas AUT-283.

## Dependencias

| Ítem | Relación |
|------|----------|
| `tracker_markdown_apply::resolve_markdown_by_tracker_ref` | fuente FS del cuerpo |
| `task_queue_manager::load_pbi_body` | cuerpo desde ruta `pbi_ref` |
| `distill_mission` | misión documental |
| AUT-235 | `persist_ref` relativo intacto |
| AUT-65 / AUT-75 | peaje / forge_started se benefician de ancla hidratada |

## Remisiones

| Ítem | Destino |
|------|---------|
| Semilla | AUT-283 / hidratar pbi_ref + cuerpo en workspace_init |
| Fuga | `workspace_init.rs` L620–L633, L770–L783 |
| Resolutores | `tracker_markdown_apply.rs`, `task_queue_manager::load_pbi_body` |
| Oráculo | `sddia-qa run-cargo-test -- -p execute-process --lib aut283` |

## Nota blueprint

No se emite `plan.md`: cambio acotado a hidratación de inputs + alias `item_ref` + vacunas. Contrato completo (Ola 0/1, L1–L3, AC-1..4) en este `spec.md`.
