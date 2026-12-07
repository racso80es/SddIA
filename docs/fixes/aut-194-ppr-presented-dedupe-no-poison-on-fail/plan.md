---
feature_name: aut-194-ppr-presented-dedupe-no-poison-on-fail
created: "2026-12-07"
process: bug-fix
phase: execution
branch_name: fix/aut-194-ppr-presented-dedupe-no-poison-on-fail
persist_ref: docs/fixes/aut-194-ppr-presented-dedupe-no-poison-on-fail
document_id: PBI-CORE-PPR-PRESENTED-DEDUPE-NO-POISON-ON-FAIL
tracker_ref: AUT-194
execution_id: "b756e8dc-0eab-401c-ad08-be0cf4641512"
phases:
  - id: H1
    name: Release condicional sin lápida en fallo (AC-1)
    status: done
  - id: H2
    name: Auto-sanado Local_QA en try_acquire (AC-2)
    status: done
  - id: H3
    name: Vacunas ppr_dedupe T1–T8 (AC-3/4)
    status: done
  - id: H4
    name: Higiene cargo / KA-TOR-01 / DA-2 (AC-4)
    status: done
---

# Plan — AUT-194

Blueprint Tekton. Orden: **H1 → H2 → H3 → H4** (H3 puede arrancar en rojo con stubs de H1/H2).

## H1 — Release condicional (AC-1)

- Extender `release_ppr_dedupe(repo, branch, head, hex, event, status, exit_code)`.
- Persistir `complete` **solo** si `process_dispatch_terminal(status) && exit_code == 0`; siempre `remove_file(lock)`.
- Call site en `dispatch_subscriber_with_ports`: pasar `(status, exit_code)` reales post-`dispatch_process`.
- Actualizar `adu_ca3` / `adu_ca4` para sellar con `"success"`, `0`.
- Oráculo parcial: T1/T2.

## H2 — Acquire + atestación (AC-2)

- Prioridad: lock en vuelo → skip (sin sanar).
- Si `{hex}.json` y `is_local_qa_event` y `!ppr_dedupe_attestation_covers(...)` → `remove_file(proof)` y continuar a `create_new(lock)`.
- Helper: `tree_sha_for_commit` + `validate_attestation_file` + cobertura de perfil (`docs-only` ⊆ `full`; `full` exige `full`).
- Sin mutar escritura en `qa_attestation.rs` / `pre_push_gate.sh` / `git-manager`.

## H3 — Vacunas T1–T8 (AC-3, AC-4)

| Test | Sitio |
|------|--------|
| T1 fallo/bloqueo sin lápida | `route_domain_core` tests `ppr_dedupe` |
| T2 success sella | idem |
| T3 Local_QA sin atestación sana | idem (+ tempdir proofs) |
| T4 atestación caducada | repo git mínimo + JSON issued_at viejo |
| T5 upgrade docs-only→full | attested docs-only + event full |
| T6 dedupe legítimo Local_QA | atestación full vigente → skip |
| T7 lock en vuelo | skip sin borrar lock |
| T8 adu_ca3 / adu_ca4 | existentes adaptados |

Filtro: `sddia-qa run-cargo-test -- -p execute-process --lib ppr_dedupe`.

## H4 — Higiene (AC-4 cierre)

- Suite filtrada verde; ampliar a `--lib` razonable del crate si hace falta.
- KA-TOR-01: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`.
- 0 violaciones DA-2 en el diff de la rama.
- Documental de cierre en fases posteriores (`implementation.md`, `execution.md`, `validacion.md`).
- **Estado Tekton:** ok — `verify-compiled-capsules` en verde; `release` rebuild + resello testigos locales (`write_genome: false`).

## No hacer

- Cambiar `git-manager` / `pre_push_gate.sh` / escritura de atestaciones.
- Escribir `docs/todos/` desde Tekton/Argos.
- Reescribir `_agent_handoff.md` entero.
- Inventar APTO/paridad/KA-TOR sin evidencia física.
