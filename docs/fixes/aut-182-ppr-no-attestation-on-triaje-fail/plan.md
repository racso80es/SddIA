---
feature_name: aut-182-ppr-no-attestation-on-triaje-fail
created: "2026-12-06"
process: bug-fix
phase: design
branch_name: fix/aut-182-ppr-no-attestation-on-triaje-fail
persist_ref: docs/fixes/aut-182-ppr-no-attestation-on-triaje-fail
document_id: PBI-CORE-PPR-NO-ATTESTATION-ON-TRIAJE-FAIL
tracker_ref: AUT-182
execution_id: "2c2021bf-9cf0-47cd-8533-a54b3f04312c"
phases:
  - id: H1
    name: Gate residual al bool promote (AC-1)
    status: done
  - id: H2
    name: Fail-closed try_write prior phases (AC-1/2)
    status: done
  - id: H3
    name: Vacunas T1–T5 (AC-3)
    status: done
  - id: H4
    name: Higiene cargo / KA-TOR-01 / DA-2
    status: done
---

# Plan — AUT-182

Blueprint Tekton. Orden: **H1 → H2 → H3 → H4** (H3 puede arrancar en rojo con stubs de H1/H2).

## H1 — Gate residual (AC-1)

- En `residual_runner.rs` post-«Veredicto y bloqueo»: capturar `promoted = promote_ppr_verdict_after_veredicto(...)`.
- Invocar `maybe_emit_qa_attestation_before_handoff` **solo si** `promoted`.
- No alterar Imprenta / docs-only / restore worktree.
- Oráculo parcial: T1/T2 (pueden aterrizar en H3).

## H2 — Emisor fail-closed (AC-1, AC-2)

- Hacer `ppr_prior_phases_clear` visible (`pub(crate)`) o helper compartido.
- En `try_write_from_ppr`: si `state.phase_reports` viola clear → `Err` **antes** de `fs::write`.
- Garantizar AC-2: denegación = cero mutación del JSON de atestación.
- Opcional: en `tech_triage`, persistir `tech_checks.runtime_binary_parity=NO_APTO` en `state` antes del `Err`.

## H3 — Vacunas T1–T5 (AC-3)

| Test | Sitio sugerido |
|------|----------------|
| T1 promote false con Triaje failed | `pull_request_review` tests |
| T2 no emit tras promote false + validacion APTO | residual / pull_request_review |
| T3 try_write bloquea con reports failed | `qa_attestation` tests |
| T4 atestación previa otro HEAD intacta | `qa_attestation` tempdir |
| T5 camino feliz no-regresión | tests promote/emit existentes |

Rojo-primero donde el harness lo permita; citar comandos en `execution.md` / `validacion.md`.

## H4 — Higiene (AC-3 cierre)

- `cargo test -p execute-process --lib` (filtros PPR/attestation + suite razonable).
- KA-TOR-01: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`.
- 0 violaciones DA-2 en el diff de la rama.
- Documental de cierre en fases posteriores (`implementation.md`, `execution.md`, `validacion.md`).

## No hacer

- Short-circuit PPR completo (fuera de AC).
- Borrar/reescribir atestaciones ajenas a `rechazado`.
- Escribir `docs/todos/` desde Tekton/Argos.
- Reescribir `_agent_handoff.md` entero.
- Inventar APTO/paridad sin evidencia física.
