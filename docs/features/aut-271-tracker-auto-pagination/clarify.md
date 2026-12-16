---
feature_name: aut-271-tracker-auto-pagination
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Estabilización de requisitos — contrato común list_issues auto-paginado con filtro de estado y list_truncated fail-closed
branch_name: feat/aut-271-tracker-auto-pagination
persist_ref: docs/features/aut-271-tracker-auto-pagination
pbi_ref: AUT-271
document_id: AUT-271
phase: mayeuta-stabilization
mayeuta_verdict: ok
norm_ref: features-documentation-pattern
agents: mayeuta
related:
  - AUT-265
  - SddIA/engine/execute-process/src/engine/tracker_lifecycle_port.rs
  - SddIA/tools/linear-tracker-adapter/src/main.rs
  - SddIA/tools/file-tracker-adapter/src/lib.rs
execution_id: "f8950a69-8a77-4f88-ba38-e9dc3552e793"
refinement_execution_id: "98ce8c5d-2aa4-4afa-8c09-57e742072364"
---

# Clarificación — aut-271-tracker-auto-pagination

Transcript Mayeuta (2026-12-16). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla **AUT-271** (Linear; labels `Pbi`/`Kaizen`; `refinement: refined`). Título: contrato común de lectura auto-paginada con filtro de estado y guarda fail-closed `list_truncated`.

## D0 — Semilla y evidencia en fuente

| Hecho | Laudo |
|-------|-------|
| Tracker | **AUT-271** (provider Linear). Sin copia nueva bajo `docs/todos/` (**L-TRACKER**). |
| Tipo | kaizen → ciclo documental **`feature`**; `project_slug: core`; `value_class: FRICCION`. |
| Refinado previo | `refined_by: mayeuta`; `refinement_execution_id` `98ce8c5d-2aa4-4afa-8c09-57e742072364`. |
| Truncado silencioso Linear | `list_issues_first` acota `first`≤20; `run_list_issues` una sola petición sin bucle `pageInfo` (**L-PAGINATE** / **L-FAILCLOSED**). |
| Filtro incompleto | `build_list_issues_query` filtra `labels`/`project`; `state { name }` sin `type`; no hay `only_open`/`state_types` (**L-FILTER**). |
| Asimetría file | `file-tracker-adapter::list_issues` solo `kind` → `{ items }`; sin metadatos de paginación/truncado (**L-SYMMETRY**). |
| Consumidores afectados | `tracker_backlog_query.rs`, `tracker_linear_markdown_sync.rs`, `linear-bridge-watcher` reciben 1ª página sin señal de truncado (fricción; adopción opcional en este PBI — **L-CALLERS**). |
| Línea base | 71 ítems / 4 páginas (`e5a163a0`) ⇒ PEGAMENTO_COGNITIVO (bucles `python3` + temporales). |
| Antecedente | Desbloqueo agnóstico para **AUT-265** / Backend Modelo C (**L-UNLOCK**). |
| `execution_id` | **f8950a69-8a77-4f88-ba38-e9dc3552e793** |
| Rama | `feat/aut-271-tracker-auto-pagination` |

## D1 — Matriz fricción × alcance estabilizado

| Afirmación (semilla) | Laudo |
|----------------------|-------|
| Sin contrato tipado común de lectura paginada | **L-CONTRACT** / **L-DTO** |
| Paginación manual + truncado silencioso en linear | **L-PAGINATE** / **L-FAILCLOSED** / **L-META** |
| Sin filtro de estado unificado | **L-FILTER** / **L-STATE-SHAPE** |
| Asimetría contractual file vs linear | **L-SYMMETRY** / **L-FILE** / **L-LINEAR** |
| Compatibilidad con llamadores existentes | **L-COMPAT** / **L-PAGE-INFO** |
| Frontera stdout/DA-2 / tests / KA-TOR-01 | **L-BOUNDARY** / **L-TEST** / **L-SEAL** |

## D2 — Laudos (qué / por qué; sin diseño ejecutable)

| ID | Laudo |
|----|-------|
| **L-CONTRACT** | Extender la lectura `list_issues` del puerto `tracker:lifecycle` con parámetros opcionales y metadatos de salida unificados; el *qué* es un contrato común, no un proveedor concreto. |
| **L-DTO** | El DTO compartido vive en crate de dominio compartido (`sddia-io` **o** `sddia-core`); Dedalo elige el locus concreto. Mayeuta fija la forma semántica, no el path de crate. |
| **L-COMPAT** | Defaults seguros: `paginate_all=false`, `only_open=false`; ausencia de nuevos campos ≡ comportamiento actual (1 página / sin filtro de estado). **100 %** retrocompatible para llamadores que no pasan los nuevos flags. |
| **L-PARAMS** | Parámetros opcionales canónicos: `paginate_all`, `only_open`, `state_types`, `label` (compatible con `labels[]` existente), `max_pages` (default acotado p. ej. 50), `max_items` (default acotado p. ej. 1000). |
| **L-META** | Salida unificada en **todos** los proveedores activos: `items[]`, `pages_fetched`, `total_returned`, `list_truncated`, `page_info` (`has_next_page`, `end_cursor`). |
| **L-PAGE-INFO** | Conservar `page_info` para llamadores que ya paginan manualmente; con `paginate_all=true` y lista completa, `has_next_page=false` y cursor final coherente. |
| **L-PAGINATE** | Con `paginate_all=true` (linear): iterar cursor `after` con `first` acotado (≤20) hasta agotar páginas o alcanzar `max_pages`/`max_items`. Con `false`: exactamente 1 página. |
| **L-FAILCLOSED** | `list_truncated=true` si el corte por tope deja `hasNextPage` o ítems sin devolver; **nunca** truncar en silencio. Con `paginate_all=false`, `list_truncated := has_next_page`. |
| **L-FILTER** | `only_open` y/o `state_types` filtran por tipo de estado; `label`/`labels` siguen siendo el eje de etiquetas. |
| **L-STATE-SHAPE** | Linear solicita `state { name type }`; el ítem reducido expone al menos el nombre (compat) y el tipo cuando exista, sin romper campos actuales de `issue_reduced`. |
| **L-LINEAR** | Adaptador linear implementa el contrato completo (query + bucle + mock lab alineado). |
| **L-FILE** | Adaptador file implementa el **mismo** contrato en una pasada: `pages_fetched=1`, filtros sobre frontmatter/bucket, `list_truncated` si `total_matched > max_items`, `page_info.has_next_page=false`, `end_cursor=null`. |
| **L-SYMMETRY** | Paridad contractual **DOMAIN_BLIND** entre `linear-tracker-adapter` y `file-tracker-adapter` (mismos params opcionales y mismos metadatos). |
| **L-BOUNDARY** | `stdout` 100 % JSON puro; `[CONFIG]` solo en `stderr`; **0** rutas absolutas de host en artefactos de frontera (DA-2). |
| **L-TEST** | Tests unitarios Rust `--lib`/`--bin` sin red real: contrato común; linear con mock HTTP multi-página + corte fail-closed; file en `TempDir` (`pages_fetched=1`, filtros, `list_truncated`). |
| **L-SEAL** | Compilación selectiva `-p` de crates tocados/stale; sellado local; paridad **KA-TOR-01** por invariante (`binary_count == crate_count`, `stale_count:0`, `missing_count:0`, `success:true`) — sin recuentos hardcodeados. |
| **L-CALLERS** | Actualizar consumidores internos para `paginate_all:true` **no** es gate obligatorio de este PBI; el desbloqueo es el contrato. Adopción en handlers/daemon puede ir en el mismo PR si Dedalo/Tekton lo incluyen sin ampliar el *qué*. |
| **L-UNLOCK** | Este contrato desbloquea consultas fail-closed agnósticas de proveedor para **AUT-265**; AUT-265 permanece fuera del alcance de implementación de AUT-271. |
| **L-TRACKER** | Provider Linear: sin ficheros nuevos de backlog en `docs/todos/`; KM/TODOs solo `agent:cumulo` o `Kaizen_Alert_Required`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-DOC** | Artefactos bajo `persist_ref` con norma `features-documentation-pattern` (un `.md` por fase + frontmatter). |
| **L-TRUTH** | No inventar éxito: sin materialización/evidencia → no declarar APTO en fases posteriores. |
| **L-NON-GOALS** | Fuera: nuevo proveedor tracker; reescritura obligatoria de todos los consumidores; implementación de AUT-265; cambiar semántica de `create_issue`/`fetch_issue`/mutaciones; ampliar `first` por encima del tope de página del proveedor. |

## D3 — Preguntas cerradas

| # | Pregunta | Resolución |
|---|----------|------------|
| 1 | ¿Romper llamadores que esperan solo `items`+`page_info`? | **No** — campos nuevos aditivos; defaults = 1 página (**L-COMPAT**). |
| 2 | ¿`paginate_all` default true? | **No** — default `false` (**L-COMPAT** / **L-PAGINATE**). |
| 3 | ¿Dónde vive el DTO? | `sddia-io` **o** `sddia-core`; Dedalo decide (**L-DTO**). |
| 4 | ¿File simula multi-página? | **No** — una pasada, `pages_fetched=1` (**L-FILE**). |
| 5 | ¿Truncado sin flag? | **Prohibido** — `list_truncated` explícito (**L-FAILCLOSED**). |
| 6 | ¿Obligar cambio de consumidores? | **No** como gate; opcional en el mismo ciclo (**L-CALLERS**). |
| 7 | ¿Incluir AUT-265? | **No** — solo desbloqueo (**L-UNLOCK**). |
| 8 | ¿Semillas Kaizen en `docs/todos/` desde Mayeuta? | **No** (**L-TRACKER**). |

## Veredicto Mayeuta

**ok** — requisitos termodinámicamente estables para handoff a Dedalo (`refined_requirements` ≡ `objectives.md` + laudos de este `clarify.md`).
