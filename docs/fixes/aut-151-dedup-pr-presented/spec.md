---
feature_name: aut-151-dedup-pr-presented
created: "2026-12-01"
process: bug-fix
branch_name: fix/aut-151-dedup-pr-presented
persist_ref: docs/fixes/aut-151-dedup-pr-presented
tracker_ref: AUT-151
historia_ref: AUT-131
pbi_ref: PBI-7f07e685
execution_id: "71907f82-e4c9-4519-bf1d-ab804af69851"
---

# Spec — AUT-151 dedupe PullRequest_Presented post-merge

## Hecho cerrado (no reabrir)

`resolve_pull_request_lifecycle` / `github_pr_merged` y la inyección de `merge_already_done` en el router ya existen (resiliencia merge). Este fix **no** reescribe el resolver: solo cambia la decisión post-detección (skip terminal sin subprocess) y cierra el agujero del emisor.

## Síntoma

Tras fusionar PR `#493` (`AUT-146` @ `072df915`), `github-bridge-watcher` emitió un segundo `PullRequest_Presented` (`FJpy6KsyfXcfPuNEJuSq9X6TUyVLWGy7orfSfP1RhbE7`, `origin_agent: "jules"`). El router entró con `merge_already_done: true` y aun así lanzó `pull-request-review` (`PID 2197421`) sobre `main`, ensuciando `validacion.md` y `_agent_handoff.md`.

## Causa raíz

1. **Emisor:** `validate_pr_against_github` solo compara `html_url` + `head.ref`; no rechaza `state != "open"` / `merged` / `merged_at`. `process_pr` / `run_cycle` deduplican solo contra `state.processed_pr_urls` (`.SddIA/.dev/github_bridge_state.json`), sin mirar `PullRequest_Presented` / `PullRequest_Merged` ya en el bus (p. ej. emitidos por `delivery-close-cycle`).
2. **Consumidor:** `pull_request_review_precheck` retorna ok si `lifecycle.merged == true`; el bloque `process_key == "pull-request-review"` inyecta `merge_already_done` y **sigue** en `ports.dispatch_process`. En PPR, solo `handoff_accept_pr` propaga la bandera; `prep_branch` hace fetch/checkout y muta el worktree.

## Corte

### E1 — Emisor (`github-bridge-watcher` + `github_bridge::process_pr`)

1. `validate_pr_against_github`: tras el GET remoto, rechazar si `state != "open"` **o** `merged == true` **o** `merged_at` no nulo. Mantener el chequeo de `html_url`/`head.ref`.
2. `process_pr` (antes de `compose_pre_anchor_event` / publish):
   - no-op si `pr_url` ya está en `processed_pr_urls` (hoy);
   - no-op si el bus ya tiene `PullRequest_Presented` o `PullRequest_Merged` con el mismo `payload.pr_url` (y, si falta URL, misma `payload.branch`);
   - no-op si el registro PR trae señal de merge (`merged` / `state` cerrada) cuando exista (lab/fixture).
3. En skip por bus/merge: **no** emitir ECST; opcionalmente registrar `pr_url` en `processed_pr_urls` para evitar spin de poll. Log corto `[GITHUB-BRIDGE] skip presented …`.
4. Consulta bus vía puerto productivo (`list_pending` / get por familia domain+pending según API host ya usada en `materialize_to_bus`); sin filesystem raw del bus.

### C1 — Consumidor router (`route_domain_core.rs`)

En `dispatch_subscriber_with_ports`, rama `pull-request-review`, **antes** de `try_acquire_ppr_dedupe` / `ports.dispatch_process`:

- Si `lifecycle.merged == true` **o** `github_pr_merged(pr_url)` → return `(sid, "skipped-merged-retroactive", None, 0)`.
- **Prohibido** invocar `dispatch_process` en ese camino.
- `process_dispatch_terminal` ya acepta prefijo `skipped*` → sin cambio de contrato terminal salvo documentar el status.

### C2 — Defensa PPR (`pull_request_review.rs`)

Si `merge_already_done` llega a inputs/state (camino residual / tests):

- `execute_pull_request_review_phase` / `prep_branch`: no-op limpio (`status: executed` o `skipped`, sin `git` fetch/checkout, sin tocar `validacion.md` / `_agent_handoff.md`).
- No sustituye C1; es cinturón.

## Fuera de alcance

- Reescritura de `delivery-close-cycle` / emit DCC.
- Cambiar semántica de `try_acquire_ppr_dedupe` (branch+head).
- AUT-146 CI gate / `accept-pr` post-merge.
- Semillas en `docs/todos/` (solo Cumulo / Kaizen_Alert_Required).

## Criterios de aceptación

| ID | Criterio |
| --- | --- |
| AC1 | Emisor: PR `MERGED` / `merged==true` / `state!=open` → 0 `PullRequest_Presented` nuevos |
| AC2 | Emisor: ya existe `PullRequest_Presented` o `PullRequest_Merged` mismo `pr_url` → 0 re-emisión |
| AC3 | Router: presented con merge detectado → `skipped-merged-retroactive`, exit 0, 0 `dispatch_process` PPR |
| AC4 | PPR residual con `merge_already_done` → 0 mutaciones worktree (`validacion.md`, `_agent_handoff.md`) |
| AC5 | Tests unitarios emisor (`sddia-daemon-runtime` / watcher) + consumidor (`execute-process`) cubren AC1–AC4 |
| AC6 | `cargo test -p sddia-daemon-runtime` y `cargo test -p execute-process` en verde para los casos nuevos |

## Touchpoints

| Archivo | Cambio |
| --- | --- |
| `SddIA/daemons/github-bridge-watcher/src/main.rs` | Filtro merge en `validate_pr_against_github` |
| `SddIA/sddia-daemon-runtime/src/github_bridge.rs` | Dedup bus + skip en `process_pr`; tests |
| `SddIA/engine/execute-process/src/engine/route_domain_core.rs` | Skip terminal pre-dispatch |
| `SddIA/engine/execute-process/src/engine/pull_request_review.rs` | No-op si `merge_already_done` |

## Evidencia locked (incidente)

`072df915`, PID `2197421`, evento `FJpy6KsyfXcfPuNEJuSq9X6TUyVLWGy7orfSfP1RhbE7`, `AUT-146`, `PullRequest_Presented` / `PullRequest_Merged`, líneas citadas en objectives del orquestador.
