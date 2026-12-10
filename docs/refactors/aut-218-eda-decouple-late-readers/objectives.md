---
feature_name: aut-218-eda-decouple-late-readers
created: "2026-12-10"
process: refactorization
branch_name: refactor/aut-218-eda-decouple-late-readers
persist_ref: docs/refactors/aut-218-eda-decouple-late-readers
tracker_ref: AUT-218
document_id: PBI-CORE-EDA-DECOUPLE-LATE-READERS
execution_id: "7b27c71f-d807-4bc0-8ff8-dffc0a8215b9"
refinement_execution_id: "b8146b9e-4d40-469b-a25a-c465b290205f"
supersedes:
  - AUT-217
related:
  - AUT-216
norm_ref: features-documentation-pattern
---

# Objetivos — aut-218-eda-decouple-late-readers

## Misión

Desacoplar los **6 lectores tardíos productivos** que consultan `EventManagerPort` (`load_domain_ecsts` / `get_event` / listados de historial) sobre eventos ya consumidos (`processed`), sustituyéndolos por artefactos persistentes soberanos en disco o por consultas al estado vivo del bus (`pending`/`dlq`) y del tracker/GitHub. Sustituye formalmente a `AUT-217`: la auditoría `RECON-EVENT-MANAGER-V1.1` (baseline `main @ 6c8276814662b6fc88a4cd888a18fbef411cf9ce`) demostró que `eda_bus_topology.rs` purga `PullRequest_Presented` al finalizar el enrutado (`archive_event_after_sweep`, `L898-L920`), por lo que paginar `load_domain_ecsts` no elimina los falsos `orphan_merge`.

## Alcance

### Incluido — 6 módulos (corpus locked)

1. **`accept-pr` / presentación PR** — `SddIA/engine/execute-process/src/engine/accept_pr.rs` + `tracker_pbi_meta.rs` (`L108`, `L148`, `L205`): eliminar lecturas `load_domain_ecsts(5000)` de `PullRequest_Presented` / ciclo PR en store; validar con `.SddIA/proofs/pr-presented/<tracker_ref>.json` (emitida por `delivery-close-cycle`), `validacion.md`, `diff_digest` y estado del PR en GitHub.
2. **Kalma2 bridge** — `SddIA/interfaces/kalma2-bridge/src/eda_productive.rs` (`L37-L143`) + `main.rs` (`L794`, `L1075-L1079`): correlación PEC → `.SddIA/proofs` (fallback ya en `main.rs` `L1079`); estado de ejecución → `.SddIA/workspaces/*`; telemetría WUI → `.SddIA/telemetry/{cards,rollups,clusters}/`; bus solo `pending`/`dlq` activos.
3. **GitHub bridge daemon** — `SddIA/sddia-daemon-runtime/src/github_bridge.rs` (`L440-L462`, `L537-L565`): sustituir `get_event` y `bus_has_pr_lifecycle` (`load_domain_ecsts(5_000)`) por ledger `.SddIA/.dev/github_bridge_state.json` (alimentado también por la prueba compartida de `delivery-close-cycle`) + API GitHub.
4. **Dedup dominio** — `SddIA/engine/execute-process/src/engine/eda_bus.rs` (`L117-L145`): sustituir `find_existing_domain_event` (`load_domain_ecsts(2_000)`) por índices SSOT `SddIA/*/index.md` y frontmatter / `x-sddia` en disco.
5. **Dedup fractura** — `SddIA/engine/execute-process/src/engine/route_domain_core.rs` (`L223-L251`): sustituir `find_fracture_stored_event_id` (`load_domain_ecsts(5_000)`) por `.SddIA/state/fracture-dedup.json` (retención acotada) + `SddIA/core/fracture-signatures.json`.
6. **Reconciliación tracker Done** — `SddIA/engine/execute-process/src/engine/eda_bus_topology.rs` (`L976-L997` y caller `tracker_stamp_done_reconciled`): sustituir `load_domain_ecsts(5_000)` por eventos vivos (`list_pending`, `list_dlq`), prueba local o estado del tracker.

Escritores mínimos necesarios para materializar las pruebas/ledgers citados (p. ej. emisión de `.SddIA/proofs/pr-presented/` desde `delivery-close-cycle`) forman parte del alcance operativo de este refactor.

### Fuera de alcance

- Otros consumidores de `load_domain_ecsts` / `get_event` fuera de los 6 módulos (tests e2e, `capability_di_reactor`, `domain_authority`, `daemon_heartbeat`, etc.).
- Rediseño del Event Manager / Redb / contrato `EventManagerPort` más allá de dejar de leer historial `processed` en estos call sites.
- Ejecución en paralelo con `AUT-216` sobre los mismos ficheros `eda_bus_topology.rs` / `route_domain_core.rs`.
- Semillas bajo `docs/todos/` por Mayeuta/Tekton/Argos.

## Criterios de aceptación

- **AC-1 (`K-NO-PROCESSED-READ`):** Ninguno de los 6 módulos consultará `load_domain_ecsts` (ni equivalentes de historial) sobre eventos `processed`.
  - **Oráculo:** búsqueda determinista sin esas lecturas en el corpus de 6 módulos; tests unitarios `--lib` que cubran los reemplazos.
- **AC-2 (`K-ACCEPT-PR-PROOF`):** `accept-pr` valida presentación del PR con `.SddIA/proofs/pr-presented/<tracker_ref>.json`, `validacion.md`, `diff_digest` y estado GitHub; cero falsos `orphan_merge` tras purga inmediata del bus.
  - **Oráculo:** tests de `accept_pr` / `tracker_pbi_meta` en verde sin depender de `PullRequest_Presented` retenido en store.
- **AC-3 (`K-LIB-GREEN`):** Pruebas unitarias Rust `--lib` en verde vía `sddia-qa run-cargo-test`.
  - **Oráculo:** exit 0 del comando QA canónico.
- **AC-4 (`K-KA-TOR-01`):** Paridad de cápsulas compiladas `KA-TOR-01` en verde (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`).
  - **Oráculo:** salida JSON del gate con esos campos.

## Dependencias

- `depends_on: []` — sin prerrequisito duro de entrega.
- Coordinación: `AUT-216` toca `eda_bus_topology.rs` y `route_domain_core.rs`; **no** ramas paralelas sobre esos ficheros.
- `supersedes: AUT-217` — este PBI sustituye el enfoque de paginar el store.

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Documentación de fase: un `.md` por acción con frontmatter (`features-documentation-pattern`).
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- Jerarquía: Acción → Agente → Skill → Tools.
