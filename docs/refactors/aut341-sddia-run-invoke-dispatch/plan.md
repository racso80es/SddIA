---
feature_name: aut341-sddia-run-invoke-dispatch
created: "2026-12-25"
process: refactorization
purpose: "Blueprint Motor Ola 1 (4/4) — enrutar sddia-run.sh hacia sddia-invoke (AUT-341)"
phases:
  - id: T0
    status: done
  - id: T1
    status: done
  - id: T2
    status: done
  - id: T3
    status: done
  - id: T4
    status: done
branch_name: refactor/aut341-sddia-run-invoke-dispatch
persist_ref: docs/refactors/aut341-sddia-run-invoke-dispatch
tracker_ref: AUT-341
pbi_ref: AUT-341
document_id: PBI-CORE-MOTOR-OLA1-SDDIA-RUN-ROUTING
refinement_execution_id: "1a8b033b-093a-4c00-8238-9e67a7d6c11c"
agent: dedalo
phase: diseno-refactor
status: blueprint-ready
norm_ref: features-documentation-pattern
related_refs: ["AUT-340", "AUT-339", "KA-TOR-01"]
project_slug: core
execution_id: "44646ba9-19b9-4536-af28-e11e74f70d3c"
---

# Plan — aut341-sddia-run-invoke-dispatch (AUT-341)

Una tarea por bloque. Git via `skill:git-manager`. Oraculos via `sddia-qa` / cargo selectivo.

## Fases

```yaml
phases:
  - id: T0
    name: "Ola 0 — baseline hermetico y oraculos en rojo"
    intent: "Registrar F2, ausencia de .events/orchestration/telemetry/_lab, systemd sddia-*, oracle-red.log con --skill/--nft desconocidos."
    delegates_to: ["agent:tekton", "skill:shell-executor"]
  - id: T1
    name: "T1 — resolucion y despacho sddia-invoke"
    intent: "Anadir _sddia_resolve_invoke y despacho en sddia-run.sh para --skill|--tool|--action|--nft."
    delegates_to: ["agent:tekton"]
  - id: T2
    name: "T2 — retrocompat execute-process --tool|--action"
    intent: "Delegar CLI --tool|--action a sddia_aduana::invoke_capability sin retirar flags ni envelope de action."
    delegates_to: ["agent:tekton"]
  - id: T3
    name: "T3 — tests --lib de paridad wrapper"
    intent: "Ampliar sddia_run_wrapper_tests.rs: resolve invoke, despacho cuatro kinds, --process intacto, retrocompat --tool."
    delegates_to: ["agent:tekton"]
  - id: T4
    name: "T4 — oraculos verdes, sello KA-TOR-01, cierre documental"
    intent: "cargo test --lib tres paquetes, gate-no-env-bypass, build release selectivo, seal release+debug, oracle-green.log, validacion.md."
    delegates_to: ["agent:tekton", "agent:argos"]
```
