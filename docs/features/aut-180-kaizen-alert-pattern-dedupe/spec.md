---
feature_name: aut-180-kaizen-alert-pattern-dedupe
created: "2026-12-06"
process: feature
purpose: Blueprint mecanizable — dedupe estable, reincidencia y WIP de alertas Kaizen missing_validation_post_fix sin saturar Linear Backlog
base: main
scope: materialize-kaizen-alert-doc + ECST Kaizen_Alert_Required + mandato Cúmulo + list_issues paginado/create_comment
branch_name: feat/aut-180-kaizen-alert-pattern-dedupe
persist_ref: docs/features/aut-180-kaizen-alert-pattern-dedupe
tracker_ref: AUT-180
document_id: PBI-CORE-KAIZEN-ALERT-PATTERN-DEDUPE
related:
  - AUT-165
  - AUT-178
execution_id: "688a8b8e-7410-4a73-9347-512771c674d7"
refinement_execution_id: "52bdb82c-cf96-498a-b48f-675ef81e6e4c"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Especificación técnica — aut-180-kaizen-alert-pattern-dedupe (`AUT-180`)

Laudos bloqueados: `L-KIND`..`L-SCOPE` (`clarify.md`). Esta spec fija firmas, flujos, layouts de cuerpo Linear y oráculos; **no** reabre el laudo.

## 0. Inventario de evidencia (pre-blueprint)

| Hecho | Evidencia |
|-------|-----------|
| `hash8` incluye `review_id` (rama tracker) | `SddIA/engine/execute-process/src/engine/materialize_kaizen_alert_doc.rs` — `kaizen_alert_doc_hash` + rama Linear (~L194-242) |
| Huella sin `review_id` (file-tracker) | `kaizen_alert_content_fingerprint` + `find_open_kaizen_audit_doc` (mismo fichero) |
| Mandato Cúmulo liga hash a `review_id` | `SddIA/agents/cumulo.instructions.json` → `MANDATO [KAIZEN_ALERT_REQUIRED]` |
| ECST sin campos post-fix | `SddIA/events/domain/kaizen-alert-required.md` REQUIRED actuales: `review_id`, `alert_justification`, `implicated_files` |
| Suscriptor único Cúmulo | `SddIA/core/event-domain-subscriptions.json` → `Kaizen_Alert_Required` → `materialize-kaizen-alert-doc` |
| `list_issues_first` tope 20 | `SddIA/tools/linear-tracker-adapter/src/main.rs` — `list_issues_first`; `run_list_issues` ya expone `page_info` pero el caller no pagina |
| `create_comment` disponible | `run_create_comment` / lab `create_comment`; **no** usado por materialize hoy |
| `update_issue_description` disponible | adaptador Linear — para incrementar `occurrence_count` |
| Ejemplo canon módulo | `SddIA/engine/execute-process/src/engine/handlers/refine_item/` + `run.rs` |
| AUT-165 no-Linear permanece | `Kaizen_Friction_Cluster_Detected` → `observe-kaizen-friction-cluster` (fuera de alcance) |

## 1. Contrato ECST — `Kaizen_Alert_Required` (`AC-ECST` / `L-ECST` / `L-KIND`)

Bump documental de Clase a **`1.2.0`** (patch/minor según política del repo; documentar en `implementation.md`). Archivo: `SddIA/events/domain/kaizen-alert-required.md`.

### 1.1 Campos — regla por `alert_kind`

| Campo | `doc_parity` / default | `event-bus-audit` | `missing_validation_post_fix` |
|-------|------------------------|-------------------|--------------------------------|
| `review_id` | REQUIRED | REQUIRED | REQUIRED |
| `alert_justification` | REQUIRED | REQUIRED | REQUIRED |
| `implicated_files` | REQUIRED | REQUIRED | OPTIONAL (si ausente, derivar de evidencia post-fix / `evidence_refs`) |
| `alert_kind` | OPTIONAL (default `doc_parity`) | REQUIRED `event-bus-audit` | **REQUIRED** `missing_validation_post_fix` |
| `validation_layer` | — | — | **REQUIRED** |
| `target_module` | — | — | **REQUIRED** |
| `source_tracker_ref` | — | — | **REQUIRED** |
| `evidence_refs` | OPTIONAL | OPTIONAL | OPTIONAL (recomendado) |
| `persist_ref` / `pr_branch` / `impacts_doc` | OPTIONAL | OPTIONAL | OPTIONAL |

**FORBIDDEN** (sin cambio): `audit_file`, `sensor_tmp_path`, `nested_agent_orders`.

Otros kinds (`doc_parity`, `event-bus-audit`, `dlq-subscriber-failure`, …) **conservan** contrato/huella vigente salvo migración explícita posterior (`L-KIND` / `L-SCOPE`).

### 1.2 Validación ECST

- Si `alert_kind == "missing_validation_post_fix"` y falta `validation_layer` \| `target_module` \| `source_tracker_ref` → rechazo ECST / no materializar (fallo emisor, no silencio).
- Fan-out: **sin cambio** — único suscriptor Cúmulo → `materialize-kaizen-alert-doc` (`L-ACTOR`).

### 1.3 Mandato Cúmulo

Actualizar `SddIA/agents/cumulo.instructions.json` → `MANDATO [KAIZEN_ALERT_REQUIRED]`:

- Para `missing_validation_post_fix`: idempotencia por `hash8` estable (`§2`); reincidencia vía `create_comment` + `occurrence_count`; respeto WIP (`§4`).
- Dejar de afirmar que el hash **siempre** es `SHA256(review_id + sorted(implicated_files))[:8]` como única semántica — discriminar por kind.

## 2. Normalización canónica + `hash8` estable (`AC-HASH` / `AC-CANON` / `L-CANON` / `L-HASH`)

### 2.1 `canonical_target_module`

Función pura determinista (sin LLM):

```text
canonical_target_module(repo, target_module) → String
```

Algoritmo cerrado:

1. Normalizar separadores a `/`; trim; rechazar vacío, `..` y paths absolutos fuera del árbol del repo.
2. Resolver path relativo al root del piloto.
3. Si es fichero existente → tomar el **directorio padre** que sea raíz de módulo (heurística fija, documentada en tests):
   - Preferir directorio que contenga `mod.rs` o `lib.rs` / `main.rs` en el mismo nivel, subiendo como máximo N niveles (N=3 default) hasta encontrar contenedor de módulo; si no, el padre directo del fichero.
4. Si es directorio existente → usar ese path (con `/` final **omitido** en la clave canónica).
5. Si no existe en FS (ruta proyectada): strip del basename si parece fichero (`*.rs`, `*.md`, …) y usar el directorio padre textual.
6. Clave final: path relativo POSIX sin `./` ni slash final.

Ejemplo (`L-CANON`):

| Input `target_module` | `canonical_target_module` |
|-----------------------|---------------------------|
| `SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs` | `SddIA/engine/execute-process/src/engine/handlers/refine_item` |
| `SddIA/engine/execute-process/src/engine/handlers/refine_item/` | `SddIA/engine/execute-process/src/engine/handlers/refine_item` |

### 2.2 Huella de dedupe (kind post-fix)

```text
hash8 = hex(SHA256("{alert_kind}|{validation_layer}|{canonical_target_module}"))[:8]
```

**Prohibido** incluir `review_id` o `source_tracker_ref` en esta huella (`L-HASH`).

Título Linear: `Kaizen {hash8}` (paridad con alta actual) + cuerpo estructurado (`§3`).

### 2.3 Retrocompat legado (`AC-LEGACY` / `L-LEGACY`)

Al buscar issue abierto:

1. Calcular `hash8_stable` (§2.2).
2. Calcular también `hash8_legacy = kaizen_alert_doc_hash(review_id, implicated_files)` **si** hay `review_id` + files (huella histórica).
3. Match si el título/cuerpo del issue abierto contiene `hash8_stable` **o** `hash8_legacy`, **o** campos estructurados `hash8` / `canonical_target_module`+`validation_layer`+`alert_kind` equivalentes.
4. Tras match legado: registrar reincidencia; **no** crear segundo issue; opcionalmente actualizar cuerpo para anclar `hash8` estable (sin borrar evidencia heredada).

File-tracker: alinear dedupe de `missing_validation_post_fix` a la misma semántica de contenido (no solo `implicated_files`); kinds legacy file-path conservan `kaizen_alert_content_fingerprint` vigente.

## 3. Materialización idempotente + reincidencia (`AC-REINC` / `AC-CREATE` / `L-REINC` / `L-CREATE`)

### 3.1 Flujo tracker (Linear) — `missing_validation_post_fix`

```mermaid
flowchart TD
  A[Payload ECST] --> B[canonical_target_module + hash8_stable]
  B --> C[list_open_kaizen_issues paginado]
  C --> D{Match hash8_stable o legado?}
  D -->|sí| E[create_comment reincidencia]
  E --> F[update_issue_description occurrence_count++]
  F --> G[success recurrence]
  D -->|no| H{open_kaizen_count >= wip_limit?}
  H -->|sí| I[success wip_saturated sin create_issue]
  H -->|no| J[create_issue Backlog cuerpo estructurado]
  J --> K[success created]
```

### 3.2 Cuerpo estructurado (alta)

Tabla markdown mínima en `description`:

| Campo | Valor |
|-------|-------|
| `alert_kind` | `missing_validation_post_fix` |
| `validation_layer` | … |
| `canonical_target_module` | … |
| `hash8` | … |
| `occurrence_count` | `1` |
| `source_tracker_ref` | … |
| `evidence_refs` | … o `—` |
| `review_id` | … |
| `alert_justification` | … |

Labels: binding `kaizen` del proyecto. Estado: **Backlog**. `project_id` / `team_key` desde `tracker_config_for_inputs`.

### 3.3 Comentario de reincidencia

Operación `create_comment` / `run_create_comment`:

```markdown
Reincidencia Kaizen `{hash8}`
- `source_tracker_ref`: …
- `review_id`: … (si presente)
- `occurrence_count`: N (post-incremento)
```

Tras comentario: `update_issue_description` con `occurrence_count` incrementado (parse celda → +1 → rewrite determinista). **0** `create_issue` en este camino.

### 3.4 Respuesta handler (shape estable)

| Caso | `success` | Campos clave |
|------|-----------|--------------|
| Alta nueva | `true` | `issue_ref`, `hash8`, `outcome: "created"`, `occurrence_count: 1` |
| Reincidencia | `true` | `issue_ref`, `hash8`, `outcome: "recurrence"`, `occurrence_count` |
| WIP saturado (sin match) | `true` | `hash8`, `outcome: "wip_saturated"`, `wip_limit`, `open_kaizen_count` |
| Idempotente legado file | `true` | paridad mensajes actuales + fingerprint |

**Prohibido** fallar el suscriptor por saturación WIP (`L-WIP`).

## 4. Tope WIP anti-Backlog zombi (`AC-WIP` / `L-WIP`)

| Pieza | Valor |
|-------|-------|
| Default | **10** issues Kaizen **automáticos abiertos** en Backlog del `project_id` |
| Config | `.SddIA/kaizen-alert-wip.json` → `{ "max_open_automatic_kaizen": 10 }` (opcional); si ausente → default. Lectura solo en composition/handler; sin telemetría dinámica (`L-SCOPE`) |
| Conteo | Tras enumeración completa (§5): issues con label `kaizen` (binding), estado abierto tipo Backlog/Todo (no Done/Cancelled/archived), título/cuerpo con patrón automático `Kaizen {hash8}` o campo `alert_kind` post-fix |
| Efecto al tope | Reincidencias **sí**; altas nuevas **omitidas** con `outcome: "wip_saturated"` |

## 5. Enumeración fiable (`AC-LIST` / `L-LIST`)

### 5.1 Caller (`materialize_kaizen_alert_doc`)

Prohibido dedupe solo sobre la primera página:

1. Invocar `list_issues` con `team_key`, `project_id`, labels `[kaizen]`.
2. Mientras `page_info.has_next_page` → repetir con `after: end_cursor` hasta agotar (cap de seguridad documentado, p. ej. 50 páginas × page_size; si se alcanza cap → traza determinista `list_truncated` + proceder con set parcial **solo** si no hay match; preferir no crear si truncado ambiguo — documentar en implementation; default seguro: **no alta** si truncado sin match claro).
3. Filtrar abiertos (excluir Done/Cancelled/archived) en caller si el adaptador aún no filtra por estado.

### 5.2 Adaptador Linear

- Conservar `page_info`.
- Para este caso de uso el caller pagina; el clamp `list_issues_first` a 20 **permanece** como page_size (cada página ≤20) — la cobertura completa viene del bucle `after`, no de subir el clamp a N grande.
- Opcional (no bloqueante AC): filtro GraphQL de estado si el schema del binding lo permite; si no, filtro local sobre `state`.

## 6. Oráculos mecánicos (`KZ-PRM-01`)

| ID | Criterio | Oráculo |
|----|----------|---------|
| AC-HASH | Mismo patrón / distinto `review_id` → mismo `hash8`; 0 duplicados Linear | `cargo test -p execute-process` table-driven hash + lab Linear mock: 2× create → 1 issue |
| AC-CANON | Fichero vs dir → misma clave | unit `canonical_target_module` con fixture `refine_item` |
| AC-REINC | 2.ª alerta → comment + `occurrence_count++`; 0 alta | lab mock: spy `create_comment` / `create_issue` counts |
| AC-WIP | Tope alcanzado → 0 altas; reincidencias OK; `wip_saturated` | lab con N≥limit issues kaizen abiertos |
| AC-LEGACY | Issue con hash legado no se duplica al adoptar estable | fixture título `Kaizen {legacy}` + payload estable match |
| AC-LIST | Dedupe no depende de 1.ª página | mock multi-página (`has_next_page`); match en página 2 |
| AC-ECST | Clase + mandato Cúmulo alineados; `KA-TOR-01` limpia; DA-2 = 0 | grep/doc parity; `sddia-qa` gates vigentes del repo |
| AC-TESTS | Suite citada verde | `cargo test -p execute-process --lib materialize_kaizen` (+ adaptador si se toca) |

Captura en rojo previa a cambios productivos: `docs/features/aut-180-kaizen-alert-pattern-dedupe/oracle-red.log`.

## 7. Documentación de fase

Ya materializados: `clarify.md`, `objectives.md`. Esta `spec.md` + `plan.md` completan Diseño de Blueprint. Sin `*.json` paralelos de fase bajo `persist_ref`. **No** reescribir `_agent_handoff.md`.

## 8. Fuera de alcance (reafirmado)

- Rediseño `Kaizen_Friction_Cluster_Detected` / alarma AUT-165 (`L-NO-LINEAR` permanece).
- Archive/cierre masivo de zombis históricos.
- Cambiar fan-out de `Kaizen_Alert_Required`.
- WIP dinámico desde telemetría/rollups.
- Migrar huellas de `doc_parity` / `event-bus-audit` / `dlq-subscriber-failure` a la fórmula post-fix.
- Reabrir laudos Mayeuta `L-KIND`..`L-SCOPE`.
