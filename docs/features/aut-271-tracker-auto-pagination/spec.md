---
feature_name: aut-271-tracker-auto-pagination
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Especificación técnica — contrato común list_issues auto-paginado, filtros de estado y list_truncated fail-closed (AUT-271)
base: main
scope: >-
  DTO compartido en sddia-io; puerto tracker:lifecycle (passthrough); alineación
  simétrica linear-tracker-adapter + file-tracker-adapter; tests aislados sin red;
  sellado KA-TOR-01 por invariante. Sin implementación de AUT-265 ni reescritura
  obligatoria de consumidores.
branch_name: feat/aut-271-tracker-auto-pagination
persist_ref: docs/features/aut-271-tracker-auto-pagination
pbi_ref: AUT-271
tracker_ref: AUT-271
document_id: AUT-271
depends_on: []
related:
  - AUT-265
  - DOMAIN_BLIND
  - KA-TOR-01
  - PEGAMENTO_COGNITIVO
execution_id: "f8950a69-8a77-4f88-ba38-e9dc3552e793"
refinement_execution_id: "98ce8c5d-2aa4-4afa-8c09-57e742072364"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
---

# Especificación técnica — aut-271-tracker-auto-pagination (`AUT-271`)

Laudos bloqueados: `L-CONTRACT`…`L-NON-GOALS` (`clarify.md` / `objectives.md`). Esta spec fija contrato wire, locus DTO, touchpoints, oráculos y límites; **no** reabre el laudo.

## 0. Inventario de evidencia (pre-blueprint)

| Hecho | Evidencia |
|-------|-----------|
| Puerto `tracker:lifecycle` | `SddIA/engine/execute-process/src/engine/tracker_lifecycle_port.rs` — `invoke` pasa `request` opaco; `verb_request("list_issues")` solo `operation`/`team_key`/`kind` |
| Linear: tope + 1 página | `list_issues_first` acota `first`≤20; `run_list_issues` una sola `graphql_post` sin bucle `pageInfo` |
| Linear: query incompleta | `build_list_issues_query` filtra `labels`/`project`; `state { name }` **sin** `type`; sin `only_open`/`state_types` |
| Linear: salida actual | `{ items, page_info: { has_next_page, end_cursor } }` — **sin** `pages_fetched` / `total_returned` / `list_truncated` |
| Linear: `issue_reduced` | Expone `state` = nombre; no tipa `state_type` |
| Lab mock | `lab_inline_mock` `list_issues` misma forma reducida; `has_next_page: false` fijo |
| File: asimetría | `file-tracker-adapter::list_issues` solo `kind` → `{ items }` |
| File: estado en fetch | `fetch_issue` ya lee `status` del frontmatter como `state` — base para filtros en list |
| Consumidores 1ª página | `tracker_backlog_query.rs`, `tracker_linear_markdown_sync.rs`, `linear-bridge-watcher` — fricción; adopción **opcional** (`L-CALLERS`) |
| Línea base | 71 ítems / 4 páginas (`e5a163a0`) ⇒ PEGAMENTO_COGNITIVO |
| Binding | `capability-bindings.md`: `tracker:lifecycle` → `tool:linear-tracker-adapter`; file vía parser manifiesto |
| Deps | `linear-tracker-adapter` **ya** depende de `sddia-io`; `file-tracker-adapter` solo `serde_json`/`serde_yaml` |

## 1. Decisión Dedalo — locus DTO (`L-DTO`)

| Opción | Veredicto |
|--------|-----------|
| `sddia-core` | Descartada: puertos actuales = event/cycle; no hay superficie tracker; acoplaría genoma de dominio a un contrato I/O de cápsula |
| **`sddia-io`** | **Elegida**: contrato de frontera JSON; `linear-tracker-adapter` ya es consumidor; `schemars`/`serde` disponibles; sin ciclo con adapters |

**Módulo canónico:** `SddIA/sddia-io/src/tracker_list_issues.rs` (+ `pub mod` en `lib.rs`).

**Obligación de simetría:** `file-tracker-adapter` añade dependencia path a `sddia-io` y reutiliza los mismos tipos/helpers de parseo de params y ensamblado de respuesta (DOMAIN_BLIND / Backend Modelo C). Prohibido divergir el wire shape entre proveedores.

## 2. Contrato wire `list_issues` (`AC-1`…`AC-6` / `L-CONTRACT` / `L-COMPAT`)

### 2.1 Request — parámetros opcionales (defaults seguros)

Campos **aditivos** sobre el request actual (`operation`, `team_key`, `project_id`, `labels`, `kind`, `first`, `after`, …). Ausencia ≡ default.

| Campo | Tipo | Default | Semántica |
|-------|------|---------|-----------|
| `paginate_all` | `bool` | `false` | `false` → exactamente 1 página (compat). `true` → bucle interno de cursor (linear) o pasada completa acotada (file) |
| `only_open` | `bool` | `false` | Si `true`, restringe a estados «abiertos» (ver §2.3) |
| `state_types` | `string[]` \| omitido | omitido | Filtro por tipo de estado Linear-canónico: `backlog`, `unstarted`, `started`, `completed`, `canceled`. Si presente y no vacío, **intersecta** con `only_open` (AND) |
| `label` | `string` \| omitido | omitido | Atajo de una etiqueta; se fusiona con `labels[]` existente (unión, dedupe, case-sensitive como hoy) |
| `labels` | `string[]` | comportamiento actual | Sin cambio de semántica |
| `max_pages` | `u32` \| omitido | **50** | Tope de páginas GraphQL cuando `paginate_all=true` (linear). Ignorado como paginación en file (`pages_fetched` siempre 1) pero **sí** informa techo de seguridad documental |
| `max_items` | `usize` \| omitido | **1000** | Tope de ítems acumulados / retornados |
| `first` | int | 20 (clamp ≤20) | Tamaño de página del proveedor; **no** subir el techo del proveedor (`L-NON-GOALS`) |
| `after` | string \| null | — | Cursor manual; con `paginate_all=true` el adaptador gestiona el cursor interno (el `after` inicial, si se pasa, es el punto de partida de la 1ª página) |

Helpers en `sddia-io` (nombres orientativos):

- `ListIssuesParams::from_value(&Value) -> ListIssuesParams`
- `merged_labels(label, labels) -> Vec<String>`
- constantes `DEFAULT_MAX_PAGES = 50`, `DEFAULT_MAX_ITEMS = 1000`

### 2.2 Response — metadatos unificados (`L-META` / `L-PAGE-INFO`)

```json
{
  "items": [],
  "pages_fetched": 1,
  "total_returned": 0,
  "list_truncated": false,
  "page_info": {
    "has_next_page": false,
    "end_cursor": null
  }
}
```

| Campo | Regla |
|-------|-------|
| `items` | Array de ítems reducidos (shape por proveedor, campos actuales preservados) |
| `pages_fetched` | Nº de páginas GraphQL consumidas (linear); **siempre `1`** en file |
| `total_returned` | `items.len()` tras filtros y acote |
| `list_truncated` | Fail-closed: ver §2.4 |
| `page_info.has_next_page` | Conservado. Con `paginate_all=true` y universo agotado sin tope → `false`. Con `paginate_all=false` → valor del proveedor (linear) / `false` (file) |
| `page_info.end_cursor` | Último cursor conocido; `null` en file |

**Compat:** llamadores que solo leen `items` + `page_info` siguen válidos (campos nuevos aditivos).

### 2.3 Filtros de estado (`L-FILTER` / `L-STATE-SHAPE`)

#### Linear

- Query: solicitar `state { name type }` (además de campos actuales).
- `issue_reduced`: mantener `state` = **nombre**; añadir campo aditivo `state_type` (string \| null) cuando GraphQL lo entregue — **sin** romper campos existentes.
- Filtro GraphQL (cuando `only_open` o `state_types` activos):
  - `only_open=true` ⇒ tipos ∈ `{ backlog, unstarted, started }` (excluye `completed`, `canceled`).
  - `state_types` no vacío ⇒ `state: { type: { in: $stateTypes } }` (nombres canónicos Linear).
  - Ambos ⇒ intersección de conjuntos.
- Lab mock: aplicar los mismos filtros en memoria sobre fixtures; emitir metadatos §2.2.

#### File (`L-FILE`)

Una pasada sobre buckets (`pending` / `done` / `stories` según `kind` actual).

- Leer frontmatter: `status` → `state`; etiquetas si existen (`labels` / `label` en FM o convención ya usada en el repo); bucket como señal de cierre.
- `only_open=true`: excluir bucket `done` y estados cerrados (`done`, `cancelled`, `canceled`, `cerrado`, `completed` — comparación case-insensitive).
- `state_types`:
  - `completed` / `canceled` → bucket `done` (+ status coherente si está en FM).
  - `backlog` / `unstarted` / `started` → buckets abiertos (`pending`/`stories`) con mapeo best-effort de `status` textual; si el FM no tipa, incluir abiertos cuando el tipo pedido sea «abierto».
- Ítem listado: preservar campos actuales (`kind`, `title`, `path`, `issue_ref`); **añadir** `state` (y `state_type` si se deriva) de forma aditiva.
- Salida: `pages_fetched: 1`, `page_info: { has_next_page: false, end_cursor: null }`.

### 2.4 Fail-closed `list_truncated` (`L-FAILCLOSED` / `L-PAGINATE`)

| Modo | Condición → `list_truncated=true` |
|------|----------------------------------|
| Linear `paginate_all=false` | `list_truncated := has_next_page` (de la única página) |
| Linear `paginate_all=true` | Tras el bucle: `hasNextPage==true` **o** se cortó por `max_pages` / `max_items` dejando resto |
| File | `list_truncated := total_matched > max_items` (tras filtros, antes/al aplicar acote de retorno) |
| Universo completo sin tope | `list_truncated=false` |

**Prohibido** devolver un subconjunto con `list_truncated=false` cuando el proveedor o el tope indican resto.

### 2.5 Algoritmo linear `paginate_all=true`

```text
params = ListIssuesParams::from_value(req)
items = []
pages = 0
cursor = params.after  // Option
loop:
  if pages >= params.max_pages: break
  if items.len() >= params.max_items: break
  page = graphql(first=clamp(params.first,1..20), after=cursor, filters…)
  pages += 1
  append reduced nodes to items (stop early if exceed max_items)
  if !page.hasNextPage: cursor=page.endCursor; break
  cursor = page.endCursor
list_truncated = (page.hasNextPage && items may be incomplete) OR cut by max_items/max_pages with remainder
return { items[0..max_items], pages_fetched: pages, total_returned, list_truncated, page_info }
```

## 3. Touchpoints de forja

| Path | Cambio |
|------|--------|
| `SddIA/sddia-io/src/tracker_list_issues.rs` | **Nuevo** — params, defaults, merge labels, result builders, tests `--lib` contrato |
| `SddIA/sddia-io/src/lib.rs` | `pub mod tracker_list_issues;` |
| `SddIA/tools/linear-tracker-adapter/src/main.rs` | `build_list_issues_query`, `run_list_issues` (bucle), `issue_reduced`, `lab_inline_mock`, tests mock HTTP multi-página |
| `SddIA/tools/file-tracker-adapter/src/lib.rs` | `list_issues` simétrico + filtros FM/bucket |
| `SddIA/tools/file-tracker-adapter/Cargo.toml` | Dep path `sddia-io` |
| `SddIA/engine/execute-process/src/engine/tracker_lifecycle_port.rs` | Solo si hace falta passthrough/documentar; **no** cambiar semántica de otros verbos. Tests de verbo `list_issues` deben tolerar campos aditivos |
| `SddIA/tools/linear-tracker-adapter.md` | Documentar params/metadatos nuevos (versión tool si el forje exige bump contractual) |

**No tocar (gate):** implementación AUT-265; mutaciones `create_issue`/`fetch_issue`/`update_*`; subir `first`>20; seeds bajo `docs/todos/`; reescritura obligatoria de `tracker_backlog_query` / `tracker_linear_markdown_sync` / `linear-bridge-watcher` (`L-CALLERS` — adopción opcional en el mismo PR **sin** ampliar el *qué*).

## 4. Frontera DA-2 / I/O (`AC-8` / `L-BOUNDARY`)

- `stdout` 100 % JSON puro (envelope cápsula / result); `[CONFIG]` y diagnósticos **solo** `stderr`.
- **0** rutas absolutas de host en JSON de frontera (paths file → relativos al layout/root como hoy).
- Agnosticismo DOMAIN_BLIND: mismos params y mismos metadatos en linear y file.

## 5. Oráculos mecánicos (`KZ-PRM-01` / `AC-7`)

Cada AC tiene oráculo ejecutable. Ola 0 captura rojo en `{persist_ref}/oracle-red.log` **antes** de genoma productivo.

| AC | Oráculo |
|----|---------|
| **AC-1** | `cargo test -p sddia-io --lib aut271_list_issues_params_defaults` — defaults `paginate_all=false`, `only_open=false`, `max_pages=50`, `max_items=1000`; merge `label`+`labels` |
| **AC-2** | Tests linear + file: respuesta contiene `pages_fetched`, `total_returned`, `list_truncated`, `page_info` |
| **AC-3** | `cargo test -p linear-tracker-adapter --bin linear-tracker-adapter aut271_paginate_all_multipage` — mock HTTP ≥2 páginas; `paginate_all=true` agrega ítems; corte `max_pages`/`max_items` ⇒ `list_truncated=true` |
| **AC-4** | `aut271_paginate_false_truncation_flag` — 1 página; `pages_fetched=1`; `list_truncated==has_next_page` |
| **AC-5** | Query builder incluye `state { name type }` + filter; lab/mock filtra `only_open`/`state_types`/`label` |
| **AC-6** | `cargo test -p file-tracker-adapter --lib aut271_file_list_meta_filters` — TempDir: `pages_fetched=1`, filtros, `list_truncated` si `total_matched>max_items`, `has_next_page=false` |
| **AC-7** | Suite `aut271_` en crates tocados, **sin red real** (mock/`TempDir`/`lab`) |
| **AC-8** | Compilación `-p` crates tocados/stale; sellado local `--seal-capsules --inputs` JSON literal; paridad **KA-TOR-01** por invariante (`binary_count == crate_count`, `stale_count:0`, `missing_count:0`, `success:true`) — **sin** recuentos hardcodeados; sonda DA-2 sin abs host |

Prefijo de tests: `aut271_`.

## 6. Criterios de aceptación (trazabilidad)

| ID | Criterio | Oráculo |
|----|----------|---------|
| AC-1 | Params opcionales + defaults seguros en contrato común | `aut271_list_issues_params_defaults` |
| AC-2 | Metadatos unificados linear ↔ file | tests ambos adapters |
| AC-3 | Linear `paginate_all=true` itera + fail-closed | `aut271_paginate_all_multipage` |
| AC-4 | Linear `paginate_all=false` = 1 página + `list_truncated=has_next_page` | `aut271_paginate_false_truncation_flag` |
| AC-5 | Filtros estado/etiqueta + `state { name type }` | query + lab/filter tests |
| AC-6 | File una pasada + filtros + `list_truncated` | `aut271_file_list_meta_filters` |
| AC-7 | `--lib`/`--bin` sin red | suite `aut271_` |
| AC-8 | DA-2 + sellado + KA-TOR-01 por invariante | release/seal/verify |

## 7. Fuera de alcance

- Implementar **AUT-265** (solo desbloqueo contractual).
- Nuevo proveedor tracker.
- Gate obligatorio de adopción en consumidores internos.
- Cambiar semántica de mutaciones / `fetch_issue`.
- Ampliar `first` por encima del tope de página del proveedor (≤20).
- Semillas Kaizen bajo `docs/todos/` desde Dedalo/Tekton/Argos.

## 8. Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| Llamadores frágiles a JSON exacto | Campos solo aditivos; tests de verbo en puerto toleran extras |
| Filtro GraphQL Linear rechaza `state.type` | Validar con mock de query string + fixture; fallar fail-closed con error JSON tipado si el API responde error (no truncar en silencio) |
| File sin labels en FM | Filtro `label`/`labels` = no-match (ítem excluido) si no hay etiqueta; documentar en test |
| Dependencia nueva file→sddia-io | Path local; sin features pesadas; recompilar `-p file-tracker-adapter` y dependientes stale |

## 9. Veredicto Dedalo

**ok / blueprint-ready** — requisitos estables; locus DTO decidido (`sddia-io`); touchpoints y oráculos mecanizables para Tekton vía `plan.md`.
## 0.1 Evidencia técnica anclada (locked — 0 deriva desde `AUT-271` / `e5a163a0`)

Todas las rutas, referencias de línea y símbolos verificados en el repositorio vigente (sin deriva ni omisión del punto inicial en `.SddIA/...`):

| Ruta anclada | Referencias de línea verificadas | Símbolos / rol |
|--------------|----------------------------------|----------------|
| `.SddIA/project.md` | — | Manifiesto Core-self (`tracker.provider: linear`, `team_key: AUT`, `project_id`, `state_map`) |
| `SddIA/core/capability-bindings.md` | — | Binding `tracker:lifecycle` → `tool:linear-tracker-adapter` |
| `SddIA/library/norms/capability-taxonomy.md` | — | Taxonomía de capacidades `tracker:lifecycle` |
| `SddIA/engine/execute-process/src/engine/handlers/refine_item/dor.rs` | — | Perfiles DoR (`kaizen`, etc.) |
| `SddIA/engine/execute-process/src/engine/tracker_lifecycle_port.rs` | `L125`, `L132`, `L158`, `L159`, `L168`, `L173`, `L202` | `LifecycleTarget`, `resolve_target`, `invoke` (puerto común `tracker:lifecycle`) |
| `SddIA/tools/linear-tracker-adapter/src/main.rs` | `L178`, `L206`, `L277`, `L308`, `L432`, `L508`, `L705`, `L724`, `L726`, `L773` | `issue_reduced` (`L178-L206`), `build_list_issues_query` (`L277-L308`), `lab_inline_mock` (`L432-L508`), `list_issues_first` (`L705-L724`), `run_list_issues` (`L726-L773`) |
| `SddIA/tools/linear-tracker-adapter.md` | — | Contrato documental de la herramienta `linear-tracker-adapter` |
| `SddIA/tools/file-tracker-adapter/src/lib.rs` | `L233`, `L276` | `list_issues` (`L233-L276`), `dispatch`, `frontmatter`, buckets `pending`/`done`/`stories` |
| `SddIA/engine/execute-process/src/engine/handlers/tracker_backlog_query.rs` | `L73`, `L75`, `L95`, `L176` | Consumidor `list_issues` (`L95-L176`); adopción de `paginate_all` opcional (`L-CALLERS`) |
| `SddIA/engine/execute-process/src/engine/handlers/tracker_linear_markdown_sync.rs` | `L128`, `L138` | Consumidor `list_issues` (`L128-L138`); adopción opcional (`L-CALLERS`) |
| `SddIA/daemons/linear-bridge-watcher/src/main.rs` | `L81`, `L117`, `L124` | `invoke_list_issues` (`L81-L124`); adopción opcional (`L-CALLERS`) |

- **Línea base SHA anclada:** `e5a163a0` (71 ítems / 4 páginas).
- **Referencias tracker ancladas:** `AUT-271` (este ciclo), `AUT-265` (desbloqueado, fuera de alcance).

## 5.1 Plan de verificación `--lib` aislada y guarda `ecryptfs` (`<= 128` B)

- **Contrato `tracker:lifecycle` (`sddia-io` + `execute-process`):**
  - `cargo test -p sddia-io --lib aut271_` — verifica `ListIssuesParams` (defaults `paginate_all=false`, `only_open=false`, `max_pages=50`, `max_items=1000`, `merge` de `label`+`labels`) y `ListIssuesResult` (`pages_fetched`, `total_returned`, `list_truncated`, `page_info`).
  - `cargo test -p execute-process --lib tracker_lifecycle_port` — verifica passthrough retrocompatible de `tracker_lifecycle_port::invoke` hacia `file-tracker-adapter` conservando los metadatos aditivos (`pages_fetched`, `total_returned`, `list_truncated`, `page_info`).
- **`linear-tracker-adapter` sin red real (`tiny_http`):**
  - `cargo test -p linear-tracker-adapter --bin linear-tracker-adapter aut271_` — servidor `tiny_http` en memoria (`127.0.0.1:0`, ya presente en `[dev-dependencies]` de `SddIA/tools/linear-tracker-adapter/Cargo.toml`) simulando ≥2 páginas GraphQL con `pageInfo { hasNextPage endCursor }`, validando `paginate_all=true`, `paginate_all=false`, `max_pages`, `max_items`, `list_truncated` fail-closed y filtros `only_open`/`state_types`/`label`/`labels` + `lab_inline_mock`.
- **`file-tracker-adapter` con `TempDir`:**
  - Añadir `tempfile = "3.10"` en `[dev-dependencies]` de `SddIA/tools/file-tracker-adapter/Cargo.toml`.
  - `cargo test -p file-tracker-adapter --lib aut271_` — crea fixtures en `tempfile::TempDir` (`pending`/`done`/`historias` con frontmatter `status`/`labels`), validando `pages_fetched: 1`, `total_returned`, `list_truncated: total_matched > max_items`, `page_info: { has_next_page: false, end_cursor: null }`, filtros `only_open`/`state_types`/`label`/`labels` y 0 rutas absolutas de host.
- **Guarda `ecryptfs` (`file_name.len() <= 128` B):**
  - Si cualquier test unitario o prueba de integración genera artefactos efímeros de runtime, telemetría o ficheros de fixture en disco, incluir aserción explícita `assert!(file_name.len() <= 128)` bytes para evitar fallos `ENAMETOOLONG` sobre sistemas de ficheros cifrados `ecryptfs`.
