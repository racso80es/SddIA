---
feature_name: aut-367
created: "2026-12-31"
process: bug-fix
phase: design
branch_name: fix/aut-367
persist_ref: docs/fixes/aut-367
pbi_ref: AUT-367
tracker_ref: AUT-367
execution_id: "167054cd-255e-45f7-8616-1685f1b130e3"
priority: high
effort_est: M
value_class: FRICCION
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-307
  - AUT-308
  - AUT-319
  - AUT-358
  - AUT-365
impacts_doc: false
dedalo_verdict: ok
---

# Spec — AUT-367: anclas de memoria C3 cruzables (`source_uri = identity`) y semilla de consulta no nula

Entrada: `objectives.md` + semilla `bug_summary` del runtime (`async_inputs.json`). PersistKind::Fix → `docs/fixes/aut-367`.
`spec.md` + `plan.md` son el contrato de Tekton. Hay blueprint porque el arreglo toca dos productores (consulta acotada y proyección de cierre), introduce un normalizador compartido y exige vacunas `--lib` + rebuild KA-TOR-01 de `execute-process`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `docs/fixes/aut-367/objectives.md` | OK — misión cortada a ~500 chars; la semilla completa está en `bug_summary`. |
| `.SddIA/workspaces/bug-fix/167054cd-…/async_inputs.json` | OK — `bug_summary` íntegro (dos defectos), `persist_ref`, `branch_name`, `execution_id`. |
| Cuerpo Linear AUT-367 | Canal `.SddIA/state/tracker-outbound/AUT-367.jsonl`: solo eventos (`update_issue_description`, `update_issue_state`, `create_comment`). Texto del issue **no materializado**. ACs anclados a la semilla + árbol. |
| `SddIA/engine/execute-process/src/engine/bounded_agent_memory.rs` | OK — `memory_query_seed_from_inputs` (l.120), `resolve_source_uri` (l.156), `try_format_fragment`, `injected_anchors_from_fragments`, vacunas MEM2-05/AUT-319. |
| `SddIA/engine/execute-process/src/engine/memory_atom_project.rs` | OK — `build_passive_coactivation_snapshot` (l.334), `collect_relative_files_from_value` (l.440), `project_passive_coactivation` (l.479), `path_token_is_relative`, `store_key_is_absolute_host`. |
| `SddIA/engine/sddia-telemetry-rollup/src/types/memory_usage.rs` | OK — `path_hint_from_source_uri` y `paths_cross` solo aceptan prefijos `docs/` `SddIA/` `.SddIA/`; `anchor_crosses` decide `useful_hit_rate`. |
| `SddIA/engine/sddia-telemetry-rollup/src/adapters/session_evidence_fs.rs` | OK — evidencia = tokens de ruta extraídos de los ficheros de texto del workspace de la ejecución. |
| MCP `git_status` | `?? docs/fixes/aut-367/` |
| `rg`/`grep` vía `run_check` | Denegado por Cerbero (`CERBERO_DENY: executable not in whitelist`). Lectura de código hecha en host en modo solo lectura; oráculos de compilación y test quedan a Tekton. |

## Problema

```text
cierre (run_close_projections)
  build_passive_coactivation_snapshot → items kind=file con identity sucia o no anclable
  project_passive_coactivation        → payload {kind, identity, execution_id, source_hint, store_key}
                                         (sin source_uri)

fase Mayeuta/Dédalo/Argos (enrich_agent_phase_bounded_memory)
  memory_query_seed_from_inputs → None si faltan refined_requirements/bug_summary/refactor_goal
  query_bounded_atoms(query_text=None) → ranking sin semilla (embedding gemini-embedding-001@384 inútil)
  resolve_source_uri(atom) → payload.source_uri ausente → store_key = ".SddIA/vector_store/lancedb"
  injected_anchors = [{source_uri: ".SddIA/vector_store/lancedb", fingerprint: "atom-id:capability:file:…"}]

rollup (anchor_crosses)
  evidencia de sesión nunca contiene ".SddIA/vector_store/lancedb" ni "atom-id:…"
  → ningún inject es útil → useful_hit_rate = 0.0
```

Efectos:

1. **Defecto C3-a (consulta).** Todas las anclas inyectadas de átomos `capability_usage` apuntan al mismo `store_key` del store LanceDB. El cruce determinista de AUT-319 no puede acertar nunca: `useful_hit_rate` queda clavado en `0.0` aunque el proveedor de embeddings esté sano.
2. **Defecto C3-a (semilla).** Con inputs que solo traen `description` / `pbi_body` / `pbi_ref` / `persist_ref` (caso real de forja y refine), la consulta sale sin `query_text`: no hay recuperación semántica, solo los primeros 4 átomos del namespace.
3. **Defecto C3-b (proyección).** Los átomos `kind == "file"` no llevan `source_uri`, así que dependen del fallback roto de (1).
4. **Defecto C3-b (higiene).** `collect_relative_files_from_value` acepta cualquier string de `phase_reports` con `/` que empiece por `docs/` o `SddIA/` o contenga `/features/` `/fixes/`: entran como `identity` líneas de porcelain (`?? docs/fixes/x/`), viñetas (`- docs/…`), rutas entre backticks, strings con espacios o saltos de línea y rutas efímeras de instancia (`.SddIA/workspaces/<uuid>`). Esos átomos no cruzan nunca y contaminan `capability_usage`.

## Reproducción (locked)

1. `fs_read` `bounded_agent_memory.rs` → `resolve_source_uri` evalúa `store_key` antes que `identity` (y `identity` no se mira nunca).
2. `fs_read` `memory_atom_project.rs` → el `json!` de `project_passive_coactivation` no incluye `source_uri`; `collect_relative_files_from_value` solo hace `trim()` y comprueba prefijo/`contains`.
3. En host autorizado (vacuna en rojo):
   - Átomo `{kind:"file", identity:"docs/features/demo", store_key:".SddIA/vector_store/lancedb"}` → `try_format_fragment(..).source_uri == ".SddIA/vector_store/lancedb"`.
   - `memory_query_seed_from_inputs({"description":"x","pbi_ref":"AUT-1"}) == None`.
   - `collect_relative_files_from_value(json!(["?? docs/fixes/x/", "- docs/a.md", "`docs/b.md`", "docs/c.md\nmás"]))` produce identities sucias.
   - `project_passive_coactivation` sobre un item file → payload sin `source_uri`.

Ola 0 captura este rojo **antes** de mutar producto.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| `resolve_source_uri` | Orden `source_uri → store_key → source_hint → memory://`. `store_key` es la clave del store (igual para todos los átomos), no la procedencia del átomo. `identity` se ignora. |
| `memory_query_seed_from_inputs` | Solo tres claves. No usa `description` / `pbi_body` (que `workspace_init::explicit_refined_body` ya reconoce como cuerpo) ni ancla de PBI/persist. |
| `project_passive_coactivation` | No proyecta la procedencia del item: el payload no tiene `source_uri`. |
| `collect_relative_files_from_value` | Heurística `contains('/') && (prefijo || contains /features/ /fixes/)` sin normalizar ni rechazar ruido; tampoco excluye rutas efímeras DA-2. |
| Rollup | Correcto: `paths_cross` exige prefijo `docs/` `SddIA/` `.SddIA/`. El defecto es del productor, no del agregador. |

## Directrices (D1–D8)

| ID | Decisión |
|----|----------|
| **D1** | Módulo nuevo `SddIA/engine/execute-process/src/engine/relative_anchor.rs` (`pub mod relative_anchor;` en `engine/mod.rs`) con una única función pública `pub fn normalize_relative_file_anchor(raw: &str) -> Option<String>`. Fuente única para consulta y proyección; sin I/O. |
| **D2** | Reglas de `normalize_relative_file_anchor`, en orden: (a) `trim`; (b) quitar **un** prefijo de lista/porcelain si existe: `?? `, `- `, `* ` y volver a `trim`; (c) si empieza y termina por el mismo delimitador `` ` `` / `"` / `'` (longitud ≥ 2), quitarlo y volver a `trim`; (d) quitar `./` inicial y `/` finales; (e) **rechazar** (`None`) si: vacío; > 512 bytes; contiene cualquier `char::is_whitespace` o `is_control`; contiene alguno de `` ` `` `"` `'` `*` `?` `<` `>` `|` `\`; algún segmento es `..`; es ruta absoluta de host (`/…`, `~/…`, `X:\`/`X:/`); no empieza por `docs/`, `SddIA/` ni `.SddIA/`; empieza por un prefijo efímero DA-2 `.SddIA/workspaces/`, `.SddIA/telemetry/`, `.SddIA/state/`, `.SddIA/vector_store/`. (f) Devolver `Some(limpia)`. Determinista e idempotente: `n(n(x)) == n(x)` para todo `Some`. |
| **D3** | `memory_query_seed_from_inputs`: orden `refined_requirements → bug_summary → refactor_goal → description → pbi_body`; el primero no vacío (tras `trim`) gana. Si ninguno, semilla compuesta con las partes no vacías de `[pbi_ref ∨ tracker_ref, feature_name, persist_ref]` unidas por un espacio. `None` solo si todo está vacío. Siempre `truncate_chars(.., SEED_MAX_CHARS)` (512 chars, frontera de `char`). Firma pública sin cambios. |
| **D4** | `resolve_source_uri` nuevo orden: (1) `payload.source_uri` no vacío → si es absoluta de host `None` (abstención, comportamiento actual), si no se devuelve tal cual; (2) `payload.identity` → si `normalize_relative_file_anchor` da `Some(p)`, devolver `p` (rescata átomos legados ya indexados sin re-proyección); (3) `store_key`, `source_hint` (comportamiento actual); (4) `memory://{ns}/{coll}/{logical}` (actual). `resolve_source_fingerprint` y `try_format_fragment` sin cambios. |
| **D5** | `project_passive_coactivation`: para `item.kind == "file"`, `identity` pasa por `normalize_relative_file_anchor`; `None` → `skipped += 1` y no se hace upsert; `Some(p)` → `identity = p` y el payload añade `"source_uri": p`. Para otros `kind` el payload no cambia (sin `source_uri`). `store_key` se conserva en el payload (lo usa el VMI y AUT-358). Id lógico `capability:file:{p}` (con la identity normalizada). |
| **D6** | `collect_relative_files_from_value`: en la rama `Value::String`, sustituir la heurística por `normalize_relative_file_anchor(s)`; `Some(p)` → item `{kind:"file", identity:p, source_hint:"phase_report"}` deduplicado por `("file", p)`. Se elimina la aceptación por `contains("/features/")` / `contains("/fixes/")` sin prefijo válido (el rollup no puede cruzarlas). `build_passive_coactivation_snapshot` aplica el mismo normalizador a `persist_ref` / `feature_persist_ref`. |
| **D7** | Conservar: presupuesto `bounded_agent_memory_budget`, gate `is_memory_query_phase`/`is_tekton_execution_phase`, `MemoryQuerySampleDto`/`InjectedAtomAnchorDto` (cero campos nuevos), contrato `sddia.cognitive.memory` y `CONTRACT_VERSION`, `relative_lancedb_store_key`, `sddia-telemetry-rollup` íntegro, mirror Python `kalma2-agent-runtime-cursor.py` (su `seed` es de prompt, no de memoria). Cero rewrite de `.SddIA/telemetry/` ni de `.SddIA/vector_store/`. Cero `docs/todos/`. |
| **D8** | Vacunas `--lib` con prefijo `aut367_` (nombres ≤ 128 B) en los tres ficheros de producto. Rutas de host en vacunas DA-2 construidas por concatenación (patrón `aut261_`/`aut365_`). Rebuild KA-TOR-01 de `execute-process` (debug + release). |

## Mapa locked post-fix

### `normalize_relative_file_anchor`

| Entrada | Salida |
|---------|--------|
| `docs/features/demo` | `Some("docs/features/demo")` |
| `  ./docs/fixes/aut-367/  ` | `Some("docs/fixes/aut-367")` |
| `?? docs/fixes/aut-367/` | `Some("docs/fixes/aut-367")` |
| `- SddIA/engine/execute-process/src/engine/bounded_agent_memory.rs` | `Some("SddIA/engine/execute-process/src/engine/bounded_agent_memory.rs")` |
| `` `docs/fixes/aut-365/spec.md` `` | `Some("docs/fixes/aut-365/spec.md")` |
| `.SddIA/agenda/x.md` | `Some(".SddIA/agenda/x.md")` |
| `docs/a.md\nmás texto` | `None` |
| `ver docs/a.md` / `docs/a b.md` | `None` |
| `` `docs/a.md` y `docs/b.md` `` | `None` |
| `docs/../etc/x` | `None` |
| `/home/u/docs/x` · `C:/x/docs` · `~/docs` | `None` |
| `.SddIA/workspaces/bug-fix/<uuid>` · `.SddIA/telemetry/…` · `.SddIA/state/…` · `.SddIA/vector_store/lancedb` | `None` |
| `apps/web/features/x` · `rel/store` | `None` |
| `?? ` · `` ` ` `` · `""` | `None` |

### `resolve_source_uri`

| Payload | `source_uri` resultante |
|---------|------------------------|
| `{source_uri:"docs/x", identity:"docs/y", store_key:"k"}` | `docs/x` |
| `{source_uri:"/abs"}` | `None` (abstención, igual que hoy) |
| `{identity:"docs/features/demo", store_key:".SddIA/vector_store/lancedb"}` | `docs/features/demo` |
| `{identity:"?? docs/fixes/x/", store_key:".SddIA/vector_store/lancedb"}` | `docs/fixes/x` |
| `{identity:"execute-process", store_key:".SddIA/vector_store/lancedb"}` (capsule) | `.SddIA/vector_store/lancedb` (igual que hoy) |
| `{fingerprint:"fp-ok", store_key:"rel/store"}` (vacuna `ac3_`) | `rel/store` (igual que hoy) |

### `memory_query_seed_from_inputs`

| Inputs | Semilla |
|--------|---------|
| `{refined_requirements:"r", bug_summary:"b"}` | `r` |
| `{bug_summary:"b"}` | `b` |
| `{description:"d", pbi_body:"p"}` | `d` |
| `{pbi_body:"p"}` | `p` |
| `{pbi_ref:"AUT-1", feature_name:"demo", persist_ref:"docs/features/demo"}` | `AUT-1 demo docs/features/demo` |
| `{tracker_ref:"AUT-2"}` | `AUT-2` |
| `{}` / todo vacío o espacios | `None` |
| cualquier fuente > 512 chars multibyte | truncada a 512 `char`, sin panic |

## Solución

### Ola 0 — oráculo en rojo

Tekton materializa `docs/fixes/aut-367/oracle-red.log` con los puntos 1–3 de Reproducción (vacunas `aut367_` en rojo permitidas) y, si existe, una muestra real de `.SddIA/telemetry/memory-queries/` con `injected_anchors[].source_uri == ".SddIA/vector_store/lancedb"` (solo lectura; cero rewrite).

### Producto

1. `relative_anchor.rs` (nuevo) + `pub mod relative_anchor;` en `engine/mod.rs` (D1, D2).
2. `bounded_agent_memory.rs`: `memory_query_seed_from_inputs` (D3) y `resolve_source_uri` (D4).
3. `memory_atom_project.rs`: `collect_relative_files_from_value` y `persist_ref` del snapshot (D6); `project_passive_coactivation` (D5).

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | `normalize_relative_file_anchor` cumple la tabla locked completa e idempotencia (`n(n(x)) == n(x)`). | `sddia-qa run-cargo-test --json -- -p execute-process --lib aut367_` |
| **AC-2** | `resolve_source_uri` cumple su tabla locked: `source_uri` explícito gana; `identity` válida gana sobre `store_key`; capsule/contract y `ac3_` conservan el comportamiento actual; `source_uri` absoluto sigue abstendiendo. | idem |
| **AC-3** | `memory_query_seed_from_inputs` cumple su tabla locked; `None` solo con inputs vacíos; truncado por `char`. | idem |
| **AC-4** | `project_passive_coactivation`: item `file` válido → payload con `source_uri == identity` normalizada y `store_key` presente; item `file` sucio no rescatable → `skipped`, sin upsert; item `capsule` → payload sin `source_uri`. `coactivation_omits_empty_identity` sigue `(1, 1)`. | idem |
| **AC-5** | `build_passive_coactivation_snapshot` con `phase_reports` que contienen `?? docs/fixes/x/`, `- docs/a.md`, `` `docs/b.md` ``, `docs/c.md\nmás`, `ver docs/d.md`, `.SddIA/workspaces/bug-fix/u` → items `file` exactamente `{docs/fixes/x, docs/a.md, docs/b.md}` (+ `persist_ref` normalizado), sin duplicados. `coactivation_snapshot_from_receipts` verde. | idem |
| **AC-6** | E2E de cruce: átomo proyectado por `project_passive_coactivation` (mock) para `docs/features/demo` → `query_bounded_atoms` lo inyecta con `source_uri == "docs/features/demo"` → `InjectedAtomAnchorDto::from_bounded_provenance` tiene `path_hint == Some("docs/features/demo")` → `anchor_crosses` con evidencia `{"docs/features/demo/spec.md"}` es `true` y `aggregate_memory_samples_with_evidence` da `useful_hit_rate > 0.0`. | idem |
| **AC-7** | Regresión verde: vacunas existentes de `bounded_agent_memory` (`ac1_*`, `ac2_*`, `ac3_*`, `ac4_*`, `mem2_05_*`, `phase_eligibility_*`) y de `memory_atom_project` (`relative_store_key_*`, `episodic_*`, `coactivation_*`, `aut358_*`). DA-2: ninguna salida de las funciones tocadas contiene ruta absoluta de host. | `sddia-qa run-cargo-test --json -- -p execute-process --lib` |
| **AC-8** | Rebuild KA-TOR-01 de `execute-process` debug + release; diff de entrega limitado a `relative_anchor.rs`, `engine/mod.rs`, `bounded_agent_memory.rs`, `memory_atom_project.rs` y `docs/fixes/aut-367/`; 0 paths bajo `.SddIA/telemetry/`, `.SddIA/vector_store/` y `docs/todos/`. | `sddia-qa verify-compiled-capsules --json` + porcelain vía `skill:git-manager` |

## Fuera de alcance

- Ampliar `is_memory_query_phase` a procesos distintos de `feature` (hoy `bug-fix`/`refactorization` no consultan memoria aunque la semilla reconozca `bug_summary`/`refactor_goal`). Hallazgo colateral: lo canaliza `agent:cumulo` / `Kaizen_Alert_Required`, no este fix.
- Re-proyectar o migrar átomos ya indexados en LanceDB (D4 los rescata en lectura vía `identity`).
- Cambios en `sddia-telemetry-rollup` (`anchor_crosses`, `paths_cross`, índice de evidencia) o en DTOs/contrato de memoria.
- Extraer rutas embebidas en prosa libre de `phase_reports` (solo strings que son ruta completa).
- Embeddings / proveedor (`gemini-embedding-001 @ 384` está sano; el defecto es de procedencia y semilla).
- Semillas Kaizen en `docs/todos/`.

## Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/relative_anchor.rs` (nuevo) | D1, D2 + vacunas `aut367_` del normalizador |
| `SddIA/engine/execute-process/src/engine/mod.rs` | `pub mod relative_anchor;` |
| `SddIA/engine/execute-process/src/engine/bounded_agent_memory.rs` | D3, D4 + vacunas `aut367_` (semilla, `resolve_source_uri`, E2E AC-6) |
| `SddIA/engine/execute-process/src/engine/memory_atom_project.rs` | D5, D6 + vacunas `aut367_` (snapshot, proyección) |
| `docs/fixes/aut-367/` | `oracle-red.log`, `oracle-green.log`, `implementation.md`, `execution.md` |

## Riesgos

| Riesgo | Mitigación |
|--------|------------|
| Un `.SddIA/…` legítimo cae en prefijo efímero excluido | Lista DA-2 cerrada en D2(e), alineada con AUT-365; vacuna de tabla locked. |
| Átomos legados con identity sucia no rescatable siguen anclando a `store_key` | Comportamiento actual (no regresión); nuevos cierres ya proyectan limpio (D5/D6). |
| Semilla compuesta (D3) demasiado pobre para ranking semántico | Solo es último recurso antes de `None`; las fuentes ricas (`description`, `pbi_body`) van antes. |
| Pérdida de items `file` que hoy entraban vía `contains("/features/")` | No cruzaban nunca en el rollup (prefijo obligatorio); se pierde ruido, no señal. |
| Cruce con mayor `useful_hit_rate` aparente por anclas padre/hijo | Semántica ya fijada por AUT-319 (`paths_cross`); no se toca. |
