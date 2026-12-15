---
feature_name: aut-269
created: "2026-12-15"
process: bug-fix
phase: design
branch_name: fix/aut-269
persist_ref: docs/fixes/aut-269
tracker_ref: AUT-269
execution_id: "5b35b53e-6bcb-497f-bae3-0c5805a9aed3"
priority: high
effort_est: S
value_class: FRICCION
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
---

# Spec — AUT-269: relativizar `workspace_path` / `project_root` / `llm_process_peaje.path` (DA-2)

Entrada: `objectives.md` + semilla orquestador (fuga path de host en superficies JSON de ciclo).
Fix quirúrgico en handlers/orquestador nativos de `execute-process`. **No** se emite `plan.md`: sin blueprint genómico ni mutación de proceso; este `spec.md` es contrato suficiente para Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión / `persist_ref` / `execution_id` / rama alineados |
| Semilla orquestador (DA-2: `workspace_path`, `project_root`, `llm_process_peaje.path`) | OK |
| Código vivo | OK — `refine_item/run.rs`, `workspace_init.rs`, `executor.rs` (+ origen peaje `llm_interaction_audit.rs`) |
| Precedente AUT-235 | OK — `persist_ref` documental ya relativo; `out.project_root` quedó explícitamente absoluto (deuda que cierra este fix) |
| `plan.md` | **No emitido** — fix de serialización en handlers existentes; sin blueprint de proceso nuevo |

## Problema

Varias salidas JSON del orquestador serializan rutas **absolutas de host** (`/home/…`) en campos que deben ser literales lógicos relativos al repo (aislamiento de instancia **DA-2**):

1. **`workspace_path`** — workspace efímero `.SddIA/workspaces/…` en state/envelope de `refine-item` y en `data` del `executor`.
2. **`project_root`** — JSON de salida de `workspace_init` (y state/`data` que lo reexportan); AUT-235 lo dejó fuera de alcance a propósito.
3. **`llm_process_peaje.path`** — peaje de auditoría LLM bajo `thermodynamic_toll` en el envelope del `executor` (valor nacido en `append_interaction` / análogos).

Impacto: fugas de path de host en envelopes, telemetría/PEC, active-executions y payloads de agente; fricción aduanal Argos / higiene DA-2; no es mutación de genoma ni de `objectives.md` frontmatter (`persist_ref` ya cubierto por AUT-235).

## Reproducción (locked)

### A — `refine-item`

1. Invocar `refine_item::run` con `project_slug` + `item_ref` (lab o fixture).
2. Inspeccionar state pasado a `invoke_agent_phase` y/o `OrchestratorEnvelope.data`.
3. `workspace_path` y `project_root` (state) / `workspace_path` (envelope) empiezan por `/` (host absoluto).

### B — `workspace_init`

1. `workspace_init::run` con `project_slug` (bind activo) y `SDDIA_LAB_SKIP_GIT=1`.
2. `out["project_root"]` es absoluto (`bound.project_root.to_string_lossy()`).
3. Contraste: `out["persist_ref"]` ya es relativo (AUT-235).

### C — peaje vía `executor`

1. Ciclo lifecycle (`feature`\|`bug-fix`\|`refactorization`) con `tracker_ref` y peaje no frozen.
2. Envelope `data.thermodynamic_toll.llm_process_peaje.path` apunta a `docs/audits/{tracker}.md` con prefijo absoluto de host.

Anclas de código (árbol actual):

```text
refine_item/run.rs
  state["workspace_path"] = ws.to_string_lossy()           // ~L449–457  ★
  state["project_root"]   = bound.project_root…            // ~L449–457  ★
  envelope data["workspace_path"] = ws.to_string_lossy()   // ~L827–836  ★

workspace_init.rs
  out["persist_ref"]   = relativo (AUT-235)                // OK
  out["project_root"]  = bound.project_root abs            // ~L857      ★

executor.rs
  data["workspace_path"] ← state (bootstrap abs)           // ~L1436+    ★
  data ← merge state.workspace (incluye project_root abs)  // ~L1453+    ★
  data["thermodynamic_toll"] ← toll.llm_process_peaje.path // ~L1472+    ★

llm_interaction_audit.rs (origen peaje; I/O abs OK)
  append_* → json!({ "path": path.to_string_lossy() })     // ~L225–247  ★ origen
```

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| FS vs documental | `PathBuf` absoluto es correcto para I/O (`create_dir`, `fs::write`, `repo.join`). El defecto es **reasignar ese abs a strings JSON** sin `strip_prefix(repo)`. |
| AUT-235 D2 | Declaró `out.project_root` como metadato runtime absoluto permitido; AUT-269 **revoca** esa excepción para alinear DA-2 en el trío de campos de la semilla. |
| Bootstrap | `workspace::bootstrap_workspace` ya escribe `workspace_path` abs en state; `executor` lo reexporta sin relativizar. |
| Peaje | `audit_path(repo, …)` construye abs bajo repo; `append_*` serializa ese abs en el JSON que `thermodynamic` / `executor` adjuntan al toll. |
| Helper existente | `diff_seal::normalize_persist_ref_relative(repo, s)` (~L251–261) ya hace abs→relativo al repo; lógica genérica pese al nombre. |

## Directrices (D1–D4)

| ID | Decisión |
|----|----------|
| **D1** | Toda superficie JSON/documental de ciclo para `workspace_path`, `project_root` y `llm_process_peaje.path` debe ser ruta **relativa al `repo`** (separadores `/`). Path absoluto solo como efímero de FS. |
| **D2** | Reutilizar `crate::engine::diff_seal::normalize_persist_ref_relative` (o thin wrapper idéntico, p.ej. `path_for_json(repo, &Path)` en un módulo engine compartido si Tekton prefiere nombre neutro). Si `project_root` abs == `repo`, serializar `"."`. Cliente con `project_root` fuera del árbol Core: **no** volcar `/home/…`; preferir omitir el campo, o el literal relativo del índice si ya lo era. |
| **D3** | Mantener resolución FS con `repo.join(rel)` / `PathBuf` abs donde hoy se hace I/O. No castrar consumidores: si leen string relativo, re-anclar al repo (mismo patrón AUT-243 / `execution_workspace_report`). |
| **D4** | Vacunas `#[cfg(test)]` prefijo `aut269_`. Oráculo: `sddia-qa run-cargo-test -- -p execute-process --lib aut269`. Ola 0: capturar rojo en `{persist}/oracle-red.log` antes del parche productivo (KZ-PRM-01). |

## Solución

### L1 — `refine_item/run.rs` (AC-1)

Al construir `state` (~L449–457) y en `envelope_status` (~L827–836):

- `workspace_path` = `normalize_persist_ref_relative(repo, &ws.to_string_lossy())` → típ. `.SddIA/workspaces/refine-item/{execution_id}`.
- `project_root` (state) = relativo a `repo` (Core → `"."`).
- Opcional colateral mismo bloque: `refine_input_path` también relativo (misma doctrina; no bloquea AC si se documenta como mejora fail-soft).
- `envelope_status` necesita `&Path repo` (o el string ya relativizado) para no serializar `ws` abs.
- I/O (`workspace_dir`, `fs::write`) sigue con `PathBuf` abs.

### L2 — `workspace_init.rs` (AC-2)

En el `Ok(json!({…}))` (~L843–858):

- Sustituir serialización abs de `project_root` por forma relativa a `repo` (`"."` si coincide con `repo`).
- **No** reabrir lógica AUT-235 de `persist_ref` / `anchor_persist`.
- Ampliar vacuna `aut235_*` existente o añadir `aut269_project_root_relative_*` que aserte `out["project_root"]` sin prefijo host.

### L3 — `executor.rs` + peaje (AC-3)

Cinturón en el montaje de `data` / post-`thermodynamic::run`:

1. Si `data["workspace_path"]` (o `state`) es abs bajo `repo` → relativizar antes de emitir envelope / flush.
2. Tras adjuntar `thermodynamic_toll`, relativizar `data["thermodynamic_toll"]["llm_process_peaje"]["path"]` si presente.
3. Si se mergea `state.workspace.project_root`, aplicar la misma norma.

**Origen preferido (misma ola, 1 línea por return):** en `llm_interaction_audit::append_interaction` / `append_friction` / `append_agent_execution`, emitir `path` ya relativo vía `normalize_persist_ref_relative(repo, …)`. El executor hereda el valor limpio; el cinturón L3 cubre regresiones y bootstrap abs legado.

**Fuera del trío semilla pero recomendado si el rojo lo exige:** `workspace::bootstrap_workspace` persistir ya la forma relativa (plantilla `.SddIA/workspaces/…`) — documentar en `implementation.md` si Tekton lo incluye; no es bloqueante del contrato si L1+L3 cierran las superficies observables.

### L4 — Vacunas + Ola 0

| ID | Estímulo | Expectativa |
|----|----------|-------------|
| **T-REFINE-1** | Fixture/`run` lab refine-item | `state`/`data.workspace_path` relativo; `project_root` relativo o `"."`; **no** `starts_with('/')` |
| **T-WSINIT-1** | `workspace_init` con bind (layout tipo `project_binding` tests) | `out.project_root` relativo/`"."`; `persist_ref` sigue relativo (no regresión AUT-235) |
| **T-PEAJE-1** | `append_interaction` temp repo +/o toll tras peaje | `path` == `docs/audits/{tracker}.md` (o auditsPath cfg) sin host abs |
| **T-EXEC-1** (opc.) | Montaje `data` executor con state abs sintético | envelope sale relativizado |

**Ola 0:**

```text
sddia-qa run-cargo-test -- -p execute-process --lib aut269
```

Log → `docs/fixes/aut-269/oracle-red.log`.

### L5 — Higiene de entrega

| Gate | Criterio |
|------|----------|
| Tests | `0` fallos filtro `aut269` + no romper `aut235_*` / peaje `t_freeze_*` |
| DA-2 | Diff de envelopes/tests: **0** `/home/…` en los tres campos |
| Genoma | **0** mutación Forja (`process/`, `agents/`, `norms/`, …) |
| Alcance | Touchpoints semilla + origen peaje mínimo; sin rediseñar thermodynamic |

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | En `refine-item`, `workspace_path` (envelope + state hacia agente) y `project_root` (state) son relativos al repo / `"."`; sin path absoluto de host. | T-REFINE-1 |
| **AC-2** | `workspace_init` `out.project_root` relativo al repo / `"."`; `persist_ref` permanece relativo (AUT-235). | T-WSINIT-1 |
| **AC-3** | `llm_process_peaje.path` en toll/envelope (y JSON de `append_*` cuando escribe `path`) es relativo al repo bajo auditsPath. | T-PEAJE-1 (+ cinturón executor si aplica) |
| **AC-4** | Vacunas `aut269_*` verdes vía `sddia-qa run-cargo-test -- -p execute-process --lib aut269`. | comando QA |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs` | Relativizar `workspace_path` / `project_root` (y opcional `refine_input_path`) en state + envelope; tests `aut269_*` |
| `SddIA/engine/execute-process/src/engine/workspace_init.rs` | Relativizar `out.project_root`; vacuna `aut269_*` / extensión aut235 |
| `SddIA/engine/execute-process/src/engine/executor.rs` | Cinturón DA-2 al montar `data` / `thermodynamic_toll.llm_process_peaje.path` / merge workspace |
| `SddIA/engine/execute-process/src/engine/llm_interaction_audit.rs` | Preferido: emitir `path` relativo en `append_*` (origen peaje) |
| `SddIA/engine/execute-process/src/engine/diff_seal.rs` | **Sin cambio** obligatorio — solo **usar** `normalize_persist_ref_relative` |
| `SddIA/engine/execute-process/src/engine/workspace.rs` | Opcional misma ola: bootstrap relativo (si Tekton lo incluye ante rojo residual) |
| `docs/fixes/aut-269/` | `implementation.md` / `execution.md` / `validacion.md` en fases posteriores; `oracle-red.log` en Ola 0 |

## Fuera de alcance

- Mutar `anchor_persist` / reabrir contrato AUT-235 de `persist_ref` documental.
- Remediar en masa envelopes históricos / audits ya escritos con paths abs.
- Genoma / Forja / `entity-manager` / procesos `.md`.
- Semillas bajo `docs/todos/` (solo Cúmulo / `Kaizen_Alert_Required`).
- Editar `{persist}/_agent_handoff.md` (runtime).
- Cambiar semántica de freeze peaje AUT-215 (`t_freeze_*` deben seguir verdes).

## Riesgos / no-regresión

- Consumidores que asumen `workspace_path`/`project_root` abs para `chdir`/FS deben re-anclar con `repo.join` (fail-closed si path escapa del repo).
- Cliente `project_root` ≠ repo Core: relativizar a **repo del handler** solo si `strip_prefix` aplica; si no, omitir o literal no-host (D2) — no inventar relativo falso bajo Core.
- `normalize_persist_ref_relative` si el abs no está bajo `repo` deja el trimmed original: las vacunas deben usar temp repos bajo un root controlado.
- No debilitar dirty-worktree / `persist_scope` (siguen en relativos lógicos).

## Dependencias

| Ítem | Relación |
|------|----------|
| `diff_seal::normalize_persist_ref_relative` | reutilizar |
| AUT-235 | `persist_ref` OK; cierra excepción `project_root` abs |
| AUT-215 / peaje freeze | no regresión `t_freeze_*` |
| AUT-243 / AUT-254 | doctrina workspace relativo / sanitizer status |

## Remisiones

| Ítem | Destino |
|------|---------|
| Semilla | AUT-269 / DA-2 paths host en trío de campos |
| Fugas | `refine_item/run.rs` ~L449–457, ~L827–836; `workspace_init.rs` ~L857; `executor.rs` montaje data/toll; `llm_interaction_audit.rs` `append_*` |
| Normalizer | `diff_seal.rs` ~L251–261 |
| Precedente | `docs/fixes/aut-235-workspace-init-objectives-relative-persist/spec.md` |
| Oráculo | `sddia-qa run-cargo-test -- -p execute-process --lib aut269` |

## Nota blueprint

No se emite `plan.md`: cambio acotado a relativización post-I/O en tres superficies semilla (+ origen peaje) y vacunas. Contrato completo (Ola 0/1, L1–L5, AC-1..4) en este `spec.md`.
