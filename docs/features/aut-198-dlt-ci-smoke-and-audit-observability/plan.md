---
feature_name: aut-198-dlt-ci-smoke-and-audit-observability
created: "2026-12-08"
process: feature
purpose: Blueprint de ejecución — fail-closed smoke/physical IOTA + audit sello DLT (AUT-198)
phases:
  - id: ola0-red-oracles-baseline
    status: done
  - id: smoke-and-physical-failclosed
    status: done
  - id: audit-dlt-seal-rule
    status: done
  - id: tests-gates-close
    status: done
branch_name: feat/aut-198-dlt-ci-smoke-and-audit-observability
persist_ref: docs/features/aut-198-dlt-ci-smoke-and-audit-observability
tracker_ref: AUT-198
document_id: PBI-CORE-DLT-CI-SMOKE-AND-AUDIT-OBSERVABILITY
related:
  - AUT-197
  - e1-iota-ci
execution_id: "dab93da7-a60d-41cb-a89e-9c658cfb2c9a"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Plan — aut-198-dlt-ci-smoke-and-audit-observability (`AUT-198`)

Blueprint alineado a `spec.md` y laudos `L-SMOKE-FAILCLOSED`…`L-SCOPE-OUT`. Esfuerzo **S**. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: ola0-red-oracles-baseline
    name: "Ola 0 — baseline hermético y oráculos en rojo"
    status: done
    intent: "Evidencia skill:git-manager; demostrar bypass simulate + physical exit 0 + ausencia regla audit; capturar AC-1/AC-2/AC-3 en rojo → oracle-red.log antes de genoma productivo."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: smoke-and-physical-failclosed
    name: "Smoke fail-closed + physical skipped"
    status: done
    intent: "iota_ci_smoke: quitar Ok(success:false) en lab; exigir digest lab-sim-* + get_dlt_seal; workflow eda-iota-physical skipped nativo sin secreto; vacunas AC-1/AC-2."
    delegates_to: ["agent:tekton"]
  - id: audit-dlt-seal-rule
    name: "Regla event-bus-audit get_dlt_seal"
    status: done
    intent: "Anomalía pr_merged_missing_dlt_seal + gracia 1h + cutoff #503..#522; Kaizen_Alert_Required; tests memory_mock/port."
    delegates_to: ["agent:tekton"]
  - id: tests-gates-close
    name: "Suite verde + gates + cierre documental"
    status: done
    intent: "AC-1..AC-3 + métrica vía sddia-qa run-cargo-test --lib; KA-TOR-01; 0 rutas .SddIA/ en origin/main...HEAD; implementation/execution; Argos validacion; Git skill:git-manager; sin docs/todos/ desde Tekton/Argos."
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline: citar `route_event` bypass, `exit 0` physical, audit sin `get_dlt_seal`; redactar `oracle-red.log`; worktree hermético vía `skill:git-manager`. | AC-1…AC-3 (rojo) |
| **T1** | `iota_ci_smoke.rs` según `spec.md` §1; `.github/workflows/sddia-index-qa.yml` según §2; tests/helpers AC-1 (+ review AC-2). | AC-1, AC-2 |
| **T2** | `event-bus-audit` según `spec.md` §3; vacunas cutoff/gracia/Kaizen (`memory_mock` / port). | AC-3 |
| **T3** | Suite `--lib` sddia-qa + event-bus-audit; `KA-TOR-01`; diff sin `.SddIA/`; `implementation.md` / `execution.md`; Argos `validacion.md`; commits `skill:git-manager`; **no** semillas `docs/todos/`. | métrica, DoD |

## Oráculos por ola

| Momento | Comando / prueba | Expectativa |
|---------|------------------|-----------|
| Ola 0 (rojo) | Asserts documentados / test rojo: simulate traga `success:false`; physical omite con verde; audit no marca PR sin sello post-cutoff | fallo → `oracle-red.log` |
| Post T1 | `sddia-qa run-cargo-test` filtros smoke / digest / seal | AC-1 verde; workflow sin `exit 0` de omisión |
| Post T2 | `sddia-qa run-cargo-test` filtro `event-bus-audit` / `pr_merged_missing_dlt_seal` / cutoff | AC-3a–d verdes |
| Post T3 | Suite + `KA-TOR-01` + diff | métrica; `validacion.md` ok |

## Orden y dependencias

```text
T0 → T1 → T2 → T3
```

- **T1 ∥ T2** permitido tras T0 si el worktree lo permite (superficies disjuntas); preferencia serial S para un solo PR limpio.
- Related **AUT-197 / e1-iota-ci**: no bloquean forja; **no** mutar `route_domain_core` ni `DltAnchorPort`.
- Esfuerzo S: cambio localizado; no nuevos crates.

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager` (sin bypass raw destructivo).
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required` (Tekton/Argos no escriben TODOs).
- No reabrir `L-SMOKE-FAILCLOSED`…`L-SCOPE-OUT`.
- Oráculo mecánico en rojo en Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- Cutoff canónico: PRs `#503..=#522` → 0 alertas; solo `pr_number > 522`.
- Gracia default 1h; tests con mínimo 1 minuto.
- 0 falsos verdes smoke/physical; 0 rutas `.SddIA/` en `origin/main...HEAD`.
