---
feature_name: aut-297
created: "2026-12-19"
process: bug-fix
phase: design
branch_name: fix/aut-297
persist_ref: docs/fixes/aut-297
pbi_ref: AUT-297
tracker_ref: AUT-297
execution_id: "25f81647-be6d-4295-b9fe-09001e087ade"
priority: high
effort_est: S
value_class: FRICCION
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-116
  - AUT-146
  - AUT-284
  - AUT-292
  - AUT-296
friction:
  - remote_pr_unresolvable
  - DA-6_manual_gh_pr_view_bypass
invariants:
  - gate-no-env-bypass ok:true violation_count:0 scanned_files:~357
  - no-touch: sddia-io, sddia-core
---

# Spec — AUT-297: sanear `remote_pr_unresolvable` en F3 `pr-ci-status`

Entrada: `objectives.md` + semilla orquestador + código vivo (`pr_ci_status.rs`, `accept_pr_remote_ci.rs`) + precedentes AUT-284/292/296.
Fix quirúrgico del **adaptador F3** (+ endurecimiento opcional de resolución en la frontera compartida). **No** se emite `plan.md`: sin blueprint genómico ni mutación de proceso; `bug-fix` no exige plan; este `spec.md` es contrato suficiente para Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión / `persist_ref` / `execution_id` / `branch_name` / proceso alineados |
| Semilla orquestador | OK — F3 → `remote_pr_unresolvable` (anclas `pr_ci_status` + `accept_pr_remote_ci` L17–63 / L79–86); bloquea cierre autónomo; bypass temporal `gh pr view` vs DA-6; sin tocar `sddia-io`/`sddia-core`; preservar `gate-no-env-bypass` `ok:true` 0/357 |
| Código vivo | OK — anclas abajo; tipado post-AUT-296 (`skip_lab` DI; CLI `false`) |
| Precedentes | OK — AUT-146 (gate CI remoto); AUT-284 (DI `skip_lab` en frontera); AUT-292 (CLI F3); AUT-296 (quitó puente env en F3; **dejó fuera de alcance** este residual) |
| `plan.md` | **No emitido** — sin blueprint; checklist de forja en § Orden |

Nota MCP 1×N: `fs_*` materializa bajo el `project_root` del piloto. Este `spec.md` vive en `docs/fixes/aut-297/` (PersistKind::Fix). No editar `_agent_handoff.md`.

## Problema

F3 (`sddia-qa pr-ci-status`, AUT-292) es la **lectura única** canónica de PR/CI + proofs. Tras AUT-296 el CLI siempre evalúa con `skip_lab=false`. El adaptador F3 llama al assess compartido con **`inputs={}` y `state={}`**, sin flag `--pr-url`:

```text
collect_pr_ci_status
  → inputs = {} ; state = {}          ★ sin pr_url inyectable
  → assess_for_accept_merge(..., branch, skip_lab=false)
      → resolve_pr_url_for_accept     // solo inputs/state.pr_url → else gh pr view {branch}
      → sin URL → friction_id=remote_pr_unresolvable, blocked=true
```

Efecto:

1. Envelope F3 `success:true` con `pr_ci.blocked=true` / `friction_id=remote_pr_unresolvable` (lectura “ok” pero CI no usable).
2. El mismo assess bloquea **accept-pr** / handoff PPR cuando tampoco hay `pr_url` y el fallback `gh pr view {branch}` falla (`.ok()?` traga el error).
3. Operadores/agentes siguen consultando CI con `gh pr view` / checks ad hoc → **bypass temporal de DA-6** / obediencia (DA-6 veta vigilancia remota en bucle; F3 debía sustituir esa lectura manual).

Anclas (Tekton ancla a símbolos; líneas = tipado al diseño; semilla citaba L129–138 ≈ assess+envelope; en HEAD el assess está ~L116–125):

| Zona | Path | Rol |
|------|------|-----|
| `collect_pr_ci_status` | `SddIA/tools/sddia-qa/src/pr_ci_status.rs` | ★ Hardcodea inputs/state vacíos; sin `--pr-url` |
| `parse_args` / `run` / `F_PR_CI` | mismo + `capabilities_manifest.rs` | Flags: `--json|--branch|--tracker-ref|--commit` — **falta** `--pr-url` |
| `resolve_pr_url_for_accept` | `SddIA/engine/execute-process/src/engine/accept_pr_remote_ci.rs` L17–63 | inputs/state `pr_url` → else `gh pr view` + `.ok()?` |
| `assess_remote_pr_ci` | mismo L79–86 | Sin URL → `remote_pr_unresolvable` / `blocked` |
| `assess_for_accept_merge` | mismo | Wrapper resolución + assess |
| Callers merge | `accept_pr.rs` / `pull_request_review.rs` | Pasan inputs/state reales; F3 no |

## Reproducción (locked)

```text
# Desde raíz del repo piloto, rama con PR remoto existente pero SIN --pr-url
# y sin confiar en lab-skip (post-AUT-296):
SddIA/target/debug/sddia-qa pr-ci-status --json --branch <branch-con-pr>
# Observado cuando gh pr view falla / no resuelve:
#   success=true, pr_ci.blocked=true, pr_ci.friction_id="remote_pr_unresolvable"
#
# Misma frontera (unit):
cargo test -p execute-process --lib aut284_skip_lab_false_blocks_without_pr
#   friction_id == remote_pr_unresolvable
#
# Invariante a preservar (no regresión AUT-296):
SddIA/target/debug/sddia-qa gate-no-env-bypass --json
#   ok=true, violation_count=0, scanned_files≈357
```

Baseline gate post-AUT-296 (evidencia): `docs/fixes/aut-296/oracle-green.log` →
`{"ok":true,"scanned_files":357,"violation_count":0,"violations":[]}`.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Adaptador F3 incompleto | AUT-292 reutiliza `assess_for_accept_merge` pero no expone ni inyecta `pr_url`; fuerza el fallback por rama. |
| Validación bajo lab-skip | Oráculo verde AUT-292 usó `SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE`; AUT-296 cerró el puente env → el hueco de resolución queda expuesto. |
| Fail-closed silencioso | `resolve_pr_url_for_accept` hace `.ok()?` sobre `invoke_shell_executor`; stderr/diagnóstico no llegan al envelope F3. |
| DA-6 / bypass | Mientras F3 no resuelva de forma fiable, la lectura manual `gh pr view` permanece como muleta operativa. |
| Remedio incorrecto | Reintroducir `SDDIA_LAB_SKIP_*` en prod F3 / ampliar `LEGACY_SKIP_PENDING_DI` / tocar `sddia-io`/`sddia-core`. |

## Directrices (D1–D6)

| ID | Decisión |
|----|----------|
| **D1** | F3 debe poder inyectar `pr_url` en el assess: CLI `--pr-url <URL>` + parse + `inputs = { "pr_url": url }` cuando esté presente; si ausente, conservar fallback `gh pr view {branch}` (mismo contrato que accept-pr). |
| **D2** | Actualizar `F_PR_CI` en `capabilities_manifest.rs`, `usage()` en `main.rs`, `parse_args` / `Parsed` / `collect_pr_ci_status` / mensaje de ayuda. Sanitizar URL: no vacía; rechazar host-path absolutos en el envelope (reusar `json_has_absolute_host_paths` / fail-closed `invalid_parameters` o friction estable). **No** exponer skip lab por argv/env. |
| **D3** | Frontera `accept_pr_remote_ci` (L2, defensa): (a) además de `pr_url`, aceptar alias de state `remote_pr_url` (lo escribe `store_remote_ci_state` en accept-pr); (b) no tragar errores de `gh pr view` sin rastro — al menos mapear fallo a friction/diagnóstico estable **o** distinguir `remote_pr_unresolvable` (sin URL) de `remote_ci_gh_view_failed` cuando el view falla con Err (sin cambiar semántica fail-closed de merge). Alinear token-safety con `try_gh_pr_view_url` (`is_shell_token_safe`) si la rama no es segura. |
| **D4** | Tests sin env: `aut297_*` en `pr_ci_status` — con `--pr-url`/`skip_lab` inyectados; URL simulada lab (`is_lab_simulated_pr_url`) → `blocked=false` sin gh; sin URL + skip=false → blocked/`remote_pr_unresolvable` (regresión AUT-296). Vacuna frontera: `remote_pr_url` en state resuelve. |
| **D5** | **Invariante:** `gate-no-env-bypass --json` → `ok:true`, `violation_count:0` (~357). Cero literales `SDDIA_LAB_SKIP_` nuevos en prod. **No** tocar `LEGACY_SKIP_PENDING_DI`. **No** mutar `sddia-io` ni `sddia-core`. |
| **D6** | Alcance de producto preferente: `sddia-qa` (F3) + `execute-process` (`accept_pr_remote_ci` L2). Callers `accept_pr` / `pull_request_review` solo si el alias `remote_pr_url` lo exige (mínimo diff). Docs ciclo bajo este `persist_ref`. |

## Contrato de cambio (Tekton)

### L1 — Adaptador F3 (`sddia-qa`) — obligatorio

1. Añadir `--pr-url` a `parse_args` / `Parsed` / `run` / `collect_pr_ci_status`.
2. Si hay URL válida → `inputs = json!({ "pr_url": url })`; si no → `{}` (fallback rama intacto).
3. Registrar flag en `F_PR_CI` + usage `main.rs`.
4. Tests `aut297_*` (+ ajustar aut292/aut296 si el parse cambia).

### L2 — Resolución frontera (`accept_pr_remote_ci.rs`) — obligatorio mínimo alias; diagnóstico recomendado

1. En `resolve_pr_url_for_accept`, buscar claves `pr_url` **y** `remote_pr_url` en inputs/state (orden: `pr_url` gana).
2. Aplicar `is_shell_token_safe` (o equivalente ya usado en `phase_capsules`) antes de `gh pr view` por rama.
3. Opcional pero preferible: si `invoke_shell_executor` falla, no silenciar del todo — o bien propagar `Err` tipado hacia `assess_for_accept_merge`, o documentar que F3 con `--pr-url` es el camino feliz y el fallback rama permanece best-effort.

### L3 — Oráculos / invariantes

1. `sddia-qa gate-no-env-bypass --json` → `ok:true`, `violation_count:0` (materializar `oracle-green.log` bajo este `persist_ref`; Ola 0 no exige rojo de gate — el gate ya está verde; oráculo funcional F3 sí).
2. `cargo test -p sddia-qa` filtros `pr_ci_status` / `aut292` / `aut296` / `aut297`.
3. `cargo test -p execute-process --lib` filtros `aut284` / `aut297` (si L2).
4. Evidencia manual: `pr-ci-status --json --branch <b> --pr-url <url>` con URL lab-simulada o PR real → `pr_ci.blocked` coherente **sin** muleta `gh pr view` ad hoc.

### Fuera de alcance

- Mutar `sddia-io`, `sddia-core`, genoma process/`entity-manager` salvo nota documental opcional.
- Reintroducir skip lab por env/argv en F3 o ampliar `LEGACY_SKIP_PENDING_DI`.
- Cambiar semántica AUT-146 de rollup (pending/failed/empty) más allá de resolución de URL.
- Sustituir DA-6 ni autorizar `gh pr checks` en bucle.
- Blueprint de proceso / Forja / seeds `docs/todos/` (solo Cúmulo / `Kaizen_Alert_Required`).
- Editar `{persist}/_agent_handoff.md` (runtime).
- Trabajo residual AUT-296 ya cerrado (DI env); no reabrir lista legacy.

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | CLI F3 acepta `--pr-url` y lo inyecta en `inputs.pr_url` hacia `assess_for_accept_merge` | review + test `aut297_*` |
| **AC-2** | Con `pr_url` inyectado (lab-simulado o fixture), F3 no depende del fallback `gh pr view {branch}` para evitar `remote_pr_unresolvable` | `cargo test -p sddia-qa` |
| **AC-3** | Sin `pr_url` y sin PR resoluble: sigue fail-closed `blocked=true` / `remote_pr_unresolvable` (no lab-open) | test skip=false sin URL |
| **AC-4** | `resolve_pr_url_for_accept` reconoce `remote_pr_url` en state/inputs además de `pr_url` | test frontera `aut297_*` |
| **AC-5** | `gate-no-env-bypass --json` → `ok:true`, `violation_count:0` (~357); sin literales `SDDIA_LAB_SKIP_` nuevos en prod tocado | CLI JSON / `oracle-green.log` |
| **AC-6** | Diff de producto acotado a `sddia-qa` (+ `accept_pr_remote_ci` L2) y docs `docs/fixes/aut-297/`; **0** cambios en `sddia-io` / `sddia-core` | `git diff` / review |
| **AC-7** | `F_PR_CI` + usage documentan `--pr-url`; capabilities coherentes | manifest + help |

## Orden de forja sugerido

1. Ola 0: capturar repro F3 (`oracle-red` funcional: JSON con `friction_id=remote_pr_unresolvable` sin `--pr-url`) + confirmar gate verde baseline.
2. L1: `--pr-url` + tests `aut297_*` en `sddia-qa`.
3. L2: alias `remote_pr_url` (+ token-safety / diagnóstico si cabe) en `accept_pr_remote_ci`.
4. Oráculos AC-1..AC-7; `implementation.md` / `execution.md` / `validacion.md`.

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| Reintroducir env skip «para verde F3» | D5 / AC-5; CLI siempre `skip_lab=false` |
| Ampliar semántica CI (false green) | AC-3 fail-closed sin URL; lab solo vía URL simulada o DI test |
| Creep a io/core | AC-6 + semilla |
| Alias `remote_pr_url` rompe callers | Solo lectura adicional; `pr_url` sigue ganando |
| Silencio `.ok()?` permanece | L1 hace el camino feliz inyectado; L2 mejora diagnóstico |

## Entrega Dedalo

| Artefacto | Acción |
|-----------|--------|
| `docs/fixes/aut-297/spec.md` | **Materializado** (este documento) |
| `docs/fixes/aut-297/plan.md` | **No emitido** (sin blueprint de proceso) |
| Veredicto diseño | **ok** — listo para Tekton (Implementación) |
