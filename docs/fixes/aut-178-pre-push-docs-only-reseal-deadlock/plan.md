---
feature_name: aut-178-pre-push-docs-only-reseal-deadlock
created: "2026-12-05"
process: bug-fix
phase: design
branch_name: fix/aut-178-pre-push-docs-only-reseal-deadlock
persist_ref: docs/fixes/aut-178-pre-push-docs-only-reseal-deadlock
document_id: PBI-CORE-PRE-PUSH-DOCS-ONLY-RESEAL-DEADLOCK
tracker_ref: AUT-178
execution_id: "98ab5508-1911-4c9f-b4fa-11279f0b797b"
phases:
  - id: H1
    name: Gate residual docs-only (AC-1)
    status: pending
  - id: H2
    name: Atomicidad reseal + soft Presented (AC-2b)
    status: pending
  - id: H3
    name: Idempotencia pre_push_gate (AC-2a)
    status: pending
  - id: H4
    name: Vacunas T1–T5 (AC-3)
    status: pending
  - id: H5
    name: Higiene DA-2 / KA-TOR-01 (AC-4)
    status: pending
---

# Plan — AUT-178

Blueprint Tekton. Orden estricto: **H1 → H2 → H3 → H4 → H5** (H3 puede solaparse tras H2 estable; H4 integra aserciones de H1–H3).

## H1 — Gate residual docs-only (AC-1)

- En `residual_runner.rs` (post-fase «Veredicto y bloqueo»): añadir rama `is_docs_only_profile(&inputs_mut)` que marque `validacion_imprenta.skipped` + `reason: qa_profile_docs_only` y **no** llame a `materialize_validacion_after_veredicto`.
- Mantener exención `ppr_verdict_skip_llm` intacta.
- Perfil `full` sin `verdict.json` sigue bloqueando.
- Oráculo parcial: test unitario T1 rojo → verde (puede aterrizar en H4; H1 deja el gancho listo).

## H2 — Atomicidad reseal + soft Presented (AC-2b)

- Extender `ResealOutcome` (o report JSON del CLI) con `SkippedPresentedAbsent` / equivalente.
- Preflight Presented (`presented_event_id_for_branch` ∥ `presented_event_id_from_validacion`) **antes** de `git commit`.
- Ausente → exit 0, sin mutar HEAD (AUT-177).
- Si `Committed` y emit falla → rollback al SHA pre-reseal; exit 2; worktree sin commit fantasma.
- Touch: `diff_seal.rs`, `reseal_diff_validacion.rs`, opcionalmente `actions.rs` (solo si hay helper compartido).

## H3 — Idempotencia `pre_push_gate.sh` (AC-2a)

- En `handle_pre_push_pr_open`: tras atestación hit, si `verify-diff-digest` sobre `$local_sha` es `ok: true` → omitir `reseal-diff-validacion`.
- Conservar reseal cuando digest no OK.
- No alterar caminos `delivery-close-cycle` del `main()` del hook salvo reutilizar helper de digest si ya existe.

## H4 — Vacunas T1–T5 (AC-3)

| Test | Dónde |
|------|--------|
| T1 docs-only sin verdict.json | `execute-process` (residual / PPR) |
| T2 full sin verdict.json (no-regresión) | `ppr_review_verdict` / residual |
| T3 0 fantasmas ante emit/preflight error | `sddia-qa` o `diff_seal` |
| T4 idempotencia digest OK | reseal / Unchanged |
| T5 hermético bare + hook PR OPEN + passive | `SddIA/scripts/qa/` |

Rojo-primero donde el harness lo permita; citar comandos en `execution.md` / `validacion.md`.

## H5 — Higiene (AC-4)

- `cargo test -p execute-process --lib` y `cargo test -p sddia-qa` (filtros de los módulos tocados + suite completa si el peaje lo exige).
- KA-TOR-01 41/41, `stale_count: 0`.
- Diff `origin/main...HEAD`: 0 ficheros `.SddIA/`; DA-2.
- Cierre documental: `implementation.md`, `execution.md`, `validacion.md` (fases posteriores; no en Diseño).

## No hacer

- Inventar `verdict.json` en docs-only.
- Relajar `docs-only` + delta `active`.
- Soft-skip Presented cuando el digest está rojo y el reseal era el peaje pendiente sin atestación.
- Escribir `docs/todos/` desde Tekton/Argos.
- Reescribir `_agent_handoff.md` entero.
