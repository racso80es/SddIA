---
feature_name: aut-381
process: bug-fix
phase: execution
agent: tekton
persist_ref: docs/fixes/aut-381
pbi_ref: AUT-381
execution_id: "cd5623c5-0b37-465b-ba6f-76cb2309fd8e"
branch_name: fix/aut-381
status: executed
verdict: ok
items_applied:
  - t0_ola0_red
  - t1_hydrate_ssot
  - t2_init_rollback
  - t3_verify_rebuild_close
  - t4_via2_diff_seal_swcp
phases_closed:
  - t0_ola0_red
  - t1_hydrate_ssot
  - t2_init_rollback
  - t3_verify_rebuild_close
  - t4_via2_diff_seal_swcp
phases_open: []
---

# Ejecución — AUT-381

## Baseline git (`git_status` vía MCP)

```
 M SddIA/engine/execute-process/src/engine/executor.rs
 M SddIA/engine/execute-process/src/engine/llm_interaction_audit.rs
 M SddIA/engine/execute-process/src/engine/workspace_init.rs
?? docs/fixes/aut-381/
?? docs/audits/AUT-381.md
```

## Oráculos

| Oráculo | Comando / tool | Resultado |
|---------|----------------|-----------|
| Ola 0 rojo | `sddia-qa … --lib aut381` (pre-patch) | Ver `oracle-red.log` (0 tests) |
| aut381 | `sddia-qa run-cargo-test --json -- -p execute-process --lib aut381` | **ok** — 3/3 |
| aut237 | `… --lib aut237` | **ok** — 6/6 |
| P7 | `… --lib aut354_ac3_p7_line_budget` | **ok** |
| workspace_init regresión | `… --lib workspace_init` | **ok** — 44/44 |
| KA-TOR-01 | `verify-compiled-capsules --json` | **ok** — 43/43, `stale_count: 0` |
| Paridad | `verify-contracts-parity` / `verify-tools-index` | **ok** — 19/19, 21/21 |
| Sellado | `--seal-capsules` release+debug | **ok** — 43 nombres F5 |

## AC

| AC | Estado |
|----|--------|
| AC-1 | ok |
| AC-2 | ok |
| AC-3 | ok |

## Laudo Opción C (Vía 2) — sello diff V2

Enmienda en PR `#699`: `BUG #1` (`verify_diff_seal` / ancestro `validated_head_sha`) + `BUG #2` (`verify_diff_seal_v2_strict` / `anchor^{tree}`). Evolución `bae39883-4bab-4fa3-9102-64e30e426f12`. `DEUDA V2 #3` (cierre automático `objectives` post-Argos) **fuera** de este parche.

## Veredicto operativo

**ok** — ver `oracle-green.log` (host IDE + enmienda Vía 2).
