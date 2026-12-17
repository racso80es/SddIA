---
feature_name: aut-278
created: "2026-12-17"
process: bug-fix
phase: design
branch_name: fix/aut-278
persist_ref: docs/fixes/aut-278
tracker_ref: AUT-278
execution_id: "8d0f1c8e-195e-4796-89ec-bd360aca576a"
priority: high
effort_est: S
value_class: FRICCION
delivery_mode: branch_pr
base: main @ 9258f99a
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-272
  - AUT-273
  - AUT-275
  - AUT-277
  - AUT-269
  - AUT-166
friction:
  - CONTRABANDO_SUSTRATO
  - PEGAMENTO_COGNITIVO
---

# Spec — AUT-278: proyectar artefactos MCP a `persist_ref` y promover diseño `blocked` en `--resume`

Entrada: `objectives.md` (misión truncada en «hacia persi») + semilla orquestador (criterio de cierre completo) + código vivo @ `9258f99a` (main).
Fix quirúrgico en `agent_runtime` + `executor` (resume de fase diseño). **No** se emite `plan.md`: sin blueprint genómico ni mutación de proceso; `bug-fix` no exige plan (`require_plan_for_process` solo `feature`|`refactorization`); este `spec.md` es contrato suficiente para Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — `persist_ref` / `execution_id` / `branch_name` / proceso alineados; misión cortada; completar con semilla |
| Semilla orquestador | OK — anclas `mcp_workspace_cache_root` L1093–L1103, `agent_runtime_cwd` L1120–L1131, `executor` L609–L643 / L617 / L654; criterios (1)–(4) |
| Código vivo | OK — cwd MCP en cache sin proyección; `resume_skip_or_block` solo promueve `awaiting_agents`\|`simulated`; `design_artifacts_ready` lee `repo/{persist_ref}` |
| Precedentes | OK — AUT-275 (DA-2 `project_root` relativo → `--root .` resuelve bajo cwd cache); AUT-166/resume; AUT-271 contingencia `CONTRABANDO_SUSTRATO` |
| `plan.md` | **No emitido** — 2 touchpoints de producto; sin L-olas de proceso |

Nota MCP 1×N: `fs_*` del `sddia-workspace-server` materializa bajo el `project_root` del piloto (cwd Core / cache workspace `mcp_workspace_cache_root()/{execution_id}`). `objectives.md` vive en instance-root `docs/fixes/aut-278/`; este `spec.md` se escribe vía MCP en el mismo `persist_ref` relativo. Runtime/PPR proyecta PersistKind::Fix — no editar `_agent_handoff.md`. Este PBI **cierra** la proyección determinista que hoy falta antes de `design_artifacts_ready`.

## Problema

En fase de diseño MCP (1×N con `project_root` presente):

1. **CONTRABANDO_SUSTRATO** — `agent_runtime_cwd` (L1120–L1131) fija `current_dir` en `mcp_workspace_cache_root()/{execution_id}` (vía `mcp_workspace_cache_root` L1093–L1103). El agente escribe `spec.md`/`plan.md` con MCP `fs_write` bajo ese root. `design_artifacts_ready` (`execution_registry.rs`) solo mira `repo.join(persist_ref)/spec.md` (+ `plan.md` si aplica). **No hay** proyección automática cache → `persist_ref` del repo instancia antes del gate de resume.
2. **PEGAMENTO_COGNITIVO** — En `resume_skip_or_block` (`executor.rs` L609–L643), si `phase_reports` trae `status: "blocked"` en diseño, L617 solo acepta `awaiting_agents`\|`simulated`. Aunque los artefactos ya estén en `persist_ref`, no se promueve a `executed` (`interactive_relay_artifacts_ready`); cae a `Ok(None)` (L654) y **relanza** diseño en `--resume`.

Impacto: bucle de diseño / contingencias manuales (p. ej. recuperación desde `agent_stream.ndjson`); ciclo 2026-12-J (AUT-272, AUT-273, AUT-275, AUT-277) expone el mismo patrón.

## Reproducción (locked)

### A — Artefactos en cache, ausentes en persist_ref

1. Ejecutar `bug-fix` / `feature` con `project_root` presente y diseño MCP (agent cwd = cache).
2. Dedalo materializa `docs/fixes/<slug>/spec.md` vía MCP `fs_write` (éxito en cache).
3. Inspeccionar `repo/docs/fixes/<slug>/spec.md` → ausente o stub; cache sí tiene el fichero.
4. `--resume`: `design_artifacts_ready` → false → `Ok(None)` → relanza diseño.

### B — `blocked` con ready=true no promociona

1. `phase_reports` diseño con `status: "blocked"` y `spec.md` ya en `persist_ref`.
2. `--resume` → L617 no matchea → `Ok(None)` → relanza (no `interactive_relay_artifacts_ready`).

Anclas (main @ `9258f99a`):

```text
agent_runtime.rs::mcp_workspace_cache_root          L1093–L1103
agent_runtime.rs::agent_runtime_cwd                 L1120–L1131  // cwd = cache/{execution_id}
agent_runtime.rs::mcp_servers --root project_root   ~L2054–L2087
execution_registry.rs::design_artifacts_ready       L234–L245   // repo/{persist_ref}
executor.rs::resume_skip_or_block                   L609–L654
  matches!(status, "awaiting_agents" | "simulated") && is_design_phase  // L617 ★
  // blocked → Ok(None) relaunch                                           // L654 ★
```

Ola 0: capturar evidencia reproducible pre-fix → `{persist_ref}/oracle-red.log` (KZ-PRM-01) antes de editar `.rs`.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| CWD MCP | Con `project_root` no vacío, cwd del agente = cache por ejecución; aislado del worktree/repo. |
| `--root` relativo | Tras AUT-269/275, `project_root` documental puede ser `.` → MCP root resuelve bajo cwd cache; `fs_write` no toca instance `persist_ref`. |
| Gate resume | `design_artifacts_ready` es oráculo de **repo**; sin proyección previa, ready=false aunque el agente «escribió OK». |
| Status `blocked` | Promoción `interactive_relay_artifacts_ready` excluye `blocked`; fail-open a relanzar diseño (pegamento). |

```text
project_root presente
  → cwd = mcp_workspace_cache_root()/{eid}
  → MCP fs_write → cache/{persist_ref}/spec.md
  → design_artifacts_ready(repo/…) = false
  → --resume Ok(None) relanza diseño

phase status=blocked + ready=true
  → L617 no incluye blocked
  → Ok(None) relanza (PEGAMENTO_COGNITIVO)
```

## Directrices (D1–D4)

| ID | Decisión |
|----|----------|
| **D1** | Doble punto de disparo. (1) Al concluir la fase de diseño en `agent_runtime.rs` (tras el invoke, ancla pre-fix L2213–L2243), si `execution_id` y `persist_ref` son no vacíos y hay artefactos en caché MCP, proyectar con `allow_overwrite_if_newer: true`. (2) En `executor.rs::resume_skip_or_block`, proyectar con `allow_overwrite_if_newer: false` **antes** de `design_artifacts_ready` en: rama `status == "executed"` cuando `is_design_phase` (ancla pre-fix L573–L580); rama de diseño ampliada (ancla L617) a `awaiting_agents` \| `simulated` \| `blocked`; y antes del gate de entrada a `execution` (ancla L644–L645). Origen: `mcp_workspace_cache_root()/{execution_id}/{persist_ref}/`. Destino: `repo/{persist_ref}/`. `spec.md` siempre que exista en origen; `plan.md` solo si existe en origen. Si `require_plan` y falta `plan.md`, el gate existente sigue fail-closed. |
| **D2** | Ampliar el match de promoción a `matches!(status, "awaiting_agents" \| "simulated" \| "blocked")` cuando `is_design_phase`; promoción a `executed` + `reason: interactive_relay_artifacts_ready` **solo** si tras proyectar `design_artifacts_ready(...)` es true. Si `prior.status == "blocked"` y ready sigue false, mantener `Ok(None)` fail-closed. La rama `executed` de diseño proyecta y conserva el skip `resume_already_executed` (no relanza diseño). |
| **D3** | Guardrails del helper `project_mcp_design_artifacts_from_root(cache_root, repo, execution_id, persist_ref, allow_overwrite_if_newer)` envuelto por `project_mcp_design_artifacts_to_persist` (resuelve `mcp_workspace_cache_root`). Rechazar `execution_id`/`persist_ref` vacíos, absolutos o con componente `..`. Exigir `src != dst` (canónico si ambos existen; si no, normalizado) para no auto-truncar si la raíz MCP apuntase al repo. Política: post-diseño (`allow_overwrite_if_newer: true`) copia si `dst` no existe, está vacío (`len == 0`) o `src.mtime > dst.mtime`; `--resume` (`false`) copia solo si `dst` no existe o está vacío (preserva ediciones posteriores). Lista blanca estricta: `spec.md` y `plan.md` (este solo si existe en origen). Prohibido copiar `_agent_handoff.md`, `.cursor/mcp.json` y `agent_stream.ndjson`. Crear directorios padre de `dst` si faltan. No borrar destino si el origen no existe. |
| **D4** | Frontera intacta: no cambiar `agent_runtime_cwd` ni `sddia-workspace-server`. Alcance de código = `agent_runtime.rs` + `executor.rs` (+ tests `aut278_*` en `execute-process`). No mutar `design_artifacts_ready` salvo su uso como oráculo. Baseline de código vivo: `main @ 9258f99a`. Semillas `docs/todos/` solo vía Cúmulo / Kaizen_Alert_Required. |

## Solución

### L1 — Proyección MCP → persist_ref (AC-1)

En `agent_runtime.rs` (junto a `mcp_workspace_cache_root`):

1. Helper `pub(crate)` `project_mcp_design_artifacts_from_root(cache_root, repo, execution_id, persist_ref, allow_overwrite_if_newer) -> Result<usize, String>` y envoltorio `project_mcp_design_artifacts_to_persist(repo, execution_id, persist_ref, allow_overwrite_if_newer)` que resuelve `mcp_workspace_cache_root()`:
   - Validar tokens relativos (no vacíos, sin `..`, sin prefijo absoluto).
   - `src != dst` antes de copiar.
   - Lista blanca: `spec.md`; `plan.md` solo si el origen es fichero.
   - Post-diseño: `allow_overwrite_if_newer: true`. `--resume`: `false` (no clobber de destino no vacío).
   - `create_dir_all` de padres de `dst`; conteo de copias; error de validación o I/O → `Err` (el resume no inventa ready: si la proyección falla, `design_artifacts_ready` permanece false).
2. Disparo post-diseño: al terminar el invoke de una fase de diseño (`Diseño de Blueprint` | `Diseño del fix` | `Diseño de refactor`) en `invoke_agent_phase`, si hay `execution_id`, `persist_ref` y `spec.md` o `plan.md` en caché, proyectar con overwrite-if-newer.
3. Disparo `--resume`: `project_mcp_design_artifacts_to_persist(..., false)` antes de cada `design_artifacts_ready` citado en D1 (executed de diseño, promoción de diseño, gate de `execution`).

### L2 — Promoción `blocked` (AC-2)

En L617:

```text
# Antes (L617 @ 9258f99a)
matches!(status, "awaiting_agents" | "simulated") && is_design_phase

# Después
matches!(status, "awaiting_agents" | "simulated" | "blocked") && is_design_phase
```

Promoción solo tras proyección y `design_artifacts_ready == true`: reconcile `execution_id`, `status=executed`, `reason=interactive_relay_artifacts_ready`, `handler=execution-resume`. `blocked` sin artefactos permanece `Ok(None)`.

Además, en `status == "executed"` + fase diseño, proyectar (sin clobber) antes del retorno `resume_already_executed`, para que ejecuciones cuyo diseño cerró `executed` con `spec.md` solo en caché queden listas antes de `execution`. El gate `resume_design_artifacts_missing` proyecta igual antes de fallar.

### L3 — Tests unitarios (AC-3)

En `execute-process` (`agent_runtime` y/o `executor`):

| ID | Caso |
|----|------|
| `aut278_proj_spec_and_plan` | Caché en `TempDir` (`cache_root: &Path`, sin mutar env global): `spec.md` y variante `plan.md` si `require_plan` → `design_artifacts_ready`. No copia `_agent_handoff.md`, `.cursor/mcp.json`, `agent_stream.ndjson`. Rechaza `..`, rutas absolutas y `src == dst`. |
| `aut278_resume_no_clobber_manual_edit` | `allow_overwrite_if_newer: false` y `spec.md` destino no vacío: no se sobrescribe. |
| `aut278_blocked_ready` | `prior.status == blocked` en diseño + `spec.md` en caché o persist → `executed` / `interactive_relay_artifacts_ready`. |
| `aut278_blocked_not_ready` | `blocked` en diseño sin `spec.md` ni caché → `Ok(None)`. |
| `aut278_executed_design_projects` | `executed` en diseño con `spec.md` solo en caché → proyección antes de execution (`design_artifacts_ready`). |
| Regresión | `agent_runtime_cwd_is_outside_repo_when_project_bound` y `resume_after_provider_switch_from_awaiting_agents_advances_when_design_ready`. |

Tests del helper reciben `cache_root: &Path` (`TempDir`). El camino `--resume` resuelve la raíz MCP por `mcp_workspace_cache_root()`; el override de test es thread-local (`cfg(test)`), no una variable de entorno global.

### L4 — KA-TOR-01 (AC-4)

Tras parche: `sddia-qa verify-compiled-capsules` / peaje KA-TOR-01 en verde (`stale_count: 0`). Si el crate `execute-process` queda stale, sellar con política del ciclo (`write_genome: false`, `write_witness: true`) — sin ampliar `LIVE_ORGANS`.

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | Antes de `design_artifacts_ready` en resume de diseño, los artefactos MCP de diseño se proyectan deterministamente cache → `repo/{persist_ref}` (`spec.md`; `plan.md` si existe en origen). |
| AC-2 | `status: "blocked"` se acepta junto a `awaiting_agents`\|`simulated` en L617 cuando `is_design_phase` y `design_artifacts_ready` es true → promoción `interactive_relay_artifacts_ready`. |
| AC-3 | Tests unitarios: proyección MCP; promoción `--resume` desde `blocked` con ready=true; fail-closed ready=false. |
| AC-4 | KA-TOR-01 en verde tras el cambio. |

## Fuera de alcance

- Cambiar `agent_runtime_cwd` para apuntar al repo (el aislamiento cache permanece).
- Reescribir `sddia-workspace-server` para dual-write instance/root.
- Ampliar proyección a artefactos no-diseño (`implementation.md`, logs, etc.) salvo que Tekton demuestre rojo en Ola 0 — entonces Kaizen vía Cúmulo.
- Mutar genomas / `docs/todos/` desde Tekton/Argos.

## Handoff Tekton

1. Ola 0: `oracle-red.log` (repro A y/o B) antes del parche.
2. Implementar L1–L3 en `SddIA/engine/execute-process`.
3. `cargo test -p execute-process --lib` filtros `aut278_` / resume / proyección.
4. KA-TOR-01 + `oracle-green.log`.
5. `implementation.md` / `execution.md` / `validacion.md` bajo este `persist_ref`.
