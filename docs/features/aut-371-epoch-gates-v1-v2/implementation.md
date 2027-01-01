---

feature_name: aut-371-epoch-gates-v1-v2
process: feature
tracker_ref: AUT-371
branch_name: feat/aut-371-epoch-gates-v1-v2
execution_id: "657be651-7892-4adb-8ad4-a0c6f1f08cf8"
---
# Implementación — AUT-371 (epoch gates V1/V2)

## T0 — Línea base

- Rama `feat/aut-371-epoch-gates-v1-v2` @ `1d1a39f8`.
- P7 walkdir_rs: **106025 / 109000** (colchón 2975).
- `memory-store-status`: aggregate con 4 tablas; sin purga de `memory_atoms` (pausa 2027-01-B).

## T1 — `sw-cycle-persist`

- Nuevo `ops/epoch_gates.rs`: `inspect_gate_epoch`, evaluadores v2, `verify_diff_seal_v2_strict`, errores tipados.
- `finding_covers_check_id` → `pub(crate)` en `check_open_acs.rs`.
- Export en `ops/mod.rs`. Unit tests §7.1 (6 casos) en módulo.

## T2 — Puentes `execute-process`

- `cycle_persist`: `inspect_repo_epoch`, reexports, `verify_diff_seal_epoch_aware`, `RepoGitRevResolver::resolve_merge_base`.
- Cableado en `apto_coherence`, `parental_close_gate`, `done_gate`, `pull_request_review` (`pub verify_diff_digest_ppr_from_inputs`), `qa_attestation` (`pub ppr_verdict_aprobado`).
- Rama `V1ReadOnly` preservada; `V2Strict` fail-closed en `ReadMode::Full`.
- **Sin cambios:** `diff_seal.rs`, `handlers/`, `sddia-core/`, `sddia-io/`, `Cargo.toml` (deuda exclusión `validacion.json` → PBI-4d).

## T3 — Tests

- Integración: `tests/aut371_epoch_gates.rs` (11 casos AC-1..3, F-01..08).
- Regresión `--lib` filtrada (módulos tocados + `aut354_ac3_p7_line_budget`).

## T4/T5 — Oráculos

- Ver `oracle-green.log` (build, sellado, KA-TOR, parity, conteos `rc=0`).

## P7 cierre implementación

- **106240 / 109000** (+215 LOC execute-process walkdir_rs); colchón **2760**.