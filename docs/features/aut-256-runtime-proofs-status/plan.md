---
feature_name: aut-256-runtime-proofs-status
created: "2026-12-15"
process: feature
purpose: Blueprint de ejecución — runtime-proofs-status --json en sddia-qa (AUT-256)
phases:
  - id: ola0_red_oracles_proofs
    status: done
  - id: module_lib_cli_wire_paths
    status: done
  - id: tempdir_lib_vaccines_da2
    status: done
  - id: release_gates_doc_close
    status: done
branch_name: feat/aut-256-runtime-proofs-status
persist_ref: docs/features/aut-256-runtime-proofs-status
tracker_ref: AUT-256
document_id: PBI-CORE-RUNTIME-PROOFS-STATUS
depends_on: []
related:
  - CONTRABANDO_SUSTRATO
  - AUT-254
  - AUT-255
  - pr-close-governed
execution_id: "02441ebd-39a0-4d78-b3e0-e73d37b47347"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Plan — aut-256-runtime-proofs-status (`AUT-256`)

Blueprint alineado a `spec.md` y laudos `L-CMD`…`L-ANCHOR`. Esfuerzo **M**. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas (ejecutables por Tekton)

```yaml
phases:
  - id: ola0_red_oracles_proofs
    name: "Ola 0 — oráculos en rojo + baseline hermético"
    status: done
    intent: "Evidencia skill:git-manager (status); demostrar ausencia de runtime-proofs-status y de aut256_ --lib; capturar oracle-red.log antes de genoma productivo (KZ-PRM-01)."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
    verification:
      - "<sddia-qa> runtime-proofs-status --json → comando desconocido"
      - "runtime_proofs_status.rs inexistente"
      - "cargo test -p sddia-qa --lib aut256_ → ausente/rojo"
  - id: module_lib_cli_wire_paths
    name: "Módulo lib + registro CLI + resolución cumulo.paths"
    status: done
    intent: "Crear runtime_proofs_status.rs; pub mod en lib.rs; usage()+match en main.rs; collect_proofs_status RO con bloques pr_merged/dlt_anchor/qa_attestations/telemetry_*/runtime_store; filtros --tracker-ref/--commit/--branch; DOMAIN_BLIND/DA-2."
    delegates_to: ["agent:tekton"]
    verification:
      - "Compila sddia-qa"
      - "CLI emite shape JSON con todos los bloques"
      - "Rutas resueltas desde SddIA/core/cumulo.paths.json (L112/L113/L127/L128/L130)"
  - id: tempdir_lib_vaccines_da2
    name: "Vacunas TempDir --lib + DA-2"
    status: done
    intent: "Tests aut256_* sobre TempDir: cumulo.paths.json sintético; pr-merged+Merkle (event_id y merge_commit_hash); qa vigencia+--branch; clusters <=128 B + offenders; bak_count; 0 rutas absolutas de host en JSON."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
    verification:
      - "sddia-qa run-cargo-test -- -p sddia-qa --lib aut256_ verde"
      - "json_has_absolute_host_paths == false en todos los casos"
  - id: release_gates_doc_close
    name: "Release + gates DA-2/DOMAIN_BLIND + cierre documental"
    status: done
    intent: "cargo build --release -p sddia-qa; CA-1 con SDDIA_ALLOW_STALE_RUNTIME=0 y filtros; verificación final 0 abs host + DOMAIN_BLIND; implementation/execution; Argos validacion; Git skill:git-manager; sin docs/todos/ desde Tekton/Argos."
    delegates_to: ["agent:tekton", "agent:argos"]
    verification:
      - "SDDIA_ALLOW_STALE_RUNTIME=0 <release> runtime-proofs-status --json (+ filtros) → JSON válido completo"
      - "validacion.md con evidencia real (no inventar APTO)"
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético; `oracle-red.log`: comando desconocido + fichero ausente + filtro `aut256_` rojo/ausente. | AC-* (rojo documentado) |
| **T1** | `runtime_proofs_status.rs` + `lib.rs` + `main.rs`; resolución paths; JSON contrato completo; RO; DA-2; filtros tracker/commit/branch; detalle `qa-attestation/1.0` + vigencia. | CA-1…CA-4, CA-6 |
| **T2** | Vacunas `--lib` TempDir (`aut256_*`): paths vía cumulo, pr-merged+Merkle, clusters/offenders, `.bak`, reanchor, DA-2. | CA-2…CA-5 |
| **T3** | Release `sddia-qa`; invocación canónica; verificación final DA-2 + `DOMAIN_BLIND`; `implementation.md` / `execution.md`; Argos `validacion.md`; commits `skill:git-manager`; **no** semillas `docs/todos/`. | CA-1…CA-6 |

## Oráculos por ola

| Momento | Comando / prueba | Expectativa |
|---------|------------------|-----------|
| Ola 0 (rojo) | `<sddia-qa> runtime-proofs-status --json`; `cargo test -p sddia-qa --lib aut256_` | fallo/ausencia → `oracle-red.log` |
| Post T1 | Compila; CLI emite shape JSON | bloques presentes; `success` coherente; 0 abs en muestra manual |
| Post T2 | `sddia-qa run-cargo-test -- -p sddia-qa --lib aut256_` | AC-2…AC-5 verdes; DA-2 en asserts |
| Post T3 | `SDDIA_ALLOW_STALE_RUNTIME=0 <release> runtime-proofs-status --json` (+ `--tracker-ref` / `--commit` / `--branch`) + `validacion.md` | CA-1 APTO solo con evidencia real; DOMAIN_BLIND |

## Orden y dependencias

```text
T0 → T1 → T2 → T3
```

- `depends_on: []` — sin bloqueo externo.
- Related **AUT-254** / **AUT-255**: reutilizar patrones RO/`--lib`/DA-2; no mutar su genoma salvo imports compartidos mínimos (`json_has_absolute_host_paths`).
- Related **CONTRABANDO_SUSTRATO** / F4: consumidores adoptan el contrato **fuera** de este PBI.
- Related **pr-close-governed** Rama 1: consume `qa_attestations.items` (vigencia); no implementar el proceso aquí.

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git de proceso/ecosistema exclusivamente `skill:git-manager` (sin bypass raw destructivo).
- Subcomando: **0** mutaciones `.SddIA/` / Git; solo metadata/listado/parse RO.
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- No reabrir `L-CMD`…`L-ANCHOR`.
- Oráculo mecánico en rojo en Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- Verdad objetiva: sin corrida autorizada → no inventar APTO.
- Ancla topología: `SddIA/core/cumulo.paths.json` / evidencia `48602be3` — no hardcodear abs en binario.
- Verificación final obligatoria: DA-2 (`0` rutas absolutas de host) + `DOMAIN_BLIND`.
