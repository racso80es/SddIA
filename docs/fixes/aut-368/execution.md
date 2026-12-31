---
feature_name: aut-368
process: bug-fix
phase: execution
agent: tekton
execution_id: "6efce64e-c991-4c2b-9f34-52bf6bcbb75f"
persist_ref: docs/fixes/aut-368
pbi_ref: AUT-368
as_of: "2026-12-31T14:48:31Z"
verdict: ok
---

# Execution — AUT-368

## Línea base git (`git_status` MCP)

```
 M SddIA/engine/execute-process/src/engine/phase_invocation_stdio.rs
 M SddIA/engine/execute-process/src/engine/workspace.rs
 M SddIA/process/system-deep-audit.md
 M SddIA/process/wave-zero-probe.md
?? SddIA/engine/execute-process/tests/phase_invocation_stdio.rs
?? docs/audits/AUT-368.md
?? docs/fixes/aut-368/
```

Rama `fix/aut-368`: activa (workspace-init completado en ejecución `6efce64e-c991-4c2b-9f34-52bf6bcbb75f`).

## Oráculos

| Oráculo | Comando / tool | Resultado |
|---------|----------------|-----------|
| Git baseline | MCP `git_status` | ok |
| P7 LOC | `aut354_ac3_p7_line_budget` | ok — **108988/109000** (delta neto −10 vs 108998; `[BYPASS_PROVISIONAL_IDE]` walkdir) |
| AUT-368 tests | `sddia-qa run-cargo-test -p execute-process aut368` | ok (6 tests: workspace + integration) |
| Integridad procesos | `sddia-qa verify-process-integrity` | ok |
| Recalc hash | `sddia-qa recalc-process-hash-signatures --write --files wave-zero-probe system-deep-audit` | ok (2 ficheros) |
| Suite `execute-process --lib` | `sddia-qa run-cargo-test -p execute-process --lib` | ok (exit 0) |
| `execute-process verify-process-integrity` CLI directo | Cerbero deny | omitido (no whitelist; cubierto por `sddia-qa verify-process-integrity`) |
| `sddia-qa` en PATH neutro | primer intento | omitido (binario sellado: `SddIA/target/release/sddia-qa`) |

## AC rápida

| AC | Evidencia |
|----|-----------|
| AC-1 | Sin `1970-01-01T00:00:00Z` en procesos objetivo (frontmatter actualizado) |
| AC-2 | `aut368_as_of_utc_idempotent_on_bootstrap` |
| AC-3…AC-6 | `tests/phase_invocation_stdio.rs` |
| AC-7 | `aut354_ac3_p7_line_budget` ok |
| AC-8 | `verify-process-integrity: OK` |
| AC-9 | suite `--lib` exit 0 |

## Veredicto

**ok** — código y contratos de proceso materializados; oráculos gobernados en verde salvo commit git pendiente.
