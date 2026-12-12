---
uuid: 1b4fa69f-4299-47ca-b2ed-380f2263239c
name: feature
version: 1.3.4
contract: process-contract v1.4.0
workspace_template: .SddIA/workspaces/{process_name}/{execution_id}/
context:
- ecosystem-evolution
- filesystem-ops
- source-control
hash_signature: "sha256:b1714ab5b1814257a8223a7751cb8880be754c9367b04ae6c67082b2e28bf3bb"
inputs:
- feature_name: Nombre kebab-case o etiqueta humana de la feature
- refined_requirements: Requisitos crudos o semi-refinados de entrada
- cumulo_topology: Topología SSOT inyectada (paths, contratos, directorios)
- active_norm_pack: Paquete normativo activo para gobernar las salidas documentales
- persist_ref: Ruta lógica resuelta vía cumulo_topology
- base_branch: Rama de origen (habitualmente master o main)
- branch_name: Nombre de la nueva rama git a crear para la entrega
outputs:
- delivery_artifacts: Artefactos de código y la cascada documental completa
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
- name: Estabilización de Requisitos
  intent: Mayeuta debe mapear sus salidas lógicas a la norma features-documentation-pattern del active_norm_pack. El transcript se persiste como clarify.md y el requisito termodinámico como objectives.md (con frontmatter obligatorio) bajo persist_ref.
  delegates_to:
  - agent:mayeuta
  id: stabilization
- name: Diseño de Blueprint
  intent: 'Dedalo consumirá el cuerpo de objectives.md como refined_requirements. Sus salidas se mapearán a la norma: la especificación técnica será spec.md y el blueprint de proceso será plan.md bajo persist_ref.'
  delegates_to:
  - agent:dedalo
  id: design
- name: Ejecución
  intent: Tekton materializa los cambios. Un commit por tarea del plan.md vía git-manager. Cada commit anota la tarea y el identificador en execution.md y marca la tarea como forjada en el PBI de trabajo. Debe generar obligatoriamente implementation.md y execution.md con frontmatter válido según el patrón documental activo en persist_ref.
  delegates_to:
  - agent:tekton
  id: execution
- name: Verificación
  intent: Argos audita la entrega. Su output (audit_report_md) se mapea unívocamente a validacion.md en persist_ref, inyectando el frontmatter exigido (branch, global, checks, git_changes).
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
  intent: Consolidación final, impacto SddIA y apertura de PR. Se delega en action:execute-process inyectando el process_name canónico delivery-close-cycle junto con source_process, persist_ref y branch_name.
  delegates_to:
  - action:execute-process
  id: delivery_close
minteo_maximo: null
porcentaje_de_exito: null
---

# feature

## Propósito

Proceso V5 para desarrollo de **features**: cadena **Inicialización → Mayeuta → Dedalo → Tekton → Argos → delivery-close-cycle** (`source_process: feature`). Sustituye el linaje legacy purgado y actúa como el puente ontológico que obliga a los agentes V5 a cumplir con la aduana documental de `features-documentation-pattern`.

## Operación

Invocación vía `./sddia-run.sh --process feature`; fases en frontmatter YAML.

## Puente Documental y Frontmatter

Los agentes V5 producen salidas *lógicas*. Este proceso impone un mapeo estricto: cuando el `active_norm_pack` incluya `features-documentation-pattern`, las salidas lógicas se materializarán con los nombres de archivo (`spec.md`, `validacion.md`, etc.) dentro de `persist_ref` (ruta resuelta siempre vía `cumulo_topology`, prohibido inferir rutas estáticas del host).

Todos los artefactos `.md` generados bajo esta directriz deberán incluir obligatoriamente el bloque de frontmatter dictado por la norma, inyectando de forma explícita los parámetros `feature_name`, `process: feature` y `created` (en formato ISO).

## Handoff en Runtime y Reglas de Orquestación

1. **Inicialización Git:** El orquestador inyectará incondicionalmente la variable `repository_path` (ruta absoluta resuelta por Cúmulo) en el `stdin` de `skill:git-manager` para asegurar el cumplimiento de su contrato congelado.
2. **Ignición tracker (AUT-65 / AUT-75 / MAN-34):** Tras Fase 1 exitosa, `workspace-init` aplica `lifecycle_phase_action` (`forge_started` → In Progress). `Work_Initiated` (fail-soft para el bus; **no** mueve columna) se emite una sola vez al entrar en la primera fase efectiva `agent:tekton` (`execution`), de modo que una parada en `design` no emite `Work_Initiated`.
3. **Forja → In Validation (AUT-75):** Al entrar en Verificación, si `persist_ref` contiene `implementation.md` y `execution.md`, el motor aplica `forge_closed` (`forge_date`, `forge_by`), aunque Ejecución haya quedado `simulated` o `skipped`. No se emite `Validation_Started` tras Tekton.
4. **Argos y PR (AUT-75):** `validacion.md` con `global: APTO` → **Validated**; otro global → In Progress (`validated_status: no apto`). DCC (sello presentación) → In Review (`pr_opened`). `accept-pr` → Done (`review_ci_green`); handoff PPR no aprobado → In Progress (`review_ci_red`). Metadatos en frontmatter del issue. Requiere estado **Validated** en workflow Linear (instancia).
5. **Precedencia de Entrada:** El input `refined_requirements` (semilla cruda) es consumido exclusivamente en la fase de Estabilización.
6. **Mapeo de Contextos (Dedalo y Tekton):** Tras la estabilización, el runtime extraerá el contenido físico (cuerpo Markdown) de `objectives.md` para inyectarlo como la variable `refined_requirements` hacia Dedalo. Adicionalmente, el runtime inyectará `target_executor_rbac` para Dedalo y mapeará `active_norm_pack` al input `active_norms` exigido por el contrato de Tekton.
7. **Ejecución y Verificación:** Los documentos `clarify.md`, `spec.md` y `plan.md` actúan como contexto de solo lectura para la fase de Ejecución. Posteriormente, Argos derivará sus `acceptance_criteria` consumiendo el contexto unificado de `objectives.md` y `spec.md`.

## Cierre y Sellado

La última fase invoca la acción `execute-process` apuntando al `process_name` canónico `delivery-close-cycle`, inyectando sus `process_inputs` correspondientes (`persist_ref`, `branch_name` y `source_process: feature`). Este subproceso asume el snapshot final, la evaluación de impacto en el Core SddIA y la apertura de la Pull Request, propagando el `pr_url` hacia los outputs de este proceso padre.

*Nota de Arquitectura EDA (AUT-75):* `PullRequest_Presented` y `PullRequest_Merged` siguen emitiéndose para anclaje del bus. **In Review** y **Done** los aplica `lifecycle_phase_action` en DCC (`pr_opened`) y `accept-pr` (`review_ci_green`). `tracker-stamp` hace no-op de columna en `Work_Initiated`, `Validation_Started`, `PullRequest_Presented` y `PullRequest_Merged`. La escritura eventual de `finalize-process.md` recae en la evolución del subproceso de cierre.

## Cierre documental en rama (obligatorio, pre-merge)

Misma regla que `bug-fix` § Cierre documental en rama: ramificar por `tracker.provider` según `features-documentation-pattern` v1.3.1 (file → move + `pbi_archived`; linear → `state_map.done` + proofs, sin nuevos `docs/todos/`). Un único PR; sin segundo PR documental a `main`.

Antes del archive/DCC corre un gate estructural (`validate_doc_closure_coherence`): YAML duplicado en frontmatter, fases abiertas y literales prohibidos en `execution.md` (incl. `PARCIAL`, `NO EJECUTADO`, `Shell Rejected`, oráculos pendientes). Con `global: APTO` también aplica el contraste C2–C5. Lab: `SDDIA_LAB_SKIP_PBI_ARCHIVE` solo omite el move/archive **después** del gate; el skip de coherencia es `SDDIA_LAB_SKIP_APTO_COHERENCE`.

**Hito ≠ Done del padre (MAN-46 / KZ-3):** un hito de plan se entrega como ítem hijo; el merge del hijo no mueve el padre a `state_map.done`. `delivery_state: success` del feature padre exige AC de `objectives.md` cerrados o `refine` sellado de reducción de alcance previo al merge; prohibido narrar «ciclo cerrado» en `validacion.md` con AC abiertos.

## Perfil laboratorio vs runtime IDE

| Aspecto | Laboratorio (`execute-process` nativo) | Runtime IDE completo |
| :--- | :--- | :--- |
| Fase 1 Inicialización | `workspace-init` físico (git-manager + `objectives.md` mínimo) | Igual + norma documental completa |
| Fases 2–5 (Mayeuta…Argos) | `simulated` / agentes IDE | Agentes V5 con salidas en `persist_ref` |
| Fase 6 Cierre documental en rama | Handler `feature-pbi-archive`: move PBI si `validacion.md` APTO + `pbi_archived: true` | PBI en `done/` + `validacion.md` pre-merge |
| Fase 7 Cierre de entrega | Subproceso `delivery-close-cycle` vía `feature-delivery-close` | Orquestador inyecta `pr_title`, `pr_body` |
| Veredicto `success` | No implica Mayeuta/Tekton ejecutados; revisar `execution_report.phases[].status` | Contrato completo del proceso |

Variables lab adicionales (fases 6–7):

| Variable | Efecto |
| :--- | :--- |
| `SDDIA_LAB_SKIP_PBI_ARCHIVE` | Omite move/archive PBI en fase 6 **después** del gate de coherencia (no salta `validate_doc_closure_coherence`) |
| `SDDIA_LAB_SKIP_APTO_COHERENCE` | Omite el contraste/gate de coherencia documental (solo lab) |
| `SDDIA_LAB_SKIP_DELIVERY_CLOSE` | Omite subproceso `delivery-close-cycle` en fase 7 |

Handoff documentado: `docs/features/pr-presented-orchestration/`, `docs/features/laboratorio-handlers-l2-l3/`.
