---
feature_name: aut-219-event-manager-ephemeral-contract-v21
created: "2026-12-11"
updated: "2026-12-11"
process: feature
purpose: Materialización Tekton — EventManagerPort / eda.event_manager 2.1.0 (AUT-219)
branch_name: feat/aut-219-event-manager-ephemeral-contract-v21
persist_ref: docs/features/aut-219-event-manager-ephemeral-contract-v21
tracker_ref: AUT-219
document_id: PBI-CORE-EVENT-MANAGER-EPHEMERAL-CONTRACT-V21
execution_id: "9824d439-8405-4ecc-9912-ade5688ed0a6"
agent: tekton
phase: Ejecución
status: ok-oracles
norm_ref: features-documentation-pattern
---

# Implementation — aut-219-event-manager-ephemeral-contract-v21 (`AUT-219`)

## Resumen

Forja **completa** de código Rust 2.1.0 y schema Genoma **2.1.0** vía `entity-manager`; oráculos `--lib` y KA-TOR-01 en verde (Cursor Tekton host). Argos/DCC pendientes de reanudación del proceso `feature`.

## Cambios productivos (esta pasada)

| Path | Cambio |
|------|--------|
| `sddia-core/.../contract.rs` | `CONTRACT_VERSION=2.1.0`; `Clock`/`SystemClock`/`ManualClock`/`FileClock`; `SweepPolicy`/`SweepExpiredResult`/`MaintainResult`; `legacy_delivery_key_matches` |
| `sddia-core/.../port.rs` | Ops `sweep_expired` + `maintain` |
| `sddia-core/.../memory_mock.rs` | `with_clock`, envelope temporal, Legacy seed/count, sweep/maintain |
| `sddia-core/.../contract_suite.rs` | `run_event_manager_contract_suite_ephemeral` + 3 bloques ManualClock |
| `sddia-core/.../mod.rs` | Export suite efímera; comentario 2.1.0 |
| `redb_event_adapter/src/lib.rs` | `open_with_clock`, purge Legacy, seed/count, sweep/maintain, SealStored |
| `fs_event_adapter/src/lib.rs` | Paridad 2.1.0 (Clock, Legacy, sweep/maintain `.json.part`, suite efímera) — [Update FS adapter](b5c8f55d-9664-4f0b-9a1d-21e3040d41da) |
| `external_capsule_event_adapter` | `with_file_clock` + sync ManualClock→file; RPC sweep/maintain/seed/count Legacy; e2e efímero — [Redb/FS/External 2.1](b3bb2168-99d3-47cb-9e57-4e6a4cd9f58d) |
| `eda_contract_parity.rs` | 21 ops; sweep/maintain valid+invalid; `Break::Payload` no-objeto — [AUT-219 forge](0f171c8a-6720-455d-981a-2ea5c495b777) |
| `docs/features/.../oracle-red.log` | Ola 0 rojo estático |
| `docs/features/.../entity-manager-seed-2.1.0.json` | Patch RFC6902 listo |

## Cierre técnico (host)

| Ítem | Estado |
|------|--------|
| Schema `eda.event_manager.v1.schema.json` vía `entity-manager` | **ok** (`2.1.0`, UUID conservado) |
| `sddia-qa run-cargo-test --lib` | **ok** (crates locked + `eda_contract`) |
| KA-TOR-01 | **ok** |
| Commits `skill:git-manager` | en curso en rama |

## Fuera de alcance (respetado)

- `dedup_window` (R5)
- Write crudo a `SddIA/library/norms/`
- Semillas `docs/todos/`
- Reescritura íntegra `_agent_handoff.md`
