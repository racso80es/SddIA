---
feature_name: aut-168-fix-preexisting-main-tests
created: "2026-12-04"
process: bug-fix
branch_name: fix/aut-168-fix-preexisting-main-tests
persist_ref: /home/racso/Proyectos/SddIA/docs/fixes/aut-168-fix-preexisting-main-tests
execution_id: "fc150a90-bed3-4a74-8891-aa20299e3a22"
---

# Objetivos — aut-168-fix-preexisting-main-tests

## Misión

```yaml document_id: PBI-CORE-FIX-PREEXISTING-MAIN-TESTS title: '[FIX] Tests rojos preexistentes en main: ac7 E2E sin teardown RAII, split_md vs capability-taxonomy y verify_capability_contracts 17≠18' format: markdown version: 1.0.0 created: 2026-12-03 related: - SddIA/engine/execute-process/src/engine/linear_direct_cycle_e2e.rs - SddIA/engine/execute-process/src/forges/common.rs - SddIA/library/

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
