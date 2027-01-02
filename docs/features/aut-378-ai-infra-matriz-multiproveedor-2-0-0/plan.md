---
feature_name: aut-378-ai-infra-matriz-multiproveedor-2-0-0
created: "2027-01-02"
updated: "2027-01-02"
process: feature
purpose: Blueprint de ejecución — matriz multi-proveedor 2.0.0, puente antigravity headless y purga de fallbacks cursor (AUT-378)
branch_name: feat/aut-378-ai-infra-matriz-multiproveedor-2-0-0
persist_ref: docs/features/aut-378-ai-infra-matriz-multiproveedor-2-0-0
pbi_ref: AUT-378
tracker_ref: AUT-378
execution_id: "fbc1a690-1f20-4d88-a0e9-3f7168cc7e74"
refinement_execution_id: "0fe9ffce-555a-4a70-b761-20e7b7443518"
norm_ref: features-documentation-pattern
agent: dedalo
agent_planificador: dedalo
target_executor: tekton
phase: diseno-blueprint
status: blueprint-ready
dedalo_verdict: ok
rbac_ok: true
effort_est: M
value_class: INFRA
phases: [T0, T1, T2, T3, T4]
depends_on: []
---

# Plan — aut-378-ai-infra-matriz-multiproveedor-2-0-0 (`AUT-378`)

Blueprint alineado a `spec.md` (decisiones D-*) y laudos `L-*` de `clarify.md`. Esfuerzo **M**. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Tabla de tareas

| Fase | Nombre | Intent | Delegates | Estado |
|------|--------|--------|-----------|--------|
| T0 | Ola 0 oraculos en rojo | oracle-red.log con resolver ausente, factory v1, fallbacks cursor, example 1.0.0, CLI sin effort | agent:tekton, skill:filesystem-manager, skill:shell-executor | pending |
| T1 | Resolver puro en sddia-aduana | llm_runtime_resolver + vacunas aut378_* de AC-1 | agent:tekton, skill:filesystem-manager | pending |
| T2 | Cableado execute-process y effort | factory, effort CLI, hop de cuota, L-SWITCH, vacunas de cableado | agent:tekton, skill:filesystem-manager | pending |
| T3 | Purga cursor, example 2.0.0 y saneado | unconfigured, L93, L22, example 2.0.0, script intacto | agent:tekton, skill:filesystem-manager | pending |
| T4 | Rebuild, sellado KA-TOR-01 y bitacora | clippy, build, seal, verify-compiled-capsules, regresion, P7, implementation.md/execution.md | agent:tekton, skill:shell-executor, skill:git-manager, action:execute-process | pending |

## Viabilidad RBAC

Cápsulas: `skill:filesystem-manager` / MCP `sddia-workspace-server` (`filesystem-ops`); `skill:git-manager` (`source-control`, única vía Git, **L-GIT**); `skill:shell-executor` (`system-operations`, cargo / sddia-qa en host autorizado); `action:execute-process` `--seal-capsules` post-forja (**L-CAPSULE**).

**Prohibido:** diff en `sddia-core/`, `sddia-io/`, `execute-process/Cargo.toml`, `kalma2-agent-runtime-cursor.py`; ampliar `ThinkingProfile`; auto-failover silencioso; crates/deps nuevas; TODOs bajo `docs/todos/`; `--workspace` como cierre por defecto; rutas absolutas de host en JSON; reescribir `_agent_handoff.md`.

## Fases declarativas

```yaml
phases:
  - id: T0
    name: "Ola 0 — oráculos en rojo"
    intent: "Capturar oracle-red.log: resolver ausente en sddia-aduana; factory solo active_provider; fallbacks cursor; example 1.0.0; execute_cli_subcommand sin effort."
    delegates_to: ["agent:tekton", "skill:filesystem-manager", "skill:shell-executor"]
  - id: T1
    name: "Resolver puro en sddia-aduana"
    intent: "Crear llm_runtime_resolver.rs, pub mod y pub use; vacunas aut378_* de precedencia, v1, schema, deep_audit, effort y cuota."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: T2
    name: "Cableado execute-process y effort"
    intent: "Factory consume el resolver; effort en payload/CLI; fallback de cuota de un salto; L-SWITCH; vacunas aut378_ de cableado."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: T3
    name: "Purga cursor, example 2.0.0 y saneado"
    intent: "Neutro unconfigured en las 6 superficies; L93 y L22; example.json 2.0.0 genérico; script cursor intacto."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: T4
    name: "Rebuild, sellado KA-TOR-01 y bitácora"
    intent: "clippy -Dwarnings, build debug+release, seal, verify-compiled-capsules, regresión, P7, implementation.md/execution.md."
    delegates_to: ["agent:tekton", "skill:shell-executor", "skill:git-manager", "action:execute-process"]
```

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético (`KZ-PRM-03`). `oracle-red.log` bajo `persist_ref` con extractos HEAD: `sddia-aduana/src/engine/mod.rs` sin `llm_runtime_resolver`; `AgentRuntimeDiFactory::resolve` L2108–L2120; fallbacks L878/L2273/L2283/L2314; `llm_interaction_audit.rs` L414; example `1.0.0`; `execute_cli_subcommand` L1576–L1632 sin `effort`. Si `sddia-qa` no es invocable, dejarlo escrito; las lecturas MCP bastan como rojo documental. | AC-1..AC-4 (rojo) |
| **T1** | spec §2.1–§2.4 y §4.1. Vacunas §6.1 lado `sddia-aduana`. `0` I/O en el resolver. | AC-1 |
| **T2** | spec §2.5, §2.7, §4.2. Vacunas §6.1 lado `execute-process`. Regresión `aut362_*`, `no_auto_failover_*`, `switch_llm_provider_*`. | AC-1, AC-2 |
| **T3** | spec §2.6 y example §2.2. Diff nulo en `kalma2-agent-runtime-cursor.py`. | AC-3, AC-4 |
| **T4** | Secuencia spec §7. `verify-compiled-capsules` guiado por salida. `implementation.md` / `execution.md`. Git solo git-manager. Cero `docs/todos/`. | AC-1..AC-4 |

## Orden

```text
T0 → T1 → T2 → T3 → T4
```

T0 es puerta. T1 antes de T2 (el cableado depende del `pub use`). T3 puede solaparse con T2 en ficheros distintos, pero el verde de AC-3/AC-4 cuenta tras T3. T4 cierra.

## Oráculos por ola

| Momento | Comando / prueba | Expectativa |
|---------|------------------|-------------|
| Ola 0 | `fs_read` fuentes + example + audit | rojo → `oracle-red.log` |
| Post T1 | `sddia-qa run-cargo-test --json -- -p sddia-aduana --lib aut378_` | verde |
| Post T2 | `-p execute-process --lib aut378_` + regresión aut362 / no_auto_failover / switch | verde |
| Post T3 | example `2.0.0`; 0 default `cursor` en superficies D1; script py intacto | verde |
| Post T4 | clippy `-D warnings`; build debug+release; seal; `verify-compiled-capsules --json` | `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |
| Post T4 | `aut354_ac3_p7_line_budget` | `<= 109000` |
| Post T4 | Barrera P7 | `0` cambios `sddia-core/`; `0 B` `sddia-io/` |

## Invariantes de ejecución

- Materialización del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: solo `agent:cumulo` o `Kaizen_Alert_Required`.
- No reabrir `L-MISSION`…`L-STOP` ni el laudo `1A–5A`.
- Oráculo en rojo antes de cambios productivos (`KZ-PRM-01`).
- `ThinkingProfile` cerrado; `deep_audit` es slot.
- Default cuota `fail_closed`; fallback solo explícito, un salto.
- Headless antigravity solo con `providers.antigravity.command`.
- v1 sin `schema_version` = solo `active_provider`.
- `file_name.len() <= 128` B en tests que escriben ficheros.
- Verdad objetiva: sin corrida autorizada → no inventar APTO.

## Riesgos y mitigaciones

Ver `spec.md` §9. Adicional de planificación: si `sddia-qa run-cargo-test` no es invocable desde el canal autorizado, Tekton lo declara en `execution.md` y no marca AC verdes. El recuento P7 vivo se mide en T0/T4; Dedalo no lo inventó en diseño.

## Veredicto Dedalo

`dedalo_verdict: ok` — plan listo para instanciación Tekton.
