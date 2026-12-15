---
feature_name: aut-255-repo-baseline-status
created: "2026-12-15"
process: feature
purpose: Blueprint de ejecución — repo-baseline-status --json en sddia-qa (AUT-255)
phases:
  - id: ola0_red_oracles_baseline
    status: done
  - id: module_lib_cli_wire
    status: done
  - id: tempdir_lib_vaccines
    status: done
  - id: release_gates_doc_close
    status: done
branch_name: feat/aut-255-repo-baseline-status
persist_ref: docs/features/aut-255-repo-baseline-status
tracker_ref: AUT-255
document_id: PBI-CORE-REPO-BASELINE-STATUS
depends_on: []
related:
  - PEGAMENTO_COGNITIVO
  - AUT-246
execution_id: "ab86076d-4b32-47af-8a8c-b6d6ea0f7339"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Plan — aut-255-repo-baseline-status (`AUT-255`)

Blueprint alineado a `spec.md` y laudos `L-CMD`…`L-ANCHOR`. Esfuerzo **S**. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: ola0_red_oracles_baseline
    name: "Ola 0 — oráculos en rojo + baseline hermético"
    status: done
    intent: "Evidencia skill:git-manager (status); demostrar ausencia de repo-baseline-status y de aut255_ --lib; capturar oracle-red.log antes de genoma productivo (KZ-PRM-01)."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: module_lib_cli_wire
    name: "Módulo lib + registro CLI"
    status: done
    intent: "Crear repo_baseline_status.rs; pub mod en lib.rs; usage()+match en main.rs; collect_baseline RO + contrato JSON DOMAIN_BLIND/DA-2."
    delegates_to: ["agent:tekton"]
  - id: tempdir_lib_vaccines
    name: "Vacunas TempDir --lib"
    status: done
    intent: "Tests aut255_* limpio/dirty/vscode/stash/parity/DA-2 sobre TempDir+git init sintético; verdes vía sddia-qa run-cargo-test --lib."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: release_gates_doc_close
    name: "Release + gates + cierre documental"
    status: done
    intent: "cargo build --release -p sddia-qa; CA-1 con SDDIA_ALLOW_STALE_RUNTIME=0; implementation/execution; Argos validacion; Git skill:git-manager; sin docs/todos/ desde Tekton/Argos."
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético; `oracle-red.log`: comando desconocido + fichero ausente + filtro `aut255_` rojo/ausente. | AC-* (rojo documentado) |
| **T1** | `repo_baseline_status.rs` + `lib.rs` + `main.rs` (usage/match); sondas Git RO; JSON contrato; 0 mutaciones; DA-2. | CA-1, CA-2, CA-4 |
| **T2** | Vacunas `--lib` TempDir (`aut255_*`): limpio, dirty, `.vscode/` ignorado, stash presente/ausente, parity, sin paths absolutos. | CA-2, CA-3 |
| **T3** | Release `sddia-qa`; invocación canónica `--json`; `implementation.md` / `execution.md`; Argos `validacion.md`; commits `skill:git-manager`; **no** semillas `docs/todos/`. | CA-1…CA-4 |

## Oráculos por ola

| Momento | Comando / prueba | Expectativa |
|---------|------------------|-----------|
| Ola 0 (rojo) | `<sddia-qa> repo-baseline-status --json`; `cargo test -p sddia-qa --lib aut255_` | fallo/ausencia → `oracle-red.log` |
| Post T1 | Compila; CLI emite shape JSON | campos presentes; `success` coherente |
| Post T2 | `sddia-qa run-cargo-test -- -p sddia-qa --lib aut255_` (o equivalente Cerbero) | AC-2/AC-3 verdes |
| Post T3 | `SDDIA_ALLOW_STALE_RUNTIME=0 <release> repo-baseline-status --json` + `validacion.md` | CA-1 APTO solo con evidencia real |

## Orden y dependencias

```text
T0 → T1 → T2 → T3
```

- `depends_on: []` — sin bloqueo externo.
- Related **AUT-246**: no mutar su genoma; solo observar `.vscode/` ignorado.
- Related **PEGAMENTO_COGNITIVO**: consumidores F2 adoptan el contrato **fuera** de este PBI.

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git de proceso/ecosistema exclusivamente `skill:git-manager` (sin bypass raw destructivo).
- Sondas RO del subcomando: `git` CLI local sin escritura (precedente `verify_diff_digest`).
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- No reabrir `L-CMD`…`L-ANCHOR`.
- Oráculo mecánico en rojo en Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- Verdad objetiva: sin corrida autorizada → no inventar APTO.
- Ancla topología: `SddIA/core/cumulo.paths.json` / evidencia `48602be3` — no hardcodear en binario.
