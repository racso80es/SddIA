---
feature_name: man-60-sw-cycle-persist-architecture
created: "2026-12-02"
process: feature
purpose: Blueprint de ejecución Ola 0 — Core CycleArtifactStorePort + librería/cápsula sw-cycle-persist
phases:
  - ola0-red-oracles-and-hermetic-baseline
  - domain-crate-vos-ports-fakes
  - domain-ops-in-memory-suite
  - core-port-contracts-parity-blindness
  - capsule-json-io-registration
  - phase1-no-client-migration-close
branch_name: feat/man-60-sw-cycle-persist-architecture
persist_ref: docs/features/man-60-sw-cycle-persist-architecture
tracker_ref: MAN-60
document_id: PBI-SW-PERSIST-ARCHITECTURE
execution_id: "e38f81d1-c303-4be6-b2f5-66db39c4b0df"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Plan — man-60-sw-cycle-persist-architecture (`MAN-60`)

Blueprint alineado a `spec.md`. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`. **Fase 1 no migra clientes** (`D-P8`).

## Fases declarativas

```yaml
phases:
  - id: ola0_red_oracles
    name: "Ola 0 — baseline hermético y oráculos en rojo"
    intent: "Registrar baseline limpio y capturar fallo esperado AC-1..AC-6 en oracle-red.log antes de genoma productivo."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: domain_vos_ports
    name: "Crate librería — VOs + puertos DI + fakes"
    intent: "Crear sw-cycle-persist (PersistRef, GitSha40, manifests, ArtifactFsPort, GitRevResolverPort, Fake*) y registrarlo en Cargo.toml."
    delegates_to: ["agent:tekton"]
  - id: domain_ops_suite
    name: "Ops de librería 100 % en memoria"
    intent: "Implementar resolve/read/check/verify/reseal sobre FakeArtifactFs/FakeGitRevResolver; suite < 1 ms/test."
    delegates_to: ["agent:tekton"]
  - id: core_port_contracts
    name: "Core CycleArtifactStorePort + schemas + paridad + ceguera"
    intent: "Puerto paralelo a event_manager; schemas Draft 2020-12; verify-contracts-parity; gate sin literales de dominio."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: capsule_registration
    name: "Cápsula sw-cycle-persist capsule-json-io v2"
    intent: "Binario tools/sw-cycle-persist + .md + index + default-members; ops cerradas delegan en librería."
    delegates_to: ["agent:tekton"]
  - id: phase1_close
    name: "Cierre Fase 1 sin migración de clientes"
    intent: "Confirmar diff sin cableado execute-process/sddia-qa/pre-push; documentation, gates, validacion.md, deuda MAN-30 / PBI migración."
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético (evidencia `skill:git-manager`); stubear tests/oráculos AC-1..AC-6; capturar rojo en `oracle-red.log` **antes** de materializar crate/puerto/cápsula productivos. | AC-1..AC-6 |
| **T1** | Crear `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist`; alta explícita en `members`/`default-members`; implementar `PersistRef`, `GitSha40`, esqueleto manifests + puertos + fakes. | AC-1, AC-2 |
| **T2** | Completar `ValidacionManifest` (seq canónica + mapa legacy), `ObjectivesManifest`, ops `resolve_persist_ref` / `read_validacion` / `check_open_acs` / `verify_diff_seal` / `reseal_validacion`; suite DI en memoria. | AC-3, AC-4 |
| **T3** | Módulo `ports/cycle_artifact_store` en `sddia-core`; DTOs agnósticos; schemas `sddia.cycle.*` + catálogo paridad; gate ceguera literales; `verify-contracts-parity --json` verde. | AC-6 |
| **T4** | Cápsula `SddIA/tools/sw-cycle-persist/` (+ `.md`, fila `tools/index.md`, `default-members`); I/O `sddia-io` v2; tests de envelope/ops cerradas; **sin** cablear clientes existentes. | AC-5, AC-7 |
| **T5** | `implementation.md` / `execution.md`; deuda explícita `MAN-30` + puntero `PBI-SW-PERSIST-CLIENTS-MIGRATION`; Argos `validacion.md` con oráculos AC-1..AC-7; Git solo `skill:git-manager`; cero `docs/todos/` desde Tekton/Argos. | AC-1..AC-7 |

## Oráculos por ola

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 (rojo) | `cargo test -p sw-cycle-persist` (crate aún ausente / tests stub) + `sddia-qa verify-contracts-parity --json` (schemas ciclo ausentes) | fallo documentado → `oracle-red.log` |
| Post T1/T2 | `cargo test -p sw-cycle-persist` | verde; &lt; 1 ms/test en suite DI |
| Post T3 | `sddia-qa verify-contracts-parity --json` + gate literales | `ok: true`; cero hits dominio en Core/contracts |
| Post T4 | `cargo test -p sw-cycle-persist` (bin/contrato) + presencia `tools/sw-cycle-persist.md` / fila índice | verde |
| Cierre | Diff sin migración clientes; `validacion.md` | AC-7 OK |

## Orden y dependencias

```text
T0 → T1 → T2 → T3 ∥ T4 → T5
```

- `T3` (Core) y `T4` (cápsula) pueden paralelizarse tras `T2` (la cápsula depende de la librería; el puerto Core no debe importar la librería).
- `T5` solo tras T3+T4 verdes y checklist AC-7.

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager` (sin bypass raw destructivo).
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- No reabrir `D-P1`..`D-P8`; no migrar clientes en Fase 1; no reescribir histórico `docs/refactor/`.
- Oráculo mecánico en rojo en Ola 0 antes de cambios productivos (`KZ-PRM-01`).
