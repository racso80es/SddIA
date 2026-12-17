---
feature_name: aut-281
created: "2026-12-17"
process: bug-fix
phase: Ejecución
branch_name: fix/aut-281
persist_ref: docs/fixes/aut-281
tracker_ref: AUT-281
execution_id: "6b4ddc7e-17f8-4d34-a0ae-3d70563344ca"
agent: tekton
verdict: ok
status: forge-complete
phases_closed:
  - id: l1-discovery-inventory
    status: done
  - id: l2-recycle-targets
    status: done
  - id: l3-vaccines-lib
    status: done
  - id: l4-kator-closure
    status: done
---

# Execution — AUT-281

`plan.md` no emitido (spec sin blueprint). Código L1–L2 materializado en worktree `fix/aut-281`; oráculos vía MCP `run_check` / `git_status`.

## Baseline git (`git_status`)

```
 M SddIA/engine/execute-process/src/engine/capsule_paths.rs
 M SddIA/engine/execute-process/src/engine/capsule_seal.rs
 M SddIA/engine/execute-process/src/engine/runtime_recycle.rs
?? docs/audits/AUT-281.md
?? docs/fixes/aut-281/
```

## Oráculos

| Oráculo | Comando | Resultado |
|---------|---------|-----------|
| Baseline | MCP `git_status` | ok — 3 `.rs` modificados + persist_ref |
| AC-4 T1–T4 | `SddIA/target/release/sddia-qa run-cargo-test -p execute-process --lib aut281_` | **verde** — 4 passed; 0 failed |
| `--lib` sin filtro | `… run-cargo-test -p execute-process --lib` | 1266 passed; **2 failed** preexistentes (`t_aut244_…`, `t_auto_1_…` evolution-write; fuera de alcance AUT-281 / superficie `phase_capsules`) |
| AC-5 KA-TOR-01 | `SddIA/target/release/sddia-qa verify-compiled-capsules --json` | **verde** — `binary_count == crate_count == 41`, `stale_count: 0`, `missing_count: 0`, `success: true` |
| `run-cargo-check` | `sddia-qa run-cargo-check` | **NO EJECUTADO** — comando desconocido en aduana `sddia-qa` |

## Criterios

| ID | Estado |
|----|--------|
| AC-1 | done — T1 inventaria orphan sin `.md` y `sw-cycle-persist-capsule` (dir ≠ package) |
| AC-2 | done — T2/T3 expanden consumidores no-LIVE y hoja directa |
| AC-3 | done — T3: restart solo con `SYSTEMD_DAEMON_ORGANS`; recycle usa `write_genome: false` |
| AC-4 | done — T1–T4 verdes (`oracle-green.log`) |
| AC-5 | done — KA-TOR-01 verde post-fix |

## Ola 0

`oracle-red.log` pre-fix: gate `merge_touches_live_organs` + locate legado ciego a `sw-cycle-persist-capsule`; 28 consumidores path no-LIVE fuera del seal post-merge.
