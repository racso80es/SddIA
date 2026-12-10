---
feature_name: aut-218-eda-decouple-late-readers
created: "2026-12-10"
process: refactorization
purpose: "Blueprint de ejecución — desacople 6 lectores tardíos EventManagerPort (AUT-218)"
phases:
  - ola0-red-oracles-baseline
  - writers-proofs-ledgers-cumulo
  - module-1-accept-pr-tracker-meta
  - module-2-kalma2-bridge
  - module-3-github-bridge
  - modules-4-5-6-domain-fracture-topology
  - regress-lib-ka-tor-close
branch_name: refactor/aut-218-eda-decouple-late-readers
persist_ref: docs/refactors/aut-218-eda-decouple-late-readers
tracker_ref: AUT-218
document_id: PBI-CORE-EDA-DECOUPLE-LATE-READERS
execution_id: "7b27c71f-d807-4bc0-8ff8-dffc0a8215b9"
supersedes:
  - AUT-217
related:
  - AUT-216
agent: dedalo
phase: diseno-refactor
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Plan — aut-218-eda-decouple-late-readers (`AUT-218`)

Blueprint alineado a `spec.md`. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`. **No** reabrir `D1`–`D8`. **No** paginar `processed` (supersede `AUT-217`). Serializar ficheros compartidos con `AUT-216` (D8).

## Fases declarativas

```yaml
phases:
  - id: ola0_red_oracles
    name: "Ola 0 — baseline hermético y oráculos en rojo"
    intent: "Registrar baseline git + capturar hits load_domain_ecsts/list_events/get_event en corpus 6 módulos y fallo orphan_merge sin proof → oracle-red.log antes de mutar productivo."
    delegates_to: ["agent:tekton"]
  - id: writers_proofs_ledgers
    name: "Escritores mínimos + path Cúmulo"
    intent: "emit_pr_presented/pr-merged proofs; BridgeState.pr_lifecycle upsert; fracture-dedup.json + paths.fractureDedup en cumulo.paths.json; tests Fake FS."
    delegates_to: ["agent:tekton"]
  - id: module_1_accept_pr
    name: "Módulo 1 — accept-pr / tracker_pbi_meta"
    intent: "Erradicar L108/L148/L205; orphan_merge vía proof+validacion+GitHub; merged vía pr-merged proof."
    delegates_to: ["agent:tekton"]
  - id: module_2_kalma2
    name: "Módulo 2 — kalma2-bridge"
    intent: "PEC/status proof-first; telemetría desde telemetryRoot; bus solo pending/dlq; retirar list_events histórico."
    delegates_to: ["agent:tekton"]
  - id: module_3_github_bridge
    name: "Módulo 3 — github_bridge daemon"
    intent: "Sustituir get_event y bus_has_pr_lifecycle por ledger+proof+API GitHub."
    delegates_to: ["agent:tekton"]
  - id: modules_4_5_6
    name: "Módulos 4–6 — eda_bus / route_domain_core / eda_bus_topology"
    intent: "Dedup dominio vía index/x-sddia; fracture-dedup; Tracker_Sync_Failed solo vivos. Rebase/serializar AUT-216 antes de tocar estos ficheros."
    delegates_to: ["agent:tekton"]
  - id: regress_close
    name: "Regresión lib + KA-TOR-01 + cierre documental"
    intent: "AC-1..AC-4 verdes; implementation.md/execution.md; handoff a Argos validacion.md; Git solo skill:git-manager."
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético; ripgrep corpus 6 paths (`load_domain_ecsts`, `list_events`, `get_event` en call-sites locked); documentar `orphan_merge` true sin ECST retenido; → `oracle-red.log`. **Cero** cambios productivos. | AC-1..AC-2 (rojo) |
| **T1** | Escritores: `emit_pr_presented` → `pr-presented` proof; `emit_pr_merged` → `pr-merged` proof; upsert `BridgeState.pr_lifecycle`; helper `fracture-dedup` + clave Cúmulo; unit tests escritura. | scaffolding AC-1/AC-2 |
| **T2** | Módulo 1: `tracker_pbi_meta` + `accept_pr` (`scan_presented_for_branch`, idempotencia merge). Tests proof-present/store-empty → `orphan_merge=false`. | AC-1, AC-2 |
| **T3** | Módulo 2: `eda_productive.rs` + `main.rs` status/telemetry/PEC. | AC-1, AC-3 |
| **T4** | Módulo 3: `github_bridge.rs` materialize + `bus_has_pr_lifecycle`. | AC-1, AC-3 |
| **T5** | Módulos 4–6: `eda_bus::find_existing_domain_event`, `find_fracture_stored_event_id`, `pending_tracker_sync_failed_for_ref`. **Gate D8:** integrar/rebase `AUT-216` primero. | AC-1, AC-3 |
| **T6** | `sddia-qa run-cargo-test` packs tocados; KA-TOR-01 verde; `implementation.md`/`execution.md`; Argos `validacion.md`; cero `docs/todos/` desde Tekton. | AC-1..AC-4 |

## Oráculos por ola

| Momento | Comando / chequeo | Expectativa |
|---------|-------------------|-------------|
| Ola 0 (rojo) | Ripgrep `load_domain_ecsts` en los 6 paths; escenario accept-pr sin proof | Hits + `orphan_merge` documentados → `oracle-red.log` |
| Post T1 | `sddia-qa run-cargo-test -- -p execute-process --lib` filtros emit/proof/fracture_dedup | Escritura proof/ledger verde |
| Post T2 | `--lib` `accept_pr` / `tracker_pbi_meta` / `aut218` | AC-2 verde |
| Post T3 | `-p kalma2-bridge --lib` | PEC/telemetry sin `list_events` histórico |
| Post T4 | `-p sddia-daemon-runtime --lib` filtros github_bridge | Ledger dedup verde |
| Post T5 | `-p execute-process --lib` domain_mutation / fracture / topology | Sin `load_domain_ecsts` en unidad |
| Cierre T6 | AC-1 ripgrep limpio corpus; KA-TOR-01 JSON `success:true`; `validacion.md` | AC-1..AC-4 OK |

## Orden y dependencias

```text
T0 → T1 → T2 → T3 → T4 → T5 → T6
```

- `T1` desbloquea lectores (T2–T4) y dedups (T5).
- `T2` prioritario: elimina falsos `orphan_merge` (valor BLINDAJE).
- `T3`/`T4` independientes entre sí tras `T1`; preferir secuencia estricta.
- `T5` **después** de alinear `AUT-216` (mismo par de ficheros).
- `T6` solo con T2–T5 verdes.

## Corpus mutable (cerrado)

**Lectores (D1):**

- `SddIA/engine/execute-process/src/engine/accept_pr.rs`
- `SddIA/engine/execute-process/src/engine/tracker_pbi_meta.rs`
- `SddIA/interfaces/kalma2-bridge/src/eda_productive.rs`
- `SddIA/interfaces/kalma2-bridge/src/main.rs`
- `SddIA/sddia-daemon-runtime/src/github_bridge.rs`
- `SddIA/engine/execute-process/src/engine/eda_bus.rs`
- `SddIA/engine/execute-process/src/engine/route_domain_core.rs`
- `SddIA/engine/execute-process/src/engine/eda_bus_topology.rs`

**Escritores / SSOT path (D5):**

- `SddIA/engine/execute-process/src/engine/actions.rs` (`emit_pr_presented` / `emit_pr_merged`)
- `SddIA/core/cumulo.paths.json` (clave `fractureDedup`)
- Tests `--lib` colocalizados en los crates anteriores
- Docs bajo `persist_ref`

**Prohibido:** ampliar a otros consumidores `load_domain_ecsts`; mutar genoma no indexado a mano; semillas `docs/todos/`.

## Invariantes de ejecución

- Git exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: solo `agent:cumulo` o `Kaizen_Alert_Required`.
- Oráculo en rojo Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- Bus = transporte vivo (`pending`/`dlq`); proofs/ledgers/índices = SSOT de hechos de ciclo.
- No reescribir `_agent_handoff.md` entero (runtime).
- Paridad KA-TOR-01 tras builds que toquen cápsulas compiladas.
