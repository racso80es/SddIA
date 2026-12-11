---
feature_name: aut-219-event-manager-ephemeral-contract-v21
created: "2026-12-11"
updated: "2026-12-11"
process: feature
purpose: Objetivos estabilizados — EventManagerPort / eda.event_manager 2.1.0 (Clock, sweep_expired, maintain, purge Legacy, paridad)
branch_name: feat/aut-219-event-manager-ephemeral-contract-v21
persist_ref: docs/features/aut-219-event-manager-ephemeral-contract-v21
document_id: PBI-CORE-EVENT-MANAGER-EPHEMERAL-CONTRACT-V21
tracker_ref: AUT-219
capability_id: "eda:event-manager"
contract: "eda.event_manager"
contract_version: "2.1.0"
execution_id: "9824d439-8405-4ecc-9912-ade5688ed0a6"
refinement_execution_id: "dd717527-14f8-4522-96e7-19bf3f2233ee"
refinement: refined
project_slug: core
priority: high
effort_est: M
value_class: CAPACIDAD
type: feature
tracker_column: todo
status: requisitos-estabilizados
mayeuta_verdict: ok
phase: mayeuta-stabilization
norm_ref: features-documentation-pattern
baseline_commit: "6c8276814662b6fc88a4cd888a18fbef411cf9ce"
---

# Objetivos — aut-219-event-manager-ephemeral-contract-v21

## Objetivo

Evolucionar el contrato **`EventManagerPort`** / **`eda.event_manager`** de **2.0.0 → 2.1.0** para gobernar el ciclo de vida efímero del bus: reloj inyectable (`Clock`), purga por TTL (`sweep_expired`), mantenimiento físico (`maintain`), corrección de entregas `ParsedDelivery::Legacy` huérfanas en `purge_event`, y paridad verificada en los 4 adaptadores.

## Alcance

1. **Contrato 2.1.0** — trait + `SddIA/library/norms/capability-contracts/eda.event_manager.v1.schema.json` vía `entity-manager` (clase `capability-contract`, UUIDv4 válido); 21 operaciones; paridad trait ↔ schema.
2. **`Clock`** — `now_unix_s(&self) -> i64`; `SystemClock` / `ManualClock`; `open_with_clock` / `with_clock`; metadatos `ingested_at_unix_s` / `state_changed_at_unix_s` en envoltorio del adaptador.
3. **`sweep_expired(SweepPolicy)`** — TTLs canónicos (defaults: telemetry 3600, dlq 1209600, unsubscribed 300, dlt_seal 2592000; `processed_grace_ttl_s` obligatorio sin default de contrato); `batch_limit` + `has_more`; `purge_orphan_deliveries`.
4. **`maintain`** — Redb `compact`; FS limpia `.json.part`; Mock `shrink_to_fit`; External `supported: bool`.
5. **Fix `purge_event`** — elimina `Record` y `Legacy` sin huérfanas (Redb + FS; paridad mock/external).
6. **Suite** — bloques deterministas con `ManualClock` (cero `sleep`): `ephemeral_purge_leaves_zero_orphan_deliveries`, `sweep_expired_respects_ttls_and_batch_limit`, `maintain_preserves_live_pending_and_dlq`.
7. **R5** — **no** incluir `dedup_window` por `event_id` en el puerto.

## Fuera de alcance

- `dedup_window` / deduplicación por `event_id` en el puerto.
- Reabrir desacople MAN-43 / topología runtime `.events/`.
- Oráculos no-Rust; `--workspace` / bash crudo bajo Cerbero.
- Semillas Kaizen en `docs/todos/` desde Tekton/Argos.

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | `EventManagerPort` y schema `eda.event_manager` en **2.1.0** con paridad exacta (21 operaciones). |
| **AC-2** | `purge_event` elimina `ParsedDelivery::Record` y `ParsedDelivery::Legacy` sin entregas huérfanas. |
| **AC-3** | Los 4 adaptadores aprueban los bloques nuevos de `run_event_manager_contract_suite` bajo `--lib` vía `sddia-qa run-cargo-test`. |
| **AC-4** | Paridad cápsulas **KA-TOR-01** en verde (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`). |

## Invariantes

- Oráculos solo Rust `--lib` / `sddia-qa run-cargo-test` / `cargo -p <crate>`.
- Ningún AC de `verification` depende de `delivery_close`.
- DA-2: 0 rutas absolutas de host; frontera `SddIA/` vs `.SddIA/`.
- Genoma: mutaciones de contrato solo vía `entity-manager`.
- Git solo vía `skill:git-manager`.

## Dependencias

- `depends_on: []`.
- Baseline: `RECON-EVENT-MANAGER-V1.1` @ `6c8276814662b6fc88a4cd888a18fbef411cf9ce` (R3, R5).
- Clarificaciones canónicas: `clarify.md` (laudos L-*).
- Rutas locked: `SddIA/sddia-core/src/ports/event_manager/{port,contract_suite,memory_mock}.rs`, `SddIA/library/norms/capability-contracts/eda.event_manager.v1.schema.json`, adapters `redb_event_adapter`, `fs_event_adapter`, `external_capsule_event_adapter`.

## Ley aplicada

- `features-documentation-pattern` — un `.md` por fase con frontmatter YAML mínimo.
- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- Semillas Kaizen solo `agent:cumulo` / evento `Kaizen_Alert_Required`.
