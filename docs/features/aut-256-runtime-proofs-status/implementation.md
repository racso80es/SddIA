---
feature_name: aut-256-runtime-proofs-status
created: "2026-12-15"
process: feature
purpose: Materialización Tekton — runtime-proofs-status --json en sddia-qa (AUT-256)
branch_name: feat/aut-256-runtime-proofs-status
persist_ref: docs/features/aut-256-runtime-proofs-status
tracker_ref: AUT-256
document_id: PBI-CORE-RUNTIME-PROOFS-STATUS
execution_id: "02441ebd-39a0-4d78-b3e0-e73d37b47347"
agent: tekton
phase: Ejecución
status: implemented
norm_ref: features-documentation-pattern
---

# Implementation — aut-256-runtime-proofs-status (`AUT-256`)

## Resumen

Subcomando de solo lectura `runtime-proofs-status --json` en `sddia-qa`: contrato JSON `DOMAIN_BLIND` (`pr_merged`, `dlt_anchor`, `qa_attestations`, `telemetry_cards`, `telemetry_clusters`, `runtime_store`) con rutas resueltas desde `SddIA/core/cumulo.paths.json`, 0 mutaciones y DA-2 (0 rutas absolutas de host en JSON).

## Cambios

| Path | Cambio |
|------|--------|
| `SddIA/tools/sddia-qa/src/runtime_proofs_status.rs` | **Nuevo** — `run`, `collect_proofs_status`, sondas RO, vacunas `aut256_*` sobre `TempDir` |
| `SddIA/tools/sddia-qa/src/lib.rs` | `pub mod runtime_proofs_status;` |
| `SddIA/tools/sddia-qa/src/main.rs` | `use sddia_qa::runtime_proofs_status`; línea en `usage()`; brazo `match` `"runtime-proofs-status"` |
| `docs/features/aut-256-runtime-proofs-status/oracle-red.log` | Ola 0 rojo documentado |
| `docs/features/aut-256-runtime-proofs-status/oracle-green.log` | Oráculo verde, sello y sonda en frío |

## Contrato JSON (bloques)

`success`, `pr_merged`, `dlt_anchor`, `qa_attestations` (detalle `qa-attestation/1.0` + vigencia), `telemetry_cards`, `telemetry_clusters` (`within_128_bytes` si `max_name_bytes <= 128`), `runtime_store` (`events_redb`, `bak_count`, `reanchor_queue`).

## Reglas de sonda

- `bak_count`: ficheros regulares del directorio padre de `.SddIA/runtime/events.redb` cuyo nombre contiene `.bak`.
- `matching_refs`: sin filtros, igual a `total_entries`; con filtros, unión por nombre o cuerpo.
- `dlt_anchor`: primer acierto entre recibo por `event_id`, basename del commit y escaneo de `merge_commit_hash` en la raíz de proofs.

## Fuera de alcance (respetado)

Mutaciones de `.SddIA/` y Git desde el subcomando; reescritura del Guardrail F4; hardcodes de conteos o rutas de host; semillas `docs/todos/`; mutar `cumulo.paths.json` o `qa_attestation.rs`.
