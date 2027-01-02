---
feature_name: aut-383
created: "2027-01-02"
process: bug-fix
phase: design
agent: dedalo
branch_name: fix/aut-383
persist_ref: docs/fixes/aut-383
pbi_ref: AUT-383
tracker_ref: AUT-383
execution_id: "31979b96-f645-4443-bf33-7645b52b119f"
phases: [L0, L1, L2, L3, L4]
---

# Plan — AUT-383

Orden estricto: **L0 → L1 → L2 → L3 → L4**. Ola 0 captura rojo **antes** de mutar producto. Contrato: `docs/fixes/aut-383/spec.md`.

| Fase | Nombre | Intent | Delegates | Estado |
|------|--------|--------|-----------|--------|
| L0 | Ola 0 oráculo rojo | Añadir `execute-process/tests/aut383_ppr_attestation_order.rs` con tests `aut383_*` que fallen en HEAD; volcar `oracle-red.log`; reejecutar baseline de diseño | tekton | pending |
| L1 | Helper pre-handoff | `ensure_ppr_attestation_before_handoff`: promote + `try_write_from_ppr` fail-closed; idempotente si la atestación ya existe | tekton | pending |
| L2 | Cablear residual | Invocar el helper inmediatamente antes de `execute_phase` de Handoff materialización; si `Err`, report blocked sin despachar `accept-pr`; conservar hook post-Veredicto y fallback L1637 | tekton | pending |
| L3 | Tests `execute-process/tests` AC-4 | Camino feliz: verdict + `qa-attestation/1.0` antes del predicado de handoff, incluido resume que saltó Veredicto; camino fail-closed: blocked / coherencia / V2 / `try_write` Err | tekton | pending |
| L4 | Higiene P7 / KA-TOR-01 | Suite `aut383` verde; regresión `--lib` promote/handoff; P7; recompilar `execute-process`; `verify-compiled-capsules`; persist `implementation.md` + `execution.md` + `oracle-green.log` | tekton | pending |
