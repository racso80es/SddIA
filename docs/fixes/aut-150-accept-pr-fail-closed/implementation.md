---
feature_name: aut-150-accept-pr-fail-closed
created: "2026-12-01"
process: bug-fix
branch_name: fix/aut-150-accept-pr-fail-closed
persist_ref: docs/fixes/aut-150-accept-pr-fail-closed
tracker_ref: AUT-150
document_id: PBI-4a02aa58
uuid: 973d5bda-386d-4efa-9bcf-f4ccc0cedb89
execution_id: "ee194fe4-a77a-45ec-adbd-409c482ca75d"
empirical_execution_id: "66bdbbfb-5639-4ce4-be1c-31c86230da55"
---

# Implementation — AUT-150 accept-pr fail-closed

## Cambios

| Pieza | Acción |
|-------|--------|
| `SddIA/engine/execute-process/src/engine/residual_runner.rs` | L1: helpers `accept_pr_should_short_circuit`, `materialize_skipped_tail`, `accept_pr_apply_hard_fail_short_circuit`; `run_generic` corta el bucle ante hard-fail de `accept-pr` y materializa F restantes como `skipped` / `prior_phase_failed`. |
| `SddIA/engine/execute-process/src/engine/accept_pr.rs` | L2: guarda `qa_attestation_execution_id` en «Fusión Soberana» antes de `diff_seal`/CI/merge (`qa_attestation_gate_missing`); `merge_already_done` omite guarda. |
| `SddIA/library/codexes/codex-software-engineering/process/accept-pr.md` | L3: doc fail-closed AUT-150; versión `2.2.0`; índice sincronizado. |
| Tests | `aut150_should_short_circuit_*`, `aut150_accept_pr_phase1_fail_skips_tail_*`, `aut150_fusion_requires_qa_attestation_execution_id`. |

## Semántica

- Hard-fail = `status ∈ {failed, blocked}` **sin** `fail_soft: true`.
- Alcance del cortocircuito: `process_name == "accept-pr"` (no se generalizó a todo residual).
- Fail-soft post-merge (AUT-53/146) no dispara el cortocircuito pre-merge.
- Hash de proceso (`sha256_phases_integrity`) sin cambio: mutación documental de cuerpo + versión; fases YAML intactas.

## Criterios

| ID | Estado implementación |
|----|------------------------|
| AUT150-CA1 | Cubierto por L1 en `run_generic` |
| AUT150-CA2 | Tail skipped + 0 invoke F2–F4 (test runner helper) |
| AUT150-CA3 | Guarda L2 + test |
| AUT150-CA4 | Tests `aut150_*` |
| AUT150-CA5 | `accept-pr.md` v2.2.0 + `entity-manager` hash_refresh (idempotente en phases-hash) |
| AUT150-CA6 | Agregador terminal sin blanqueo (`success: false`) |
| AUT150-CA7 | fail_soft no corta; path feliz intacto |
