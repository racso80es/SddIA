---
feature_name: man-59-capsule-json-io-v2-defaults
created: "2026-12-01"
process: refactorization
branch_name: refactor/man-59-capsule-json-io-v2-defaults
persist_ref: docs/refactor/man-59-capsule-json-io-v2-defaults
tracker_ref: MAN-59
execution_id: "90309f92-8b45-42f4-bcbf-f5bc046d0275"
---

# Implementación — MAN-59

- `SddIA/engine/execute-process/src/core/defaults.rs`: `apply_deterministic_process_defaults` (K-DEF).
- Call sites pre-validate: `executor`, `delivery_close`, `residual_runner`, `entity_manager`, `capsule_invoke_smoke`.
- `main.rs`: lectura stdin vía `sddia_io::read_capsule_json_from_args` cuando no hay `--inputs*` (K-IO).
- `capsule_seal.rs`: `--seal-capsules` deriva targets desde diff `origin/{base}...HEAD` ∪ status (K-SEAL).
- `linear-tracker-adapter`: `list_issues_first` clamp ≤ 20 (K-PAGE).
- `SddIA/norms/capsule-json-io.md`: secciones orquestador, seal y defaults.
- Tests: `ac2_*`, `ac3_*`, `ac4_*` en crates afectados.