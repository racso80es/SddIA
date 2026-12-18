---
feature_name: aut-294
created: "2026-12-18"
process: bug-fix
phase: Ejecución
branch_name: fix/aut-294
persist_ref: docs/fixes/aut-294
tracker_ref: AUT-294
execution_id: "c85c67be-76c7-4130-8491-a84d52e387f9"
agent: tekton
verdict: ok
phases_closed:
  - L1
  - L2
  - L3
  - L4
---

# Execution — AUT-294

## Oráculo tests

- `CARGO_TARGET_DIR=SddIA/target cargo test -p execute-process --lib tracker_lifecycle_port::tests` → OK (6 passed)
- `cargo test -p linear-tracker-adapter aut294` → OK (3 passed)
- `cargo test -p linear-tracker-adapter aut70_update_mutations` → OK
- Evidencia agregada: `oracle-green.log`

## Criterios de cierre (AC-1…AC-8)

| ID | Estado |
|----|--------|
| AC-1 Inyección `project_id` en invoke | CUMPLIDO |
| AC-2 No sobrescribir `project_id` explícito | CUMPLIDO |
| AC-3 `issue_reduced` / list expone `project_id` | CUMPLIDO |
| AC-4 Mutaciones con mismatch → `LINEAR_PROJECT_MISMATCH` | CUMPLIDO (rutas existentes + puerto) |
| AC-5 `create_issue` eco / mismatch | CUMPLIDO |
| AC-6 `update_issue_project` String! + revalidación | CUMPLIDO |
| AC-7 Paridad refine + stamp | CUMPLIDO (vía L1) |
| AC-8 Tests unitarios | CUMPLIDO |

## Compilación / sellado

- `cargo build --release -p execute-process -p sddia-qa -p linear-tracker-adapter` → OK
- `--seal-capsules` (3 nombres, `write_witness: true`) → `count_ok: 3`
- `sddia-qa verify-compiled-capsules` → 41/41, `stale_count: 0`