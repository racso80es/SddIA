---
feature_name: man-59-capsule-json-io-v2-defaults
created: "2026-12-01"
process: refactorization
branch_name: refactor/man-59-capsule-json-io-v2-defaults
persist_ref: docs/refactor/man-59-capsule-json-io-v2-defaults
tracker_ref: MAN-59
execution_id: "90309f92-8b45-42f4-bcbf-f5bc046d0275"
---

# Ejecución — MAN-59

| Tarea | Estado |
|-------|--------|
| T0 oracle-red.log | forjada |
| T1 K-PAGE | forjada |
| T2 K-DEF | forjada |
| T3 K-IO | forjada |
| T4 K-SEAL | forjada |
| T5 cierre documental | en curso |

Baselines: `cargo test -p execute-process -p linear-tracker-adapter -p sddia-io` (oráculos MAN-59 verdes); `verify-compiled-capsules` `stale_count: 0` tras witness `execute-process`, `linear-tracker-adapter`.