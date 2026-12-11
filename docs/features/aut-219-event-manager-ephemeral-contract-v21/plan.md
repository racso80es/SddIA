---
feature_name: aut-219-event-manager-ephemeral-contract-v21
created: "2026-12-11"
updated: "2026-12-11"
process: feature
purpose: Blueprint de ejecución — EventManagerPort / eda.event_manager 2.1.0 (AUT-219)
phases:
  - id: ola0-red-oracles-baseline
    status: completed
  - id: genome-contract-2-1-0
    status: completed
  - id: clock-envelope-and-purge-legacy
    status: completed
  - id: sweep-maintain-ops
    status: completed
  - id: suite-parity-gates-close
    status: completed
branch_name: feat/aut-219-event-manager-ephemeral-contract-v21
persist_ref: docs/features/aut-219-event-manager-ephemeral-contract-v21
tracker_ref: AUT-219
document_id: PBI-CORE-EVENT-MANAGER-EPHEMERAL-CONTRACT-V21
capability_id: "eda:event-manager"
contract: "eda.event_manager"
contract_version: "2.1.0"
execution_id: "9824d439-8405-4ecc-9912-ade5688ed0a6"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
target_executor: tekton
norm_ref: features-documentation-pattern
project_slug: core
---

# Plan — aut-219-event-manager-ephemeral-contract-v21 (`AUT-219`)

Blueprint alineado a `spec.md` y laudos `L-VERSION`…`L-TRACKER`. Esfuerzo **M**. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md` usando los **mismos** `phases[].id` (alineación 1:1 con `execution.md:phases_closed`).

## Fases declarativas

```yaml
phases:
  - id: ola0-red-oracles-baseline
    name: "Ola 0 — baseline hermético y oráculos en rojo"
    status: pending
    intent: "Evidencia skill:git-manager; demostrar schema/trait 2.0.0 (19 ops), purge omite Legacy, suite sin bloques efímeros; capturar AC-1…AC-3 en rojo antes de mutación Genoma."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: genome-contract-2-1-0
    name: "Genoma — contrato eda.event_manager 2.1.0"
    status: pending
    intent: "entity-manager (capability-contract, UUID c69b2839-…): x-sddia.version 2.1.0, ops sweep_expired+maintain, SweepPolicy defaults; CONTRACT_VERSION 2.1.0; paridad trait↔schema."
    delegates_to: ["agent:tekton"]
  - id: clock-envelope-and-purge-legacy
    name: "Clock + envoltorio temporal + fix purge Legacy"
    status: pending
    intent: "Trait Clock/SystemClock/ManualClock; open_with_clock/with_clock; ingested_at/state_changed; purge_event elimina Record+Legacy en Redb/FS/mock/external."
    delegates_to: ["agent:tekton"]
  - id: sweep-maintain-ops
    name: "Ops sweep_expired y maintain en 4 adaptadores"
    status: pending
    intent: "Implementar op 20/21 con semántica L-SWEEP/L-MAINTAIN; paridad Redb compact, FS .json.part, Mock shrink_to_fit, External supported."
    delegates_to: ["agent:tekton"]
  - id: suite-parity-gates-close
    name: "Suite determinista + KA-TOR-01 + cierre"
    status: pending
    intent: "3 bloques ManualClock (cero sleep); sddia-qa run-cargo-test --lib en crates locked; KA-TOR-01 verde; implementation/execution; Argos validacion; Git skill:git-manager; sin docs/todos/ desde Tekton/Argos."
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Tarea | Fase `id` | Alcance | ACs |
|-------|-----------|---------|-----|
| **T0** | `ola0-red-oracles-baseline` | Baseline: citar puerto/schema 2.0.0, `purge_event` Legacy-omit, suite sin efímeros; `oracle-red.log` opcional; worktree vía `skill:git-manager`. | AC-1…AC-3 (rojo) |
| **T1** | `genome-contract-2-1-0` | Schema + `contract.rs`/`port.rs` tipos y firmas 2.1.0 vía entity-manager; handshake/manifiestos. | AC-1 |
| **T2** | `clock-envelope-and-purge-legacy` | Clock + metadatos envoltorio; fix purge Legacy en 4 adapters. | AC-2 |
| **T3** | `sweep-maintain-ops` | `sweep_expired` / `maintain` en Redb, FS, Mock, External(+dummy). | AC-3 (impl) |
| **T4** | `suite-parity-gates-close` | Bloques suite; `--lib` QA; KA-TOR-01; docs forja; Argos; commits `skill:git-manager`. | AC-3, AC-4, DoD |

## Oráculos por ola

| Momento | Comando / prueba | Expectativa |
|---------|------------------|-----------|
| Ola 0 (rojo) | Documentar / test rojo: versión `2.0.0`, 19 ops; purge deja Legacy; ausencia de los 3 bloques | fallo → evidencia en persist_ref |
| Post T1 | `sddia-qa run-cargo-test` `--lib` filtros paridad / `CONTRACT_VERSION` (`-p sddia-core` y crate de paridad si aplica) | AC-1 parcial/verde tipos |
| Post T2 | Filtro `ephemeral_purge_leaves_zero_orphan_deliveries` (puede ir rojo hasta T4 si el bloque aún no existe; entonces assert manual adapter-level bajo `--lib`) | camino a AC-2 |
| Post T3 | Compilación `cargo -p <crate>` de adapters + mock; smoke unitario sweep/maintain si existe | ops linkables |
| Post T4 | `sddia-qa run-cargo-test` `--lib` en `sddia-core` + crates `redb_event_adapter` / `fs_event_adapter` / `external_capsule_event_adapter` (nombres Cargo canónicos del workspace); **KA-TOR-01** | AC-2, AC-3, AC-4 verdes |

**Prescripción:** exclusivamente tests Rust `--lib` vía `sddia-qa run-cargo-test` y `cargo -p <crate>` explícito. **Prohibido** `--workspace`, `--test` suelto o bash crudo bajo Cerbero/MCP.

## Orden y dependencias

```text
T0 → T1 → T2 → T3 → T4
```

- T2 puede empezar tipos Clock en paralelo documental con T1 solo si el trait ya declara stubs; preferencia **serial** para un solo PR limpio.
- `depends_on: []` a nivel PBI; baseline `RECON-EVENT-MANAGER-V1.1` es solo referencia.
- **Anti-deadlock:** ningún AC de `verification` (Argos en T4 / fase verification) depende de artefactos de `delivery_close`.

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager` (sin bypass raw destructivo).
- Mutaciones Genoma solo vía `entity-manager` (clase `capability-contract`).
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- DA-2: 0 rutas absolutas de host; no filtrar `.SddIA/` en el diff de código productivo.
- R5 cerrado: **no** `dedup_window` en el puerto.
- Cero `sleep` en bloques de suite efímera (`ManualClock`).
- No reescribir `_agent_handoff.md` entero.

## Criterios de salida del blueprint

- AC-1…AC-4 según `spec.md` §11 / `objectives.md`.
- `phases[].id` idénticos a los que Tekton cerrará en `execution.md:phases_closed`.
- Laudos L-* respetados; handoff a Tekton sin reabrir clarificación.
