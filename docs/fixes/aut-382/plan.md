---
feature_name: aut-382
created: "2027-01-01"
process: bug-fix
phase: design
agent: dedalo
branch_name: fix/aut-382-close-objectives-on-validacion-apto
persist_ref: docs/fixes/aut-382
pbi_ref: AUT-382
tracker_ref: AUT-382
execution_id: "698fbe99-6043-4ead-b7c6-b9c57688bce0"
phases: [L0, L1, L2, L3, L4]
---

# Plan — AUT-382

Orden estricto: **L0 → L1 → L2 → L3 → L4**. Ola 0 captura rojo **antes** de mutar producto. Contrato: `docs/fixes/aut-382/spec.md`.

| Fase | Nombre | Intent | Delegates | Estado |
|------|--------|--------|-----------|--------|
| L0 | Ola 0 oráculo rojo | Añadir tests `aut382_*` que fallen en HEAD; volcar `oracle-red.log`; reejecutar baseline de diseño | tekton | pending |
| L1 | Endurecer close | Guard `global==Apto`; `NoApto` → `Ok(0)` sin mutar; lectura fail-closed de objectives/validacion | tekton | pending |
| L2 | Auto-invoke productores V2 | Tras `write_pair` de validacion en `materialize_agent_slot_epoch_aware` y `write_validacion_v2`, invocar close y propagar `Err` | tekton | pending |
| L3 | Tests `--lib` AC-5 | Cubrir cierre APTO, `NO_APTO`, idempotencia, objectives ausente, V1 no-op; regresión helper existente | tekton | pending |
| L4 | Higiene P7 / KA-TOR-01 | `--lib` verde; P7; recompilar dependientes; `verify-compiled-capsules`; persist `implementation.md` + `execution.md` + `oracle-green.log` | tekton | pending |

## L0 — Ola 0

1. No tocar producto todavía, salvo tests nuevos `aut382_*` en `SWCP` `--lib`.
2. Oráculos rojos mínimos:
   - `aut382_materialize_validacion_v2_apto_closes_matching_criteria`
   - `aut382_write_validacion_v2_apto_closes_matching_criteria`
   - `aut382_close_no_apto_leaves_criteria_open`
   - `aut382_close_idempotent_already_closed_ok_0` (puede estar ya verde por `Ok(0)`; no inventar rojo)
   - `aut382_close_missing_objectives_is_err`
3. Captura: `sddia-qa run-cargo-test --json -- -p sw-cycle-persist --lib aut382` → `docs/fixes/aut-382/oracle-red.log`.
4. Baseline: `verify-process-integrity`; `--lib` sw-cycle-persist (hoy 98/0/1); `aut354_ac3_p7_line_budget`; `verify-compiled-capsules --json`.

## L1 — Helper

Superficie: `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/agent_writers.rs`.

- Leer ambos payloads primero.
- `GlobalVerdictV2::NoApto` → `Ok(0)`.
- Matching id + `CheckOutcome::is_closed` se conserva.
- `closed_count==0` → `Ok(0)` sin `patch_state`.

## L2 — Cableado

- `materialize_agent_slot_epoch_aware` rama `validacion` V2: close después de `write_pair`.
- `write_validacion_v2`: close después de `write_pair`.
- `0` cambios en `write_pair`, cápsula `Write`, `WSS/epoch_intercept.rs`, `ppr_review_verdict.rs`.
- Error de close aborta el productor.

## L3 — Verde

`sddia-qa run-cargo-test --json -- -p sw-cycle-persist --lib` y filtro `aut382`. Anexar `oracle-green.log`. Suite AUT-373: close manual residual debe seguir idempotente.

## L4 — Cierre de ejecución

- P7: 0 `sddia-core/`, 0 B `sddia-io/`, 0 handlers/deps `execute-process`, `aut354_ac3_p7_line_budget`.
- KA-TOR-01: rebuild `sw-cycle-persist`, `execute-process`, `sddia-qa`, `sddia-artifacts`, `sddia-workspace-server` release+debug; `verify-compiled-capsules --json` success.
- `verify-contracts-parity --json` ok.
- Git solo `skill:git-manager`. 0 `docs/todos/**`. No cerrar a mano `objectives.*`.

## Fuera de plan

Reescritura de `objectives.md`; conversión V1; mutación de genoma; push.
