---
feature_name: aut-322
created: "2026-12-22"
process: bug-fix
phase: design
branch_name: fix/aut-322
persist_ref: docs/fixes/aut-322
pbi_ref: AUT-322
tracker_ref: AUT-322
document_id: PBI-CORE-GITIGNORE-FRACTURE-DEDUP
execution_id: "9cdac224-4c10-4e34-8119-344044c6ccdc"
priority: medium
effort_est: S
value_class: HIGIENE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-218
  - AUT-188
  - AUT-226
  - MAN-63
  - AUT-98
---

# Spec — AUT-322: ignorar índice efímero `fracture-dedup`

Entrada: `objectives.md` + semilla `PBI-CORE-GITIGNORE-FRACTURE-DEDUP` / tracker **AUT-322**.
Fix quirúrgico de higiene Git. **No** se emite `plan.md`: sin blueprint genómico ni mutación de proceso; este `spec.md` es contrato suficiente para Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión, rama `fix/aut-322`, `execution_id`, AC-1..AC-3 citados |
| Cuerpo Linear AUT-322 | **No materializado** en esta sesión (MCP sin adaptador Linear). Los textos AC-1..AC-3 de diseño se anclan a la misión + evidencia de árbol + precedentes MAN-63 / AUT-188 / AUT-226. Si el issue lista otra redacción, Argos no recorta ACs: escalar `refine-item`. |
| `.gitignore` raíz | OK — cubre `.SddIA/state/active-executions.*` y `dlq-kaizen-alerts.json`; **ausentes** `fracture-dedup.json` y `fracture-dedup.json.tmp` |
| `SddIA/core/cumulo.paths.json` | OK — `paths.fractureDedup` = `.SddIA/state/fracture-dedup.json` |
| `fracture_dedup.rs` | OK — escritor `write_json_atomic` (`path.with_extension("json.tmp")` → `fracture-dedup.json.tmp`) |
| `route_domain_core.rs` | OK — `System_Fracture_Detected` llama `record_fracture` / `find_event_id_by_content_hash` |
| `workspace_init.rs` `path_in_scope` | OK — allowlist solo `active-executions*`; `fracture-dedup*` **fuera** |
| `qa_attestation.rs` gate pre-PR | OK — cualquier porcelain fuera de `{persist}/validacion.md` → `worktree_not_closed` |
| `.git/info/exclude` | OK — sin regla local para `fracture-dedup` |
| Disco `.SddIA/state/` | `fracture-dedup.json` y `.tmp` **ausentes** en el instante de diseño |
| MCP `git_status` | `?? docs/fixes/aut-322/` — 0 líneas `fracture-dedup` (ficheros ausentes; no prueba ignore) |
| Corrida `check-ignore` / `sddia-qa` en Diseño | **No materializada** — `run_check` deniega `git`/`rg`; Ola 0 en Ejecución (Tekton) |

## Problema

`.SddIA/state/fracture-dedup.json` es estado de instancia escrito por `record_fracture` (AUT-218) para deduplicar `System_Fracture_Detected`. La escritura atómica deja también `fracture-dedup.json.tmp` hasta el `rename`. Ninguna de las dos rutas figura en `.gitignore` de raíz. `path_in_scope` de `workspace_init` tampoco las trata como alcance. Cuando el runtime materializa el índice, `git status --porcelain` lista `?? .SddIA/state/fracture-dedup.json` (y el `.tmp` si queda residual) y dispara:

1. `workspace_init` → `dirty-worktree` (paths fuera de `persist_ref`).
2. Gate pre-PR QA de `delivery-close-cycle` → `worktree_not_closed`.

Impacto: fricción de worktree sucio en cada fractura, riesgo de versionar estado de instancia (DA-2) y bloqueo de cierre sin `SDDIA_LAB_ALLOW_DIRTY=1`.

## Reproducción (locked)

1. Clon / worktree **sin** regla local en `.git/info/exclude` para estas rutas.
2. Provocar escritura del índice: `record_fracture` → `.SddIA/state/fracture-dedup.json` (Cúmulo `paths.fractureDedup`). Opcional: dejar residual `fracture-dedup.json.tmp`.
3. `git status --porcelain` lista esas rutas como untracked (estado pre-fix).
4. `workspace_init` o gate pre-PR → dirty / `worktree_not_closed`, salvo bypass de laboratorio.

En el instante de diseño los ficheros **no** están en disco; la Ola 0 debe materializar fixture o esperar la escritura runtime **antes** de tocar `.gitignore`.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| SSOT ruta | `cumulo.paths.json` `paths.fractureDedup` → `.SddIA/state/fracture-dedup.json` |
| Escritor | `fracture_dedup.rs`: `DEFAULT_FRACTURE_DEDUP_REL`, `write_json_atomic` escribe `.tmp` y `rename` |
| Call-site | `route_domain_core.rs` `write_pending_domain_event_file` si `event_type == System_Fracture_Detected` |
| `.gitignore` | Bloque `.SddIA/state/` ignora `tracker-outbound/`, `active-executions.json` (+ `.tmp` / `.lock` / `*.tmp`) y `dlq-kaizen-alerts.json`; **omite** `fracture-dedup.json` y `fracture-dedup.json.tmp` |
| Allowlist init | `path_in_scope` admite solo `active-executions*`; no cubre dedup |
| Índice Git (diseño) | Ficheros ausentes + porcelain sin `D` ⇒ **no** tracked ahora. Tekton revalida; si aparecen tracked, desindexar sin borrar disco |
| Directorio `.SddIA/state/` | Contiene `forge-pbi/` (JSON de instancia presentes). **Prohibido** ignorar el directorio entero |

Cadena causal:

```text
System_Fracture_Detected
  → record_fracture → write_json_atomic
  → .SddIA/state/fracture-dedup.json[.tmp]
  → porcelain ?? (no ignore, no path_in_scope)
  → dirty-worktree / worktree_not_closed
```

Paridad: `active-executions.json` y `dlq-kaizen-alerts.json` ya están en el mismo bloque de exclusión; el índice de fracturas quedó fuera del genoma de ignore.

## Directrices (D1–D4)

| ID | Decisión |
|----|----------|
| **D1** | Tratar ambas rutas como estado efímero de instancia (paridad `active-executions.json` + `.tmp`): dos líneas explícitas en `.gitignore` de raíz. |
| **D2** | Conservar escritor, schema, retención y clave Cúmulo. Cero mutación Rust / proceso / `path_in_scope` en este fix: el ignore hace que porcelain deje de listar las rutas. |
| **D3** | Si en Ejecución `git_status` muestra las rutas como tracked (`M`/`D`/staged), desindexar vía `skill:git-manager` **sin** borrar el working tree. Schema congelado de git-manager **no** expone `rm --cached`; Tekton documenta el hueco y no inventa éxito de untrack. Estado observado en Diseño: no tracked. |
| **D4** | Oráculos: `fs_read` `.gitignore` + porcelain MCP `git_status` + exclude limpio. `git check-ignore` solo si hay cápsula gobernada; MCP `run_check` deniega `git` (precedente MAN-63). Prohibido inventar stdout. |

## Solución

### Ola 0 — oráculo en rojo (antes de mutar `.gitignore`)

Tekton materializa `{persist_ref}/oracle-red.log` con evidencia **real**:

1. `fs_read` `.gitignore`: ambas rutas **ausentes**.
2. `fs_read` `.git/info/exclude`: sin regla `fracture-dedup`.
3. Asegurar presencia en disco de `.SddIA/state/fracture-dedup.json` (runtime o fixture JSON mínimo). Si se prueba el tmp, crear también `.SddIA/state/fracture-dedup.json.tmp`.
4. MCP `git_status`: porcelain **lista** `??` (o `M`) esas rutas → rojo AC-2.

No mutar `.gitignore` hasta capturar ese rojo. No usar `SDDIA_LAB_ALLOW_DIRTY=1`.

### L1 — Ignorar (AC-1)

Añadir al bloque de estado de instancia en `.gitignore`, junto a `dlq-kaizen-alerts.json`:

```gitignore
# Dedup de fracturas de instancia (AUT-218 / AUT-322; DA-2 — no versionar)
.SddIA/state/fracture-dedup.json
.SddIA/state/fracture-dedup.json.tmp
```

Dos rutas literales (semilla). Sin glob `.SddIA/state/` ni `.SddIA/state/*`.

### L2 — Worktree limpio con índice presente (AC-2)

Tras L1, con los ficheros aún en disco:

1. MCP `git_status` → **0** líneas cuya ruta sea `fracture-dedup.json` o `fracture-dedup.json.tmp`.
2. `fs_list` / `fs_read` confirman que el JSON (y el tmp si existía) **permanecen** en disco.
3. `fracture_dedup.rs` / call-site intactos.

### L3 — Alcance de entrega (AC-3)

Inventario / `diff_name_only` vía git-manager cuando exista commit: únicamente `.gitignore` + artefactos `docs/fixes/aut-322/` (+ audit de proceso si el runtime lo emite). **0** paths nuevos versionados bajo `.SddIA/`. KA-TOR-01: sin cambio de código compilado; no exigir rebuild.

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | `.gitignore` de raíz declara `.SddIA/state/fracture-dedup.json` y `.SddIA/state/fracture-dedup.json.tmp` en el bloque de estado de instancia. | MCP `fs_read` `.gitignore` (Ola 0 rojo = ausentes; post-L1 = presentes). `check-ignore -v` solo con cápsula gobernada; si Cerbero deniega `git`, no inventar: proxy `fs_read` + AC-2. |
| **AC-2** | Con esos ficheros presentes en disco, `git status --porcelain` **no** los lista. Exclude local sin esas reglas. | MCP `git_status`; `fs_read` `.git/info/exclude`; `fs_read` de los JSON en disco. Ola 0: porcelain **sí** los lista. |
| **AC-3** | Entrega acotada: `.gitignore` + `docs/fixes/aut-322/`; escritor AUT-218 intacto; `workspace_init` / gate pre-PR no ven dirty por estas rutas; sin bypass `SDDIA_LAB_ALLOW_DIRTY`. | Inventario porcelain post-L1; `fs_read` `fracture_dedup.rs`; diff de entrega vía git-manager; 0 writes `docs/todos/`. Capa `delivery_close` efectiva puede diferirse al resume canónico (precedente MAN-63 AC-4), documentada en `execution.md`. |

## Fuera de alcance

- Cambiar schema, retención (`DEFAULT_RETENTION_MAX`), ruta Cúmulo o lógica `record_fracture` / hash de contenido.
- Ampliar `path_in_scope` (el ignore basta si porcelain queda limpio).
- Ignorar `.SddIA/state/` o `forge-pbi/`.
- Mutar `dlq-kaizen-alerts.json`, `active-executions*`, telemetría u `ecosystem-health.json`.
- Forja genómica / blueprint de proceso.
- Semillas Kaizen en `docs/todos/` (solo `agent:cumulo` / `Kaizen_Alert_Required`).
- Reescribir `{persist}/_agent_handoff.md`.
- Bypass `SDDIA_SKIP_HOOKS` / `SDDIA_LAB_ALLOW_DIRTY`.

## Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `.gitignore` | Añadir las dos rutas + comentario AUT-218/AUT-322 junto a `dlq-kaizen-alerts.json`. |
| `docs/fixes/aut-322/` | `oracle-red.log` (Ola 0); `implementation.md` / `execution.md` / `validacion.md` en fases posteriores. |
| Índice Git | Solo si Ejecución demuestra tracked; si no, no tocar. |

**No tocar:** `SddIA/engine/execute-process/src/engine/fracture_dedup.rs`, `route_domain_core.rs`, `workspace_init.rs`, `cumulo.paths.json`, `docs/todos/`.

## Remisiones

| Ítem | Destino |
|------|---------|
| Semilla | `PBI-CORE-GITIGNORE-FRACTURE-DEDUP` / **AUT-322** |
| Índice dedup | **AUT-218** (`fracture_dedup.rs`, `paths.fractureDedup`) |
| Precedentes ignore instancia | **AUT-188**, **AUT-226**, **MAN-63**, **AUT-98** |
| Aislamiento instancia | **DA-2** |
| Tormenta / impacto binario | `KA-TOR-01` (sin cambio de código) |
| Dirty init | `workspace_init.rs` `dirty_paths_outside_scope` / `path_in_scope` |
| Dirty cierre | `qa_attestation.rs` `worktree_violations_except_validacion` |

## Nota blueprint

No se emite `plan.md`: dos líneas en `.gitignore`; contrato completo (Ola 0, L1–L3, AC-1..AC-3) en este `spec.md`.

## Nota canal Linear

Cuerpo del issue **AUT-322** no materializado vía adaptador Linear/MCP. Diseño anclado en semilla inyectada + `objectives.md` + evidencia de árbol; sin inventar campos tracker adicionales.
