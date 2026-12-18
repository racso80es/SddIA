---
feature_name: event-cursor-subscription-filter-c
created: "2026-12-18"
updated: "2026-12-18"
process: feature
purpose: Blueprint de ejecución — Canal 2 suscripción cursor u64 + Filtro C (AUT-291)
phases:
  - id: ola0_red_oracles_aut291
    status: done
  - id: core_subscribe_contract_mock_suite
    status: done
  - id: redb_seq_subscribe
    status: done
  - id: cli_subscribe_query_fix_f5
    status: done
  - id: vaccines_gates_kator_doc
    status: done
branch_name: feat/event-cursor-subscription-filter-c
persist_ref: docs/features/event-cursor-subscription-filter-c
pbi_ref: AUT-291
tracker_ref: AUT-291
document_id: AUT-291
capability_id: "eda:event-manager"
contract: "eda.event_manager"
contract_version: "2.1.0"
related:
  - AUT-219
  - AUT-290
execution_id: "a1072529-0ace-486b-b526-67431c859753"
refine_execution_id: "86b738e2-3a88-4285-b015-379104195237"
baseline_sha: "94187200"
effort_est: M
value_class: CAPACIDAD
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
project_slug: core
dedalo_verdict: ok
laudo: canal2-cursor-monotonic-filtro-c
---

# Plan — event-cursor-subscription-filter-c (`AUT-291`)

Blueprint alineado a `spec.md` y laudos `L-CANAL-2`…`L-MCP`. Esfuerzo **M**. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: ola0_red_oracles_aut291
    name: "Ola 0 — oráculos en rojo + baseline hermético"
    status: done
    intent: "Evidencia skill:git-manager (status); demostrar ausencia de subscribe_events / --subscribe-events / filtros aut291_|subscribe_; capturar oracle-red.log antes de genoma productivo (KZ-PRM-01 / KZ-PRM-03)."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: core_subscribe_contract_mock_suite
    name: "Core — DTOs + default method + mock + suite"
    status: done
    intent: "SubscribeEventsRequest/Result; EventManagerPort::subscribe_events default; helpers Filtro C + page_by_seq; seq en InMemoryEventManagerMock; bloques contract_suite (orden, defecto 2+3, level 1, caught-up, limit/has_more, cursor futuro). Permanecer en 2.1.0 sin tocar enum schema."
    delegates_to: ["agent:tekton"]
  - id: redb_seq_subscribe
    name: "Redb — secuencia ACID + subscribe"
    status: done
    intent: "En sddia-infrastructure-redb-event: META subscription_seq en publish_ecst; override subscribe_events; paridad suite ephemeral; pin redb =\"=2.6.4\"; 0 redb::* fuera del crate."
    delegates_to: ["agent:tekton"]
  - id: cli_subscribe_query_fix_f5
    name: "CLI --subscribe-events + fix --query-events + F5"
    status: done
    intent: "event_store_query: flag --subscribe-events (cursor/levels/limit/family); dejar de descartar _family en --query-events vía list_events; JSON DA-2; proyectar cli_flags + io_contracts; wiring main.rs."
    delegates_to: ["agent:tekton"]
  - id: vaccines_gates_kator_doc
    name: "Vacunas Cerbero + gates + KA-TOR-01 + cierre doc"
    status: done
    intent: "Vacunas --lib; gate-eda-unit + gate_event_manager_port; verify-compiled-capsules; implementation/execution; Argos validacion; Git skill:git-manager; sin docs/todos/ desde Tekton/Argos; 0 sddia-io."
    delegates_to: ["agent:tekton", "agent:argos", "tool:sddia-qa"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético; `oracle-red.log`: sin `subscribe_events` / sin `--subscribe-events` / filtro `aut291_`|`subscribe_` ausente o rojo. | AC-* (rojo documentado) |
| **T1** | DTOs + default method + helpers level/page_by_seq + mock seq + bloques suite mock. | AC-1, AC-2 (mock), AC-3 |
| **T2** | Redb META seq + `subscribe_events`; suite ephemeral Redb. | AC-2 (Redb), AC-4 (gate/adapters compile) |
| **T3** | `--subscribe-events` + fix `_family` en `--query-events` + F5. | AC-5 |
| **T4** | Vacunas; Cerbero `--lib`; gates; KA-TOR-01; `implementation.md` / `execution.md`; Argos `validacion.md`; commits `skill:git-manager`; **no** semillas `docs/todos/`. | AC-6 (+ AC-1…AC-5 verdes) |

## Oráculos por ola

| Momento | Comando / prueba | Expectativa |
|---------|------------------|-------------|
| Ola 0 (rojo) | usage sin `--subscribe-events`; `cargo test` filtro `aut291_`/`subscribe_`; sin símbolo trait | rojo → `oracle-red.log` |
| Post T1 | `sddia-qa run-cargo-test --json -- -p sddia-core --lib` (bloques Canal 2) | AC-1…AC-3 mock |
| Post T2 | `-p sddia-infrastructure-redb-event --lib` + compile FS/External/RecordingPort | AC-2 Redb; AC-4 |
| Post T3 | vacunas CLI execute-process + `capabilities-manifest --json` | AC-5 |
| Post T4 | clippy/build selectivo → seal si aplica → `--lib` crates tocados → `gate-eda-unit-no-real-backend` → `verify-compiled-capsules` (KA-TOR-01) | AC-6; `0` cambios `sddia-io`; `0` bump schema enum |

## Orden y dependencias

```text
T0 → T1 → T2 → T3 → T4
```

- T2 depende de T1 (tipos + semántica caught-up compartida).
- T3 depende de T1 (puerto); idealmente tras T2 para smoke Redb opcional en CLI lab.
- Frontera innegociable: **0** `SddIA/sddia-io`; **0** HTTP/SSE/`kalma2-bridge`; **0** rename crate Redb; **permanecer 2.1.0** sin nueva op en enum schema.
- Guardrails: 0 literales prohibidos por `gate-eda-unit-no-real-backend` en `#[cfg(test)]` fuera allowlist.
- AUT-290 colateral no bloqueante.

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server`.
- Git de proceso/ecosistema exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: solo `agent:cumulo` o `Kaizen_Alert_Required`.
- No reabrir `L-CANAL-2`…`L-MCP` / laudo `canal2-cursor-monotonic-filtro-c`.
- Oráculo mecánico en rojo en Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- Verdad objetiva: sin corrida autorizada → no inventar APTO.
- Ancla baseline: `94187200`; DA-2 en JSON CLI; `page_events` admin no hereda caught-up.

## Veredicto Dedalo

`dedalo_verdict: ok` — plan listo para instanciación Tekton.
