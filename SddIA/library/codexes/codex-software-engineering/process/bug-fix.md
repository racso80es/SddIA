---
uuid: ac8d078c-9785-490b-9f43-ad310fe9df9d
name: bug-fix
version: 1.4.4
contract: process-contract v1.4.0
workspace_template: .SddIA/workspaces/{process_name}/{execution_id}/
context:
- ecosystem-evolution
- filesystem-ops
- source-control
hash_signature: "sha256:8c6b8e3a6815e4660add4a8baecaf9da74f3d6e1e13c6767015c5ae8904f2c37"
inputs:
- bug_summary: Semilla o reporte del defecto detectado
- cumulo_topology: Topología SSOT inyectada (paths, contratos, directorios)
- active_norm_pack: Paquete normativo activo para gobernar las salidas documentales
- persist_ref: Ruta lógica resuelta vía cumulo_topology
- base_branch: Rama de origen (habitualmente master o main)
- branch_name: Nombre de la nueva rama git a crear para la entrega
- tracker_ref: Referencia opaca del ítem tracker (Linear/file); opcional
- project_slug: Slug de proyecto registrado (Workspace 1×N / transporte); opcional
- resume: Reanudar ejecución desde registro activo (true/false); opcional
outputs:
- fix_artifacts: Artefactos de código y el subconjunto documental requerido
- verification_report: Resultado agregado de Argos (contenido o path de validacion.md)
- pr_url: URL de PR tras cierre (propagado vía delivery-close-cycle)
phases:
- name: Inicialización de Espacio de Trabajo
  intent: Sincronización determinista (fetch), checkout a base_branch y creación/aislamiento de la nueva rama branch_name.
  requires_capability:
  - id: proc:git-sync
    contract: proc.git_sync
    version: '>=1.0.0'
  id: workspace_init
- name: Diseño del fix
  intent: Dedalo consumirá el cuerpo del bug_summary para emitir sus salidas lógicas bajo persist_ref. Se mapeará obligatoriamente a spec.md (y plan.md de ser emitido un blueprint de proceso).
  delegates_to:
  - agent:dedalo
  id: design
- name: Ejecución
  intent: Tekton materializa las correcciones. Un commit por tarea del plan.md vía git-manager. Cada commit anota la tarea y el identificador en execution.md y marca la tarea como forjada en el PBI de trabajo. Debe generar obligatoriamente implementation.md y execution.md con frontmatter válido según el patrón documental activo en persist_ref.
  delegates_to:
  - agent:tekton
  id: execution
- name: Verificación
  intent: Argos audita el fix. Su output (audit_report_md) se mapea unívocamente a validacion.md en persist_ref, inyectando el frontmatter exigido (branch, global, checks, git_changes).
  delegates_to:
  - agent:argos
  id: verification
- name: Cierre documental en rama
  intent: 'Antes del merge: cierre según tracker.provider y features-documentation-pattern v1.3.1 — provider file: mover PBI a docs/todos/done/ y validacion.md con pbi_archived true; provider linear: issue en state_map.done y validacion APTO, sin ficheros nuevos en docs/todos/pending ni done/. Prohibido merged_pr obligatorio ni segundo PR documental.'
  requires_capability:
  - id: doc:closure
    contract: doc.closure
    version: '>=1.0.0'
  id: doc_closure
- name: Cierre de entrega
  intent: Consolidación final, impacto SddIA y apertura de PR. Se delega en action:execute-process inyectando el process_name canónico delivery-close-cycle junto con source_process (bug-fix), persist_ref y branch_name.
  delegates_to:
  - action:execute-process
  id: delivery_close
minteo_maximo: null
porcentaje_de_exito: null
---

# bug-fix

## Propósito

Proceso V5 para corrección de defectos: cadena **Inicialización → Diseño del fix → Ejecución → Verificación → delivery-close-cycle**. Este flujo opera bajo una asimetría táctica respecto a procesos de mayor envergadura: carece de la fase obligatoria de "Estabilización", priorizando la intervención directa y focalizada del Nodo Dedalo.

## Operación

Invocación vía `./sddia-run.sh --process bug-fix`; fases en frontmatter YAML.

## Puente Documental y Frontmatter

Los agentes V5 producen salidas *lógicas*. Este proceso impone un mapeo estricto condicionado: cuando el `active_norm_pack` incluya `features-documentation-pattern`, la cascada documental es un **subconjunto obligatorio**: `spec.md`, `implementation.md`, `execution.md` y `validacion.md` (`plan.md` solo si Dedalo requiere blueprint).

*Excepción Analítica:* Si el triaje inicial detecta ambigüedad severa, el runtime de la jurisdicción local puede invocar opcionalmente a Mayeuta antes del Diseño, materializando `clarify.md` y `objectives.md` como salvaguarda S+ Grade.

Todos los artefactos `.md` incluirán el bloque de frontmatter de la norma, inyectando `process: bug-fix`, `created` (formato ISO), y asignando el identificador del defecto o nombre de rama al campo `feature_name` para preservar el contrato del índice.

## Handoff en Runtime y Reglas de Orquestación

1. **Inicialización Git:** El orquestador inyectará `repository_path` en el `stdin` de `skill:git-manager`.
2. **Ignición tracker (AUT-65 / AUT-75):** Tras Fase 1 exitosa, `workspace-init` aplica `lifecycle_phase_action` (`forge_started` → In Progress). Puede emitirse `Work_Initiated` fail-soft para el bus; **no** mueve columna — el writer es la acción de fase.
3. **Forja → In Validation (AUT-75):** Al entrar en Verificación, si `persist_ref` contiene `implementation.md` y `execution.md`, el motor aplica `forge_closed` (`forge_date`, `forge_by`), aunque Ejecución haya quedado `simulated` o `skipped`. No se emite `Validation_Started` tras Tekton.
4. **Argos y PR (AUT-75):** `validacion.md` con `global: APTO` → **Validated**; otro global → In Progress (`validated_status: no apto`). DCC (sello presentación) → In Review (`pr_opened`). `accept-pr` → Done (`review_ci_green`); handoff PPR no aprobado → In Progress (`review_ci_red`). Metadatos en frontmatter del issue. Requiere estado **Validated** en workflow Linear (instancia).
5. **Precedencia de Entrada (Dedalo y Tekton):** La semilla `bug_summary` es consumida en la fase de Diseño del fix. Si existió una intervención opcional de Mayeuta, Dedalo leerá el cuerpo de `objectives.md` como alias para su análisis; de lo contrario, consumirá directamente el `bug_summary`. Adicionalmente, se inyectará `target_executor_rbac` para Dedalo y se mapeará `active_norm_pack` al input `active_norms` exigido por el contrato de Tekton.
6. **Ejecución y Verificación:** `spec.md` (y `plan.md` de existir) actúan como contexto de solo lectura para Tekton. Posteriormente, Argos derivará sus `acceptance_criteria` consumiendo el `spec.md` complementado con los parámetros de regresión implícitos en el `bug_summary`.

## Cierre y Sellado

La última fase invoca `execute-process` apuntando a `delivery-close-cycle` con sus `process_inputs` inyectados (`source_process: bug-fix`, `persist_ref` y `branch_name`). El subproceso asume la propagación del `pr_url`.

*Nota de Arquitectura EDA (AUT-75):* `PullRequest_Presented` y `PullRequest_Merged` siguen emitiéndose para anclaje del bus. **In Review** y **Done** los aplica `lifecycle_phase_action` en DCC (`pr_opened`) y `accept-pr` (`review_ci_green`). `tracker-stamp` hace no-op de columna en `Work_Initiated`, `Validation_Started`, `PullRequest_Presented` y `PullRequest_Merged`. La escritura eventual de `finalize-process.md` queda supeditada a la evolución del subproceso de cierre.

## Cierre documental en rama (obligatorio, pre-merge)

Antes del archive/DCC corre un gate estructural (`validate_doc_closure_coherence`): YAML duplicado en frontmatter, fases abiertas y literales prohibidos en `execution.md` (incl. `PARCIAL`, `NO EJECUTADO`, `Shell Rejected`, oráculos pendientes). Con `global: APTO` también aplica el contraste C2–C5. Lab: `SDDIA_LAB_SKIP_PBI_ARCHIVE` solo omite el move/archive **después** del gate; el skip de coherencia es `SDDIA_LAB_SKIP_APTO_COHERENCE`.

Antes de `delivery-close-cycle` y del merge en `main`, en la **misma rama** del PR, según `tracker.provider` (`.SddIA/project.md`) y `features-documentation-pattern` v1.3.1:

| Provider | Pasos |
|----------|--------|
| **file** | Mover PBI `docs/todos/pending/` → `docs/todos/done/`; `validacion.md` con `global: APTO` y `pbi_archived: true` |
| **linear** | Issue en `state_map.done`; `validacion.md` APTO en `persist_ref`; **prohibido** crear ficheros nuevos en `docs/todos/pending/` ni `docs/todos/done/` |

**Definición operativa de Done:**

```text
Done = un único PR mergeado en main
     + validacion.md APTO en el diff de ese PR
     + cierre según tracker.provider (v1.3.1)
```

Prohibido depender de un segundo PR `docs/cerrar-pbi-*` para campos que solo existen tras el merge (`merged_pr`, `merge_commit`).

*Referencia normativa:* `features-documentation-pattern` v1.3.1 § Validación en fase única; regla Cursor `task-closure-documental`.

## Perfil laboratorio vs runtime IDE

| Aspecto | Laboratorio (`execute-process` nativo) | Runtime IDE completo |
| :--- | :--- | :--- |
| Fase 1 Inicialización | `workspace-init` físico (git-manager + `objectives.md` mínimo) | Igual; `persist_ref` bajo `docs/fixes/` si rama `fix/` o `source_process: bug-fix` |
| Fases 2–4 (Dedalo…Argos) | `simulated` / agentes IDE | Agentes V5; cascada mínima `spec.md` + `implementation.md` + `execution.md` + `validacion.md` |
| Fase 5 Cierre documental en rama | Manual / operador IA en rama `fix/*` | PBI en `done/` + `validacion.md` pre-merge |
| Fase 6 Cierre de entrega | Delega en `delivery-close-cycle` con `source_process: bug-fix` | Orquestador inyecta `pr_title`, `pr_body` |
| Inputs workspace-init | `branch_name` + `persist_ref` + (`bug_summary` \| `fix_name`); no exige `feature_name` | Misma regla en handler nativo `workspace_init` |

**Contrato git-manager fetch:** toda invocación `fetch` debe incluir `prune` (boolean) según `skill-io-git-manager-frozen.md` §3.7.
