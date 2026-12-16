---
feature_name: aut-272-capabilities-manifest-io-flags
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Blueprint de ejecución — cli_flags SSOT + processes[] RO en capabilities-manifest --json (AUT-272)
phases:
  - id: ola0_red_oracles_aut272
    status: done
  - id: ssot_cli_flags_qa_commands
    status: done
  - id: processes_ro_collect
    status: done
  - id: tempdir_lib_vaccines_parity
    status: done
  - id: release_gates_doc_close
    status: done
branch_name: feat/aut-272-capabilities-manifest-io-flags
persist_ref: docs/features/aut-272-capabilities-manifest-io-flags
tracker_ref: AUT-272
document_id: AUT-272
depends_on:
  - AUT-257
related:
  - PEGAMENTO_COGNITIVO
  - AUT-257
execution_id: "d8744ca9-2a8d-4af7-be1a-cf7f71f49c89"
anchor_sha: "a6270838"
effort_est: M
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Plan — aut-272-capabilities-manifest-io-flags (`AUT-272`)

Blueprint alineado a `spec.md` y laudos `L-EXT`…`L-NON-GOALS`. Esfuerzo **M**. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: ola0_red_oracles_aut272
    name: "Ola 0 — oráculos en rojo + baseline hermético"
    status: done
    intent: "Evidencia skill:git-manager (status); demostrar ausencia de cli_flags/processes en JSON vivo y de aut272_ --lib; capturar oracle-red.log antes de genoma productivo (KZ-PRM-01)."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: ssot_cli_flags_qa_commands
    name: "SSOT cli_flags + merge en qa_commands[]"
    status: done
    intent: "Tabla SSOT sincronizada con usage/parsers; adjuntar cli_flags a cada identity de qa_commands en collect_manifest (L389–L425) sin romper identity de cápsulas ni claves v1."
    delegates_to: ["agent:tekton"]
  - id: processes_ro_collect
    name: "processes[] RO desde frontmatters"
    status: done
    intent: "collect_processes_ro vía process_search_roots; emitir name/contract/inputs/outputs/rel; dedupe por name; 0 mutaciones; DA-2 en rel."
    delegates_to: ["agent:tekton"]
  - id: tempdir_lib_vaccines_parity
    name: "Vacunas TempDir --lib aut272_*"
    status: done
    intent: "Tests paridad: sync flags↔slugs; soberanos mínimos en fixture; DA-2; compat aut257_ verdes; run-cargo-test --lib."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: release_gates_doc_close
    name: "Release + gates + cierre documental"
    status: done
    intent: "cargo build --release -p sddia-qa; AC-1..AC-5 con SDDIA_ALLOW_STALE_RUNTIME=0; implementation/execution; Argos validacion; Git skill:git-manager; sin docs/todos/ desde Tekton/Argos."
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético; `oracle-red.log`: JSON sin `cli_flags`/`processes` (o vacíos); filtro `aut272_` ausente/rojo. | AC-* (rojo documentado) |
| **T1** | SSOT `qa_cli_flags_ssot` + merge `cli_flags` en brazo `qa_commands` de `collect_manifest`; ejemplos `runtime-proofs-status` / `telemetry-rollup` / `capabilities-manifest`. | AC-1, AC-4 |
| **T2** | `collect_processes_ro` + sección top-level `processes[]`; skip `index`/`process-contract`; roots vía `process_search_roots`. | AC-2, AC-3 |
| **T3** | Vacunas `--lib` `aut272_*` (sync slugs, min processes, DA-2, compat v1); mantener `aut257_*` verdes. | AC-3, AC-5, AC-4 |
| **T4** | Release `sddia-qa`; invocación canónica; `implementation.md` / `execution.md`; Argos `validacion.md`; commits `skill:git-manager`; **no** semillas `docs/todos/`. | AC-1…AC-5 |

## Oráculos por ola

| Momento | Comando / prueba | Expectativa |
|---------|------------------|-----------|
| Ola 0 (rojo) | `<sddia-qa> capabilities-manifest --json`; `cargo test -p sddia-qa --lib aut272_` | sin `cli_flags` / sin `processes` útiles; tests ausentes → `oracle-red.log` |
| Post T1 | JSON con `cli_flags` ∀ `qa_commands`; ejemplos flags mínimos | AC-1 parcial |
| Post T2 | `processes[]` con cinco soberanos en repo/fixture | AC-2 |
| Post T3 | `sddia-qa run-cargo-test -- -p sddia-qa --lib aut272_` (+ `aut257_`) | AC-3/AC-4/AC-5 verdes |
| Post T4 | `SDDIA_ALLOW_STALE_RUNTIME=0 <release> capabilities-manifest --json` + `validacion.md` | AC-1…AC-5 APTO solo con evidencia real |

## Orden y dependencias

```text
T0 → T1 → T2 → T3 → T4
```

- `depends_on: [AUT-257]` — manifiesto v1 ya en main; esta feature solo amplía.
- Related **PEGAMENTO_COGNITIVO**: consumidores dejan de leer `main.rs`/frontmatters **fuera** de este PBI una vez el JSON esté verde.
- T1 y T2 pueden compartirse en un commit si Tekton mantiene diff revisable; blueprint recomienda commits separados por fase.

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git de proceso/ecosistema exclusivamente `skill:git-manager` (sin bypass raw destructivo).
- Manifiesto estrictamente RO respecto a Git/disco de producto.
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- No reabrir `L-EXT`…`L-NON-GOALS`.
- Oráculo mecánico en rojo en Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- Verdad objetiva: sin corrida autorizada → no inventar APTO.
- Ancla: `a6270838`; `schema_version` permanece `1.0.0` (aditivo); DA-2 en todo JSON emitido.
