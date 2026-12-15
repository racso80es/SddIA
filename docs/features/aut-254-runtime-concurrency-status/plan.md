---
feature_name: aut-254-runtime-concurrency-status
created: "2026-12-15"
process: feature
purpose: Blueprint de ejecución — runtime-concurrency-status --json en sddia-qa (AUT-254)
phases:
  - id: workspace_init
    status: complete
  - id: stabilization
    status: complete
  - id: design
    status: complete
  - id: execution
  - id: verification
  - id: doc_closure
  - id: delivery_close
branch_name: feat/aut-254-runtime-concurrency-status
persist_ref: docs/features/aut-254-runtime-concurrency-status
tracker_ref: AUT-254
document_id: PBI-CORE-RUNTIME-CONCURRENCY-STATUS
depends_on: []
related:
  - CONTRABANDO_SUSTRATO
  - AUT-255
execution_id: "96980ffd-bdd1-479f-bf94-c8e9051bb59d"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Plan — aut-254-runtime-concurrency-status (`AUT-254`)

Blueprint alineado a `spec.md` y laudos `L-CMD`…`L-ANCHOR`. Esfuerzo **S**. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: workspace_init
    status: complete
  - id: stabilization
    status: complete
  - id: design
    status: complete
  - id: execution
  - id: verification
  - id: doc_closure
  - id: delivery_close
```

Las tareas T0–T3 de la tabla siguiente son trabajo de la fase `execution`; no son ids de fase del proceso.

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético; `oracle-red.log`: comando desconocido + fichero ausente + filtro `aut254_` rojo/ausente. | AC-* (rojo documentado) |
| **T0b** | Opción A: export RO mínimo en `execution_registry.rs`; o confirmar opción B (constante path en QA). | L-REG |
| **T1** | `runtime_concurrency_status.rs` + `lib.rs` + `main.rs`; sondas RO procesos/lock/índice; JSON contrato; 0 mutaciones; DA-2; tablas tokens §3.2. | CA-1, CA-2, CA-4 |
| **T2** | Vacunas `--lib` TempDir (`aut254_*`): índice, lookup, lock, tokens, DA-2, `safe_to_mutate`. | CA-2, CA-3 |
| **T3** | Release `sddia-qa`; invocación canónica `--json` (+ EID); `implementation.md` / `execution.md`; Argos `validacion.md`; commits `skill:git-manager`; **no** semillas `docs/todos/`. | CA-1…CA-4 |

## Oráculos por ola

| Momento | Comando / prueba | Expectativa |
|---------|------------------|-----------|
| Ola 0 (rojo) | `<sddia-qa> runtime-concurrency-status --json`; `cargo test -p sddia-qa --lib aut254_` | fallo/ausencia → `oracle-red.log` |
| Post T0b | Compila `execute-process` si hubo export | semántica load/lookup intacta |
| Post T1 | Compila; CLI emite shape JSON | campos presentes; `success` coherente; 0 abs host |
| Post T2 | `sddia-qa run-cargo-test -- -p sddia-qa --lib aut254_` | AC-2/AC-3 verdes |
| Post T3 | `SDDIA_ALLOW_STALE_RUNTIME=0 <release> runtime-concurrency-status --json` (+ `--execution-id`) + `validacion.md` | CA-1/CA-2 APTO solo con evidencia real |

## Orden y dependencias

```text
T0 → T0b → T1 → T2 → T3
```

- `depends_on: []` — sin bloqueo externo.
- Related **AUT-255**: reutilizar patrón DA-2 / `host_marker` / wiring lib+bin; no mutar su genoma salvo imports compartidos mínimos si se extrae helper DA-2 (opcional; preferir duplicar helper local mínimo para no acoplar PBI).
- Related **CONTRABANDO_SUSTRATO**: consumidores F1 adoptan el contrato **fuera** de este PBI.

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git de proceso/ecosistema exclusivamente `skill:git-manager` (sin bypass raw destructivo).
- Subcomando: solo lectura (FS existence + `/proc`/`ps` RO + `lookup_active_execution`); **0** writes a índice/Git/procesos.
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- No reabrir `L-CMD`…`L-ANCHOR`.
- Oráculo mecánico en rojo en Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- Verdad objetiva: sin corrida autorizada → no inventar APTO.
- Ancla topología: `SddIA/core/cumulo.paths.json` / evidencia `48602be3` — no hardcodear abs host en binario.
- Tablas de tokens: constantes cerradas (§3.2 spec); no inferir desde el host ni hardcodear recuentos de procesos vivos.
