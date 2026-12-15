---

feature_name: friction-taxonomy-validacion-manifest-bullets
created: "2026-12-15"
updated: "2026-12-15"
process: feature
purpose: "Blueprint de ejecución — tipificar ValidacionManifest: y bullet Desbloqueo Shell (AUT-253)"
phases:
  - id: ola0-red-oracles
    status: closed
  - id: map-friction-matchers
    status: closed
  - id: lib-tests-aut253
    status: closed
  - id: seal-verify-close
    status: closed
branch_name: feat/friction-taxonomy-validacion-manifest-bullets
persist_ref: docs/features/friction-taxonomy-validacion-manifest-bullets
document_id: PBI-CORE-FRICTION-TAXONOMY-VALIDACION-MANIFEST-BULLETS
tracker_ref: AUT-253
related:
  - AUT-245
  - AUT-249
  - AUT-227
  - AUT-225
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
execution_id: "9d712939-9521-46a5-a5f7-7643b0a03195"
---
# Plan — friction-taxonomy-validacion-manifest-bullets (`AUT-253`)

Blueprint alineado a `spec.md` y laudos `L-CORPUS`..`L-SCOPE-OUT`. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`.

**RBAC ejecutor (Tekton):** `ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations`, `chaos-engineering`, `tracker-operations`. Cápsulas del blueprint cruzan OK: `skill:filesystem-manager` (`filesystem-ops`), `skill:git-manager` (`source-control`), `skill:shell-executor` (`system-operations`), `action:execute-process` (`ecosystem-evolution`). Argos aporta `quality-assurance` en verificación/cierre.

## Fases declarativas

```yaml
phases:
  - id: ola0_red_oracles
    name: "Ola 0 — oráculos en rojo + baseline hermético"
    status: closed
    intent: "Baseline hermético (evidencia skill:git-manager); stub/registro del test aut253_* y captura en rojo de AC-VM/AC-BULLET (literales aún Unclassified) en oracle-red.log antes de mutar map_friction_code; baseline --lib AUT-225/227/245 vía Cerbero/shell-executor."
    delegates_to: ["agent:tekton", "skill:git-manager", "skill:shell-executor"]
  - id: map_friction_matchers
    name: "Matchers map_friction_code (VM + Desbloqueo Shell)"
    status: closed
    intent: "Insertar starts_with(ValidacionManifest:)→YamlFrontmatterInvalid y (- Desbloqueo: ∧ Shell)∨Shell Rejected→HeadlessShellDenied según spec §1; sin tocar extract_raw_codes ni enum/schema."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: lib_tests_aut253
    name: "Test --lib AUT-253 + no-regresión"
    status: closed
    intent: "Materializar aut253_validacion_manifest_and_bullet_shell; verde AC-VM/AC-BULLET/AC-NONREG/AC-LIB vía sddia-qa run-cargo-test (Cerbero)."
    delegates_to: ["agent:tekton", "skill:filesystem-manager", "skill:shell-executor"]
  - id: seal_verify_close
    name: "Sellado KA-TOR-01 + cierre documental"
    status: closed
    intent: "Rebuild -p stale + seal; AC-KA-TOR-01 verde; implementation/execution; Argos validacion.md; Git skill:git-manager; delivery-close-cycle vía action:execute-process; cero docs/todos/ desde Tekton/Argos."
    delegates_to: ["agent:tekton", "agent:argos", "skill:shell-executor", "skill:git-manager", "action:execute-process"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético (status porcelain vía evidencia `skill:git-manager`); escribir test `aut253_*` con aserciones esperadas; capturar fallo/Unclassified actual de los 2 literales en `oracle-red.log`; no mutar productivo. | AC-VM, AC-BULLET (rojo documentado) |
| **T1** | `execution_telemetry_contracts.rs`: matchers `ValidacionManifest:` + `- Desbloqueo:`∧`Shell` (extiende ramal Shell); **no** tocar `execution_telemetry_build.rs` / schema / `validacion_manifest.rs`. | AC-VM, AC-BULLET |
| **T2** | Completar/ajustar `aut253_validacion_manifest_and_bullet_shell` + re-correr `aut225_*` / `aut227_*` / `aut245_three_unclassified_rollup_buckets` + `custom_noise`. | AC-VM, AC-BULLET, AC-NONREG, AC-LIB |
| **T3** | Rebuild crates stale `-p` + `--seal-capsules` / verify-compiled-capsules; evidencia KA-TOR-01; `implementation.md` / `execution.md`; Argos `validacion.md`; `delivery-close-cycle`; Git solo `skill:git-manager`. | AC-KA-TOR-01, all |

## Oráculos por ola

| Momento | Comando / prueba | Expectativa |
|---------|------------------|-------------|
| Ola 0 (rojo) | `sddia-qa run-cargo-test` — `sddia-io` filtro `aut253_validacion_manifest_and_bullet_shell` (o aserción manual equivalente documentada) | Fallo: literales → `Unclassified` → `oracle-red.log` |
| Post T1/T2 | Mismo oráculo + suites AUT-225/227/245 | Verde AC-VM/BULLET/NONREG/LIB |
| Post T3 | verify-compiled-capsules / sellado | `success: true`, contadores KA-TOR-01 en verde |

## Orden y dependencias

```text
T0 → T1 → T2 → T3
```

- T1 y cuerpo del test pueden cohabitar el mismo commit si T0 ya selló el rojo; preferible T0 commit documental/`oracle-red.log`, luego T1+T2 código+test, luego T3 sellado/cierre.
- L-EXTRACT cerrado: no abrir `execution_telemetry_build.rs` salvo demostración Ola 0 de pérdida de literal.
- No reabrir taxonomía genérica ni seeds KM.

## Invariantes de ejecución

- Materialización de código vía cápsulas autorizadas / Cerbero; Git exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- Oráculo mecánico en rojo en Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- Verdad objetiva: sin evidencia de test/sellado → check NO_APTO; no inventar éxito.
- Cascada documental: `implementation.md` / `execution.md` / `validacion.md` en el mismo PR (`features-documentation-pattern`).
