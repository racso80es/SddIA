---
feature_name: aut-271-tracker-auto-pagination
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Objetivos estabilizados — list_issues auto-paginado, filtros de estado y list_truncated fail-closed en tracker:lifecycle
branch_name: feat/aut-271-tracker-auto-pagination
persist_ref: docs/features/aut-271-tracker-auto-pagination
pbi_ref: AUT-271
document_id: AUT-271
status: requisitos-estabilizados
mayeuta_verdict: ok
phase: mayeuta-stabilization
norm_ref: features-documentation-pattern
agents: mayeuta
related:
  - AUT-265
execution_id: "f8950a69-8a77-4f88-ba38-e9dc3552e793"
refinement_execution_id: "98ce8c5d-2aa4-4afa-8c09-57e742072364"
---

# Objetivos — aut-271-tracker-auto-pagination

## Misión

Estabilizar y entregar un **contrato común tipado** de lectura `list_issues` en `tracker:lifecycle` con auto-paginación opcional, filtrado de estado y guarda fail-closed `list_truncated`, alineando de forma simétrica las implementaciones activas `linear-tracker-adapter` y `file-tracker-adapter` con **100 %** de compatibilidad retroactiva.

Tracker **AUT-271**. Tipo kaizen / ciclo `feature`. Desbloquea consultas agnósticas de proveedor para **AUT-265** (fuera de alcance de implementación).

**Por qué:** hoy Linear pagina a mano (tope 20, sin bucle `pageInfo`) y trunca en silencio; file no expone metadatos ni filtros de estado/etiqueta — PEGAMENTO_COGNITIVO y asimetría DOMAIN_BLIND.

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-271** (Linear; sin copia en `docs/todos/`) |
| Clarificaciones | `clarify.md` (laudos L-CONTRACT…L-NON-GOALS; veredicto **ok**) |
| Evidencia locked | `tracker_lifecycle_port.rs`; `linear-tracker-adapter` (`build_list_issues_query`, `run_list_issues`, `issue_reduced`, lab mock); `file-tracker-adapter::list_issues`; consumidores 1ª página |
| Línea base | 71 ítems / 4 páginas (`e5a163a0`) |
| `execution_id` | `f8950a69-8a77-4f88-ba38-e9dc3552e793` |
| Rama | `feat/aut-271-tracker-auto-pagination` |

## Alcance

| ID | Objetivo |
|----|----------|
| **C1** | Contrato/DTO común de `list_issues` (params opcionales + metadatos unificados). |
| **C2** | Adaptador linear: query con estado tipado, filtros, bucle `paginate_all`, fail-closed. |
| **C3** | Adaptador file: misma forma de salida en una pasada (`pages_fetched=1`). |
| **C4** | Frontera DA-2: stdout JSON puro; 0 rutas absolutas de host. |
| **C5** | Tests unitarios aislados sin red real (contrato, linear mock multi-página, file TempDir). |
| **C6** | Compilación `-p` + sellado + paridad KA-TOR-01 por invariante. |

## Objetivos medibles

| ID | Objetivo | Criterio de cierre |
|----|----------|-------------------|
| **O1** | 0 bucles `python3` ad-hoc / 0 temporales multi-página por consulta atómica con `paginate_all=true` | Una invocación devuelve el universo acotado o `list_truncated=true` |
| **O2** | 100 % simetría contractual linear ↔ file | Mismos params opcionales y metadatos (`pages_fetched`, `total_returned`, `list_truncated`, `page_info`) |
| **O3** | 0 truncados silenciosos | Todo corte por `max_pages`/`max_items` (o 1ª página con más datos) emite `list_truncated=true` |
| **O4** | Compatibilidad retroactiva | Llamadas sin flags nuevos ≡ comportamiento actual |
| **O5** | KA-TOR-01 verde | `binary_count == crate_count`, `stale_count:0`, `missing_count:0`, `success:true` |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | Params opcionales con defaults seguros (`paginate_all=false`, `only_open=false`, topes `max_pages`/`max_items`) aceptados por el contrato común. |
| **AC-2** | Salida unificada: `items`, `pages_fetched`, `total_returned`, `list_truncated`, `page_info` en linear y file. |
| **AC-3** | Linear + `paginate_all=true`: itera cursor hasta agotar o tope; `list_truncated=true` si queda resto. |
| **AC-4** | Linear + `paginate_all=false`: 1 página; `pages_fetched=1`; `list_truncated=has_next_page`. |
| **AC-5** | Filtros `only_open` / `state_types` / `label`|`labels` efectivos; Linear pide `state { name type }`. |
| **AC-6** | File: `pages_fetched=1`; filtros sobre frontmatter/bucket; `list_truncated` si `total_matched > max_items`; `has_next_page=false`. |
| **AC-7** | Tests `--lib`/`--bin` sin red: mock multi-página linear + TempDir file cubren AC-2…AC-6. |
| **AC-8** | stdout JSON puro / stderr CONFIG; 0 absolutas host; sellado + KA-TOR-01 por invariante. |

## Invariantes

- Defaults no rompen llamadores existentes (**L-COMPAT**).
- Truncado siempre señalizado (**L-FAILCLOSED**).
- Simetría DOMAIN_BLIND entre proveedores activos (**L-SYMMETRY**).
- `page_info` se conserva (**L-PAGE-INFO**).
- Git solo vía `skill:git-manager` (**L-GIT**).
- Sin semillas Kaizen bajo `docs/todos/` desde Mayeuta/Tekton/Argos (**L-TRACKER**).

## Fuera de alcance

- Implementar **AUT-265** (solo desbloqueo contractual).
- Nuevo proveedor tracker.
- Reescritura obligatoria de todos los consumidores internos (**L-CALLERS**).
- Cambiar semántica de `fetch_issue` / `create_issue` / mutaciones de estado.
- Subir el tope de página del proveedor por encima del acote actual (`first`≤20 en Linear).

## Dependencias

- Puerto: `SddIA/engine/execute-process/src/engine/tracker_lifecycle_port.rs`.
- Adaptadores: `linear-tracker-adapter`, `file-tracker-adapter`.
- DTO compartido: `sddia-io` o `sddia-core` (locus Dedalo).
- Norma documental: `features-documentation-pattern`.
- Clarificaciones: `clarify.md` (laudos L-*).
- Paridad sellado: **KA-TOR-01**.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter).
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- Agnosticismo DOMAIN_BLIND / Backend Modelo C en el contrato de lectura.
- Clarificaciones canónicas: `clarify.md`.
