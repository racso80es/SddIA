---
feature_name: aut-381
process: bug-fix
phase: execution
agent: tekton
cycle_kind: revalidation_via2
persist_ref: docs/fixes/aut-381
pbi_ref: AUT-381
branch_name: fix/aut-381
status: executed
verdict: ok
execution_id: "a9661b94-22d4-492c-96bb-f9b4b50b5640"
items_applied:
  - t0_ola0_revalidation_green
  - t1_hydrate_ssot_revalidated
  - t2_init_rollback_revalidated
  - t3_ac3_p7_capsules_revalidated
  - t4_via2_diff_seal_swcp_revalidated
phases_closed:
  - t0_ola0_revalidation_green
  - t1_hydrate_ssot_revalidated
  - t2_init_rollback_revalidated
  - t3_ac3_p7_capsules_revalidated
  - t4_via2_diff_seal_swcp_revalidated
phases_open: []
product_loc_this_pass: 0
---
# Ejecución — AUT-381 (revalidación Vía 2)

## PBI / tracker

Fichero canal `AUT-381` en repo: **ausente**. SSOT operativa: `docs/fixes/aut-381/spec.md`, semilla revalidación, tracker `.SddIA/state/tracker-outbound/AUT-381.jsonl`.

## Baseline git (MCP `git_status` → git-manager)

Rama esperada: `fix/aut-381`. HEAD de diseño: `135a03be` (`origin/fix/aut-381` en `2b8da24e` — Vía 2 local aún no empujada; Tekton sin push).

Porcelain (esta sesión Tekton):

```
 M docs/audits/AUT-381.md
 M docs/fixes/aut-381/_agent_handoff.md
 M docs/fixes/aut-381/execution.md
 M docs/fixes/aut-381/implementation.md
 M docs/fixes/aut-381/objectives.md
 M docs/fixes/aut-381/spec.md
 M docs/fixes/aut-381/validacion.md
```

Sin `M` en `SddIA/engine/execute-process/src/**` ni en `sw-cycle-persist` en esta reentrada (revalidación sobre código ya commitido).

## Ola 0 (revalidación)

No se inventa rojo nuevo: baseline de diseño verde de partida. Histórico Ola 0 producto permanece en `oracle-red.log`. Evidencia verde ampliada en `oracle-green.log` (append sesión `a9661b94…`).

## Oráculos (MCP `run_check`, `SddIA/target/release/sddia-qa`)

| Oráculo | Invocación | Resultado |
|---------|------------|-----------|
| Integridad proceso | `verify-process-integrity` | **ok** |
| AC-1 + AC-2 | `run-cargo-test --json -- -p execute-process --lib aut381` | **ok** — 3/3 |
| AC-3 AUT-237 | `… --lib aut237` | **ok** — 6/6 |
| Regresión init | `… --lib workspace_init` | **ok** — 44/44 |
| AC-V2-1/2 | `… -p sw-cycle-persist --lib aut381` | **ok** — 4/4 |
| SWCP regresión | `… -p sw-cycle-persist --lib` | **ok** — 98 passed, 1 ignored |
| P7 | `… --lib aut354_ac3_p7_line_budget` | **ok** |
| KA-TOR-01 | `verify-compiled-capsules --json` | **ok** — 43/43, `stale_count: 0`, `missing_count: 0` |
| `sddia-qa` en PATH | `executable: sddia-qa` | **NO EJECUTADO** — `executable not found on PATH`; se usó release bajo `SddIA/target/release/sddia-qa` |

## Criterios

| ID | Estado |
|----|--------|
| AC-1 | ok |
| AC-2 | ok |
| AC-3 | ok |
| AC-V2-1 | ok |
| AC-V2-2 | ok |

## Parche aplicado en esta pasada

**Ninguno** en árbol de producto (`product_loc_this_pass: 0`). Commits de referencia ya materializados: producto `87173ef8` / evolución Vía 2 `e0506c9c` + rehash `135a03be`.

## Veredicto

**ok** — revalidación completa; Argos puede medir AC-V2 sobre sello diff sin regresión en oráculos locked.
