---
feature_name: cursor-model-telemetry-seal
created: "2026-12-29"
updated: "2026-12-29"
process: feature
purpose: Blueprint de ejecucion — Ola 0 rojo, sello L-SEAL wrapper+peaje, desglose by_provider_model, gates KA-TOR-01 (AUT-346)
phases:
  - id: ola0-red-oracles-and-hermetic-baseline
    status: done
  - id: wrapper-verified-seal-l-resolve-surface
    status: done
  - id: peaje-ledger-four-seal-cases
    status: done
  - id: rollup-additive-provider-model-buckets
    status: done
  - id: tests-gates-close
    status: done
status: execution-closed
branch_name: feat/cursor-model-telemetry-seal
persist_ref: docs/features/cursor-model-telemetry-seal
pbi_ref: AUT-346
tracker_ref: AUT-346
document_id: PBI-CORE-UBUF-4-CURSOR-MODEL-TELEMETRY-SEAL
execution_id: "7df7c609-4c64-475b-a2ee-b42f9aa6ff9a"
refinement_execution_id: "a3532db5-0c94-427e-80f7-b83c3b7ca468"
agent: dedalo
agents: dedalo
phase: diseno-blueprint
norm_ref: features-documentation-pattern
baseline_sha: 857d7cf2
depends_on: []
related:
  - AUT-169
  - AUT-353
---

# Plan — cursor-model-telemetry-seal (`AUT-346`)

Blueprint alineado a `spec.md` y laudos `L-MISSION`..`L-STOP`. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`. Cero código de producto en esta fase Dedalo.

## Fases declarativas

```yaml
phases:
  - id: ola0_red_oracles
    name: "Ola 0 — baseline hermético y oráculos en rojo"
    status: pending
    intent: "Registrar baseline; capturar rojo AC-1..AC-3 (usage sin sello, ledger 7911efad sin par, rollup sin by_provider_model) en oracle-red.log antes de genoma productivo. Guarda CLI sin --model = no-regresión."
    delegates_to: ["agent:tekton", "skill:git-manager", "skill:filesystem-manager"]
  - id: wrapper_seal
    name: "Wrapper — sello verificado y L-RESOLVE-SURFACE"
    status: pending
    intent: "seal_verified_llm_attrs + invoked_adapter_provider; no inyectar --model en run_cli; no copiar resolved_model a usage; tests unittest del runtime."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: peaje_ledger
    name: "Peaje/ledger — 4 casos L-SEAL"
    status: pending
    intent: "Peaje sddia-aduana ignora data.resolved_model; tests aut346 S1–S4; execute-process --lib cubre los 4 casos; 0 B sddia-io."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: rollup_buckets
    name: "Rollup — desglose aditivo (provider, model)"
    status: pending
    intent: "LlmUsageRollupDto.by_provider_model; aggregate_llm cubos L-UNSEALED; serde default []; tests mixtos; proyección sddia-qa intacta."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: tests_gates_close
    name: "Suite AC-5 + cápsulas + cierre documental"
    status: pending
    intent: "--lib execute-process/sddia-qa/sddia-telemetry-rollup con RUSTFLAGS=-Dwarnings; verify-compiled-capsules; KA-TOR-01 release+debug; implementation/execution; Argos validacion; Git skill:git-manager; sin docs/todos."
    delegates_to: ["agent:tekton", "agent:argos", "skill:git-manager"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético (`skill:git-manager` status). Capturar rojo en `oracle-red.log`: (1) `phase_reports` de esta ejecución / fixture wrapper con tokens sin `usage.model`/`usage.provider` y `resolved_model` local; (2) ledger `7911efad-…` sin par; (3) `LlmUsageRollupDto` / `telemetry-rollup --json` sin `by_provider_model`. Registrar guarda CLI sin `--model` como no-regresión verde. **Antes** de mutar genoma. | AC-1..AC-3 |
| **T1** | `kalma2-agent-runtime-cursor.py`: `invoked_adapter_provider`; `seal_verified_llm_attrs`; cablear en éxito de `run_agent_phase`; `run_cli` sigue sin `--model`; SDK no sella el requested. Extender `test_kalma2_runtime_llm_usage.py`. | AC-1 |
| **T2** | Peaje `sddia-aduana`: no leer `resolved_model`/`backend`/`llm_provider`; tests S1–S4 `aut346_*`. Espejo `execute-process --lib`. Ledger persist sin cambio de schema. Si hace falta, visibilidad `pub` de helpers peaje. | AC-2, AC-4 |
| **T3** | `LlmProviderModelBucketDto` + `by_provider_model`; `aggregate_llm` cubos; `empty()` y reexport `lib.rs`; tests mixtos + unsealed; `sddia-qa --lib` serde default; smoke CLI `--json`. | AC-3 |
| **T4** | Suite completa; `verify-compiled-capsules --json`; rebuild KA-TOR-01 `-p execute-process -p sddia-qa` release y debug; `implementation.md` / `execution.md`; Argos `validacion.md`; Git `skill:git-manager`; sin semillas `docs/todos/`. | AC-1..AC-5 |

## Oráculos por ola

| Momento | Comando / prueba | Expectativa |
|---------|------------------|-------------|
| Ola 0 (rojo) | usage vivo sin par; ledger 7911efad; rollup sin `by_provider_model` | fallo documentado → `oracle-red.log` |
| Post T1 | `python3 SddIA/scripts/tools/test_kalma2_runtime_llm_usage.py` | tokens+par CLI → sello; tokens sin par → no id local; argv sin `--model` |
| Post T2 | `RUSTFLAGS="-Dwarnings" sddia-qa run-cargo-test --json -- -p execute-process --lib aut346` | S1 sella literales; S2 sella CLI+adaptador; S3 no copia id local; S4 omite |
| Post T3 | `... -p sddia-telemetry-rollup --lib aut346` y `-p sddia-qa --lib aut346` | mixto → N cubos; globales intactos; histórico sin clave → `[]` |
| Post T4 | `sddia-qa verify-compiled-capsules --json` + `--lib` de los tres crates | `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; tests verdes |

Invocación preferente de tests Rust: `sddia-qa run-cargo-test --json -- -p <crate> --lib …` (oráculo QA). Wrapper: unittest del `.py` locked.

## Orden y dependencias

```text
T0 → T1 → T2 → T3 → T4
```

- T1 fija el shape `data.usage` sellado; T2 consume ese shape.
- T3 no depende de T1 para agregar ledgers fixture, pero el E2E de cuota real sí exige T1+T2.
- T4 solo tras T1+T2+T3 verdes.
- AUT-169 ya aportó captura de tokens y DTO 1.1.0: extender, no reescribir.
- AUT-353 es evidencia locked del hueco; no se reabre.

## Touchpoints Tekton (mínimo)

| # | Artefacto |
|---|-----------|
| T1 | `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py`, `test_kalma2_runtime_llm_usage.py` |
| T2 | `SddIA/engine/sddia-aduana/src/engine/execution_telemetry_peaje.rs`; tests `--lib` execute-process |
| T3 | `SddIA/engine/sddia-telemetry-rollup/src/types/report.rs`, `engine/llm_coverage.rs`, `lib.rs`; `SddIA/tools/sddia-qa/src/telemetry_rollup.rs` |
| T4 | cascada `implementation.md` / `execution.md`; rebuild cápsulas |

**Prohibido:** diff `SddIA/sddia-io`; handlers nuevos; deps nuevas; `sddia-core` / memoria / LanceDB; `--model` en CLI; sellar id local; parsear `docs/audits/*.md`; `docs/todos/`.

## Delegación / RBAC

| Fase | delegates_to | Notas |
|------|--------------|-------|
| T0–T4 | `agent:tekton` | Forja; filesystem-ops |
| Evidencia / commits git | `skill:git-manager` | context `source-control`; única vía git |
| Lectura/escritura piloto | `skill:filesystem-manager` / MCP workspace | context `filesystem-ops` |
| Verificación | `agent:argos` | consume spec + objectives |
| KM semillas | solo `agent:cumulo` / `Kaizen_Alert_Required` | Dedalo/Tekton/Argos no escriben `docs/todos/` |

`target_executor_rbac` del proceso `feature`: `ecosystem-evolution`, `filesystem-ops`, `source-control`. Cápsulas del plan indexadas y cruzadas. Oráculos `sddia-qa` se invocan como binario de laboratorio, no como tool inventada en `delegates_to`.

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager`.
- Filtro A: cero `provider`/`model` inventados; omitir si falta evidencia.
- Oráculo en rojo Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- Cableado vivo L-DRIFT: wrapper → peaje aduana → ledger. No diseñar contra líneas fósiles del ledger.
- `0 B` `sddia-io`; ABI 1.1.0.
- KA-TOR-01 sin conteo mágico de cápsulas.
- Nombres de fichero de test `<= 128` bytes.
- No reabrir laudos Mayeuta.

## Criterios de salida por fase

| Fase | Done local |
|------|------------|
| T0 | `oracle-red.log` con rojo AC-1..AC-3; baseline git materializado |
| T1 | unittest wrapper verde; CLI sin `--model`; id local no entra en `usage` |
| T2 | 4 casos `--lib` verdes; ledger sella solo literales verificados |
| T3 | `by_provider_model` aditivo; mixto sin escalar único; campos actuales intactos |
| T4 | AC-5 cápsulas + `--lib`; cascada documental; Argos |

## Riesgos

| Riesgo | Mitigación |
|--------|------------|
| CLI de producción sigue sin devolver `model` | Filtro A: omitir `model`; no sellar `resolved_model`. Provider de adaptador `cursor` solo si argv0 es `cursor-agent`\|`agent` |
| `phase.llm_provider=antigravity` tienta sello | Prohibido; no es usage del proveedor |
| Tests peaje `pub(crate)` invisibles desde execute-process | Elevar helpers a `pub` en `sddia-aduana`; tests `--lib` en ambos |
| Añadir campo rompe constructores `LlmUsageRollupDto` | Actualizar `empty()` y literales de test; `#[serde(default)]` |
| Rebuild incompleto deja cápsulas stale | Radio KA-TOR-01 release+debug; verify-compiled-capsules |

## Explícitamente no planificado

Inyección `--model` CLI · bump ABI · F4/F5/reindex/AUT-323 · rewrite AUT-169 · reescritura de cards históricas · semillas KM en `docs/todos/`.
