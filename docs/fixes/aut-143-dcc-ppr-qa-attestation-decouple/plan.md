---
feature_name: aut-143-dcc-ppr-qa-attestation-decouple
created: "2026-12-06"
process: bug-fix
phase: design
branch_name: fix/aut-143-dcc-ppr-qa-attestation-decouple
persist_ref: docs/fixes/aut-143-dcc-ppr-qa-attestation-decouple
document_id: PBI-6a4649fa
tracker_ref: AUT-143
execution_id: "a3b89606-2b2e-4231-bdd8-3b8c7642e888"
phases:
  - id: H1
    name: Gate pre-PR sin peaje attestation (AC-1)
    status: done
  - id: H2
    name: Reorden sello → gate en codex + asserts (AC-2/3)
    status: done
  - id: H3
    name: Void atestación post-sello (AC-2)
    status: done
  - id: H4
    name: Vacunas T1–T6 + higiene (AC-3/4)
    status: done
---

# Plan — AUT-143

Blueprint Tekton. Orden: **H1 → H2 → H3 → H4** (H4 puede arrancar en rojo con stubs de H1–H3).

## H1 — Gate sin `qa_attestation_required` (AC-1)

- En `delivery_close.rs` / `capsule_gate_pre_pr_qa`: retirar `validate_attestation_for_branch_head` del camino bloqueante.
- Conservar `worktree_not_closed` + `root_topology_dirty` + lab skip.
- Ajustar helpers/tests que esperan `qa_attestation_required` **desde este Gate** (p. ej. suppress-fracture fixtures): el friction_id permanece en `qa_attestation.rs` para accept-pr.
- Oráculo parcial: T1–T3.

## H2 — Reorden codex (AC-2, AC-3)

- En `delivery-close-cycle.md` `phases`: `sello_diff_validacion` **antes** de `gate_pre_pr_qa`; suite sigue post-sello / pre-publicación.
- Actualizar notas operativas del Gate (ya no exige attestation; peaje diferido a PPR post-Presented / accept-pr / pre-push).
- **No** editar `hash_signature` a mano; dejar recalc a `sddia-qa recalc-process-hash-signatures` (Argos / verificación).
- Test codex: `find("Sello diff validacion") < find("Gate pre-PR QA")` (+ no romper assert evolution→sello).

## H3 — Void post-sello (AC-2)

- Tras commit Ok en `capsule_diff_seal_validacion`, invocar `qa_attestation::remove_attestation_for_branch(repo, branch)`.
- Reportar en entry si se voided; no fallar el sello si no había fichero.
- Prohibido re-emitir / patch `tree_sha` desde DCC.

## H4 — Vacunas + higiene (AC-3, AC-4)

| Test | Sitio sugerido |
|------|----------------|
| T1 Gate sin attestation → executed | `delivery_close` tests |
| T2 worktree dirty | idem |
| T3 root topology | no-regresión KA-ROOT existente |
| T4 sello void attestation | `delivery_close` + proofs tempdir |
| T5 accept-pr sigue fail-closed / hit | `qa_attestation` tests existentes + smoke |
| T6 orden codex | módulo `delivery_close_evolution_before_digest` o gemelo |

Cierre:

- `cargo test -p execute-process --lib` (filtros DCC / qa_attestation / delivery_close).
- KA-TOR-01: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`.
- 0 violaciones DA-2 en el diff de la rama.
- Hash process coherente post-recalc (evidencia en `validacion.md`, no inventar éxito aquí).

## No hacer

- Emisión o re-anclaje de `qa-attestation/1.0` desde DCC.
- Relajar `validate_for_accept_pr*` / issuer / MAN-45.
- Usar `SDDIA_LAB_SKIP_PRE_PR_QA_GATE` como «fix» permanente.
- Escribir `docs/todos/` desde Tekton/Argos.
- Reescribir `_agent_handoff.md` entero.
- Inventar APTO / paridad / hash sin evidencia física.
