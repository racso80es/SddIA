---
feature_name: aut-321
created: "2026-12-22"
process: bug-fix
branch_name: fix/aut-321
persist_ref: docs/fixes/aut-321
tracker_ref: AUT-321
execution_id: "4e62a061-29c9-4fe9-878e-9434b51108a1"
agent: tekton
phase: Ejecución
verdict: ok
phases_closed:
  - workspace_init
  - design
  - execution
  - verification
---

# Execution — AUT-321

## Oráculos

### cargo test -p execute-process --lib aut321_resume_blocked
```text
test engine::cli_async::tests::aut321_resume_blocked_gate_allows ... ok
```

### cargo test -p execute-process (suite completa)
```text
1371 passed; 1 failed — execution_id_reentry_refreshes_stale_frontmatter (Broken pipe, AUT-323 race puntual)
```

### RUSTFLAGS=-Dwarnings cargo check -p execute-process --lib
```text
Finished `dev` profile — 0 warnings
```

### Release + seal
```text
CARGO_TARGET_DIR=SddIA/target cargo build --release -p execute-process -p sddia-qa
execute-process --seal-capsules names=[execute-process,sddia-qa] count_ok=2
```

### KA-TOR-01
```text
binary_count: 41 crate_count: 41 stale_count: 0 missing_count: 0 success: true
```

## Veredicto
**ok** — AC-1..AC-4 materializados; `validacion.md` y DCC en fase de proceso.