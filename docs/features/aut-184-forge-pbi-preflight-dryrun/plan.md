---
feature_name: aut-184-forge-pbi-preflight-dryrun
created: "2026-12-06"
process: feature
purpose: Blueprint de ejecución — preflight determinista + dry_run en forge-pbi (AUT-184)
phases:
  - id: ola0-red-oracles-baseline
    status: done
  - id: expose-dor-and-preflight-core
    status: done
  - id: dry-run-contract-and-wire
    status: done
  - id: tests-gates-close
    status: done
branch_name: feat/aut-184-forge-pbi-preflight-dryrun
persist_ref: docs/features/aut-184-forge-pbi-preflight-dryrun
tracker_ref: AUT-184
document_id: PBI-CORE-FORGE-PBI-PREFLIGHT-DRYRUN
related:
  - AUT-180
  - AUT-182
  - AUT-183
execution_id: "ba6fa5b0-ab5a-46ff-8151-d01d9f613d6a"
agent: dedalo
phase: diseno-blueprint
status: done
norm_ref: features-documentation-pattern
---

# Plan — aut-184-forge-pbi-preflight-dryrun (`AUT-184`)

Blueprint alineado a `spec.md` y laudos `L-REUSE`…`L-SCOPE`. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: ola0-red-oracles-baseline
    name: "Ola 0 — baseline hermético y oráculos en rojo"
    status: done
    intent: "Evidencia skill:git-manager; demostrar ausencia de dry_run/preflight en forge_pbi::run y dor privado; capturar fallos esperados AC-1..AC-3 en oracle-red.log antes de genoma productivo."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: expose-dor-and-preflight-core
    name: "Exponer dor + núcleo preflight"
    status: done
    intent: "pub(crate) mod dor; implementar run_forge_preflight (DoR, YAML dup keys, DA-2 sin lookbehind, catálogo Fase 1, efímeros N/N en CA); wire antes de tracker_registration_phase; vacunas unitarias AC-1/AC-2 en rojo→verde."
    delegates_to: ["agent:tekton"]
  - id: dry-run-contract-and-wire
    name: "Contrato dry_run + envelope DTO"
    status: done
    intent: "Bump forge-pbi.md 1.0.3 + input dry_run; lectura bool en run; short-circuit 0 create_issue/ledger/PBI_Forged; DTO ok/errors/warnings/duplicate_matches; AC-3."
    delegates_to: ["agent:tekton"]
  - id: tests-gates-close
    name: "Suite verde + gates + cierre documental"
    status: done
    intent: "AC-1..AC-3 verdes vía sddia-qa run-cargo-test --lib; KA-TOR-01 con invariantes simbólicos; DA-2=0 en artefactos; implementation/execution; Argos validacion; Git skill:git-manager; sin docs/todos/ desde Tekton/Argos."
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline: `mod dor` privado; `run` L662 sin preflight/`dry_run`; contrato v1.0.2; redactar `oracle-red.log` con asserts que hoy fallan. | AC-1..AC-3 (rojo) |
| **T1** | `refine_item/mod.rs` → `pub(crate) mod dor;`; módulo `run_forge_preflight` + errores tipados; enganche en `run` **antes** de `tracker_registration_phase`; tests DoR/YAML/DA-2/catálogo/efímeros con fixtures sintéticos. | AC-1, AC-2 |
| **T2** | `forge-pbi.md` v1.0.3 + `dry_run`; envelope DTO; garantía `create_issue_invoked==false` en dry_run y en fallo preflight escritura; preservar flujo normal si OK. | AC-3 |
| **T3** | Suite `--lib` completa; `sddia-qa run-cargo-test`; paridad `KA-TOR-01` simbólica; `implementation.md` / `execution.md`; Argos `validacion.md`; commits `skill:git-manager`; **no** semillas `docs/todos/`. | AC-4, métrica |

## Oráculos por ola

| Momento | Comando / prueba | Expectativa |
|---------|------------------|-----------|
| Ola 0 (rojo) | Tests nuevos (aún sin impl) o asserts documentados: no existe input `dry_run`; draft incompleto aún llama registro en path sin prior | fallo → `oracle-red.log` |
| Post T1 | `sddia-qa run-cargo-test` filtros `forge_pbi`/`preflight`/`dor` | AC-1/AC-2 verdes; 0 `create_issue` en harness de rechazo |
| Post T2 | dry_run true/false table-driven | AC-3; DTO shape estable |
| Post T3 | Suite + `KA-TOR-01` + DA-2 en docs/código tocado | verdes; `validacion.md` ok |

## Orden y dependencias

```text
T0 → T1 → T2 → T3
```

- `T2` puede solaparse con cierre de tests AC-1 si el DTO ya está esbozado en T1; integrar antes de T3.
- Related **AUT-180/182/183**: contexto blindaje/intake; **no** bloquean forja; no mutar sus fan-outs.
- Esfuerzo S: evitar extracción de `dor` a módulo compartido salvo fallo de compilación.

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager` (sin bypass raw destructivo).
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required` (Tekton/Argos no escriben TODOs).
- No reabrir `L-REUSE`…`L-SCOPE`.
- Oráculo mecánico en rojo en Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- Preflight = **0 tokens LLM**; DA-2 sin lookbehind del crate `regex`.
- Tests con fixtures sintéticos: **prohibido** acoplar AC-2 al recuento vivo de cápsulas del repo.
- Criterios de aceptación del propio PBI usan invariantes simbólicos (`binary_count == crate_count`, …), no `N/N`.
