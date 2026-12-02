---
feature_name: man-61-sw-cycle-persist-ola-2a
created: "2026-12-02"
process: refactorization
purpose: Blueprint de ejecución Ola 2A — migrar Bloque A (cierre/QA/hooks) a sw-cycle-persist
phases:
  - ola0-red-oracles-baseline
  - adapters-di-scaffolding
  - migrate-diff-seal-reseal-verify
  - migrate-close-gates-execute-process
  - migrate-sddia-qa-hooks-scripts
  - regress-isolation-close
branch_name: refactor/man-61-sw-cycle-persist-ola-2a
persist_ref: docs/refactors/man-61-sw-cycle-persist-ola-2a
tracker_ref: MAN-61
document_id: PBI-SW-PERSIST-CLIENTS-MIGRATION
execution_id: "6173c339-6fce-49a0-844d-12399f06037e"
agent: dedalo
phase: diseno-refactor
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Plan — man-61-sw-cycle-persist-ola-2a (`MAN-61` / Ola 2A)

Blueprint alineado a `spec.md`. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`. **No tocar Bloque B** (`MAN-62`). **No reabrir** `D-A*` ni `D-P*`.

## Fases declarativas

```yaml
phases:
  - id: ola0_red_oracles
    name: "Ola 0 — baseline hermético y oráculos en rojo"
    intent: "Registrar evidencia git + capturar fallo esperado AC-1..AC-5 (prefijos vivos, parental/refactor, HEAD en reseal, hooks sin refactors) en oracle-red.log antes de migrar."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: adapters_di
    name: "Adaptadores L1/L3 + deps Cargo"
    intent: "Añadir sw-cycle-persist a execute-process/sddia-qa; crear engine/cycle_persist/ (RepoArtifactFs, GitRevResolver, SwCyclePersistStoreAdapter, resolve helpers) con tests Fake*."
    delegates_to: ["agent:tekton"]
  - id: migrate_seal
    name: "Migrar diff_seal + reseal/verify CLIs"
    intent: "diff_seal.rs delega ops tipadas; reseal_diff_validacion.rs y verify_diff_digest.rs usan GitSha40 + L1; fixture d8310429 alineada."
    delegates_to: ["agent:tekton"]
  - id: migrate_close_ep
    name: "Migrar gates/cierre execute-process Bloque A"
    intent: "parental_close_gate, apto_coherence, done_gate, qa_attestation, ppr/pull_request/accept/delivery/route/validacion_runtime_parity sin prefijos ni YAML ad-hoc; parental refactor/ sin lab skip."
    delegates_to: ["agent:tekton"]
  - id: migrate_qa_hooks
    name: "Migrar sddia-qa restante + hooks + script intake"
    intent: "gate_allowlist_ratchet, gate_evolution, migrate_evolution_history, iota_ci_smoke; hook_common/pre_push vía cápsula L2; test-linear-todos-intake-gate."
    delegates_to: ["agent:tekton"]
  - id: regress_close
    name: "Regresión feat/fix/refactor + aislamiento B + cierre"
    intent: "Suite verde tres prefijos + legacy alias/checks; oráculo AC-6 diff sin Bloque B; implementation/execution/validacion; Git solo skill:git-manager."
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético (evidencia `skill:git-manager`); ripgrep corpus Bloque A con hits de prefijo; parental/`reseal`/hooks en rojo documentado → `oracle-red.log` **antes** de adapters productivos. | AC-1..AC-5 (rojo) |
| **T1** | `Cargo.toml` deps; módulo `engine/cycle_persist/`; adapters `ArtifactFsPort`/`GitRevResolverPort`; `SwCyclePersistStoreAdapter` (`CycleArtifactStorePort`); unit tests Fake*/InMemory. | scaffolding AC-4/AC-5 |
| **T2** | Migrar `diff_seal.rs`; `reseal_diff_validacion.rs` (`GitSha40`); `verify_diff_digest.rs`; fixture `d8310429-accept-pr-seal-hygiene.json`. | AC-1, AC-3, AC-4 |
| **T3** | Migrar resto engine Bloque A: `parental_close_gate`, `apto_coherence`, `done_gate`, `qa_attestation`, `ppr_review_verdict`, `pull_request_review`, `accept_pr`, `delivery_close`, `route_domain_core`, `validacion_runtime_parity`. Retirar necesidad lab-skip en `refactor/`. | AC-1, AC-2, AC-4, AC-5 |
| **T4** | Migrar `gate_allowlist_ratchet`, `gate_evolution`, `migrate_evolution_history`, `iota_ci_smoke`; reescribir `resolve_persist_ref` en `hook_common.sh` → cápsula; `pre_push_gate.sh`; `test-linear-todos-intake-gate.sh`. | AC-1, AC-4 |
| **T5** | Regresión `feat/`/`fix/`/`refactor/` + alias `docs/refactor/` + mapa legacy checks; checklist AC-6 (diff ≠ Bloque B); `implementation.md`/`execution.md`; Argos `validacion.md`; cero `docs/todos/` desde Tekton/Argos. | AC-1..AC-6 |

## Oráculos por ola

| Momento | Comando / chequeo | Expectativa |
|---------|-------------------|-------------|
| Ola 0 (rojo) | Ripgrep prefijos en 21 paths; parental refactor con lab-skip unset; reseal con `HEAD` | Fallos documentados → `oracle-red.log` |
| Post T1 | `cargo test -p execute-process cycle_persist::` (o módulo adapters) | Verde Fake* |
| Post T2 | `cargo test -p execute-process` (diff_seal) + `cargo test -p sddia-qa reseal` / verify | Verde; `HEAD` rechazado |
| Post T3 | Suites close/parental/`Local_QA_Requested` | Verde sin `SDDIA_LAB_SKIP_PARENTAL_CLOSE_GATE=1` en refactor |
| Post T4 | Invocación cápsula `resolve_persist_ref` desde hook (contrato); script intake | Persist canónico incl. refactors |
| Cierre T5 | Ripgrep AC-1 limpio; diff aislamiento B; `validacion.md` | AC-1..AC-6 OK |

## Orden y dependencias

```text
T0 → T1 → T2 → T3 → T4 → T5
```

- `T2` bloquea reseal/verify tipados (AC-3/AC-4).
- `T3` depende de fachada L1/L3 de `T1`+`T2` (parental/done/route).
- `T4` puede solaparse parcialmente con finales de `T3` solo si la cápsula L2 y deps `sddia-qa` ya están verdes; preferir secuencia estricta.
- `T5` solo tras T2–T4 verdes y checklist AC-6.

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager` (sin bypass raw destructivo).
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- Corpus mutable = **21** ficheros Bloque A + adapters nuevos + scaffolding Cargo de `execute-process`/`sddia-qa`.
- **Prohibido** modificar los 33 ficheros Bloque B (`MAN-62`).
- **Prohibido** reabrir arquitectura `MAN-60` o deuda `MAN-30`.
- Oráculo mecánico en rojo en Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- No reescribir `_agent_handoff.md` entero (runtime).
