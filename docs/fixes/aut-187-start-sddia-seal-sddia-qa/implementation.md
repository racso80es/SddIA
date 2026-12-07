---
feature_name: aut-187-start-sddia-seal-sddia-qa
created: "2026-12-07"
process: bug-fix
phase: execution
branch_name: fix/aut-187-start-sddia-seal-sddia-qa
persist_ref: docs/fixes/aut-187-start-sddia-seal-sddia-qa
document_id: PBI-CORE-START-SDDIA-SEAL-SDDIA-QA
tracker_ref: AUT-187
execution_id: "830dc9f8-6dff-445c-85a5-c10a669a52d9"
agent: tekton
---

# Implementation — AUT-187

## Resumen

`_ensure_orchestrator` en `start-sddia.sh` re-sella los cinco órganos vivos residuales de `release_pkgs ∩ LIVE_ORGANS` (`write_genome:false`, `write_witness:true`). Vacuna `--lib` en `sddia-runtime-parity` aserta la inclusión estática.

## Cambios por superficie

### L1 — `start-sddia.sh` (AC-1)

- Cuarto batch `--seal-capsules` tras skills DCC, con comentario de jurisdicción AUT-187.
- `names`: `sddia-qa`, `iota-publish-relay`, `telegram-watcher`, `github-bridge-watcher`, `email-watcher`.
- Política WARN parcial alineada; `write_genome:false` (DA-2 intacto).
- Sin cambio a `release_pkgs` ni a `sddia-workspace-server`.

### L2 — `SddIA/sddia-runtime-parity/src/lib.rs` (AC-2)

Módulo de test `start_sddia_seal_vaccine`:

| ID | Caso | Expectativa |
|----|------|-------------|
| T1 | Parse `release_pkgs` + unión `names` de `--seal-capsules` en `start-sddia.sh` real | Parse OK |
| T2 | `release_pkgs ∩ LIVE_ORGANS ⊆ sealed_names` | Vacío missing; cinco residuales presentes |
| T3 | Oráculo negativo: quitar `sddia-qa` del set sellado | `missing` incluye `sddia-qa` |

Helpers: `parse_release_pkgs`, `parse_seal_capsule_names`, `missing_live_release_seals` (usan SSOT `LIVE_ORGANS`).

### L3 — Higiene (AC-3)

- Oráculo: `sddia-qa run-cargo-test -p sddia-runtime-parity --lib` (filtro vacuna).
- KA-TOR-01 / DA-2: evidencia en `execution.md`.

## Fuera de alcance (sin tocar)

- Genoma / blueprint / `plan.md`.
- `sync-live-organs.sh`, `runtime_recycle`, AUT-186.
- Añadir `sddia-workspace-server` a `release_pkgs`.
- `docs/todos/` (Cumulo).
- Reescritura íntegra de `_agent_handoff.md`.
