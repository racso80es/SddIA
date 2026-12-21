---
feature_name: aut-319-useful-hit-rate
created: "2026-12-21"
updated: "2026-12-21"
process: feature
branch_name: feat/aut-319-useful-hit-rate
persist_ref: docs/features/aut-319-useful-hit-rate
pbi_ref: AUT-319
refinement_execution_id: "0da3f824-0616-42fa-a687-4734e3412507"
norm_ref: features-documentation-pattern
agent: tekton
phase: Ejecución
status: done
execution_id: "e2adf332-a968-4713-a061-4b23ee6ec208"
baseline_sha: b912b51b
---
# Implementación — aut-319-useful-hit-rate

## Resumen

Separa `injection_rate` (tasa bruta de inyección) de `useful_hit_rate` (solo inject con cruce determinista 0-LLM positivo entre `injected_anchors` y tokens de evidencia de workspace). Ledger `ProcessExecutionTelemetryDto` 1.1.0 intacto.

## T0 — DTO + cruce + agregación

- `SessionMemoryUsageDto.injection_rate: f64` con `serde(default)`; `zeros()` inicializa ambos rates a `0.0`.
- `InjectedAtomAnchorDto` + `MemoryQuerySampleDto.injected_anchors` (`serde(default)` → `[]` histórico).
- `SessionEvidenceIndex` + `anchor_crosses` (fingerprint ≥8 substring / path segment-aware; rechazo abs host).
- `aggregate_memory_samples_with_evidence`; wrapper `aggregate_memory_samples` → evidencia vacía (fail-closed utilidad).
- Tests `--lib`: útil/ruido/abstención; 9 inject + evidencia vacía → injection `1.0` / useful `0.0`; serde histórico; wire useful numérico no-null.

## T1 — Productor de anclas

- `bounded_agent_memory`: rama Inject mapea fragmentos → `InjectedAtomAnchorDto::from_bounded_provenance` (omite abs host); abstain/error → `[]`.
- Layout `memory-queries/<date>/<id>.json` sin cambio de árbol.
- Test `mem2_05_inject_writes_sample_with_tokens` exige `injected_anchors` no vacío + DA-2.

## T2 — Evidencia session-close

- Nuevo adapter `adapters/session_evidence_fs.rs`: escanea `.SddIA/workspaces/*/<execution_id>/` (`.md`/`.json`/`.ndjson`/`.txt`, cap 256 KiB); extrae paths relativos y `atom-id:`.
- `materialize_telemetry_session_rollup` une execution_ids de muestras → índice → `aggregate_memory_samples_with_evidence`.
- Oráculos: `ac_session_memory_usage_block_present` (injection 0.5 / useful 0.0 sin anclas); `ac_session_useful_hit_with_workspace_evidence` (cruce path → useful 1.0).

## T3 — Compat / guardianes

- Serde histórico sin `injection_rate` / sin `injected_anchors`.
- Guards existentes: tipos memoria no viven en DTO de ejecución 1.1.0.
- Serialize `useful_hit_rate` nunca emite `null`.

## T4 — Verificación

- `cargo test -p sddia-telemetry-rollup --lib`: 85 passed (incluye memory + session_evidence).
- `cargo test -p execute-process --lib` ac_session + bounded_agent_memory: OK.
- `RUSTFLAGS="-Dwarnings" cargo check --lib -p sddia-telemetry-rollup -p execute-process`: OK.
- `CARGO_TARGET_DIR=SddIA/target cargo build --release -p sddia-telemetry-rollup -p execute-process -p sddia-qa`: OK.
- `execute-process --seal-capsules` (`execute-process`, `sddia-qa`): 2/2 sealed.
- `verify-compiled-capsules --json`: `binary_count` 41 / `crate_count` 41; `stale_count: 0`; `missing_count: 0`; `success: true`.
- `run-dcc-pre-pr-validation-suite.sh` → `oracle-green.log` (exit 0).

## Touchpoints

| Path | Cambio |
|------|--------|
| `SddIA/engine/sddia-telemetry-rollup/src/types/memory_usage.rs` | injection_rate, anclas, cruce, agregación, tests AC-1…4 |
| `SddIA/engine/sddia-telemetry-rollup/src/adapters/session_evidence_fs.rs` | nuevo colector FS |
| `SddIA/engine/sddia-telemetry-rollup/src/adapters/mod.rs` | mod session_evidence_fs |
| `SddIA/engine/sddia-telemetry-rollup/src/lib.rs` | re-exports |
| `SddIA/engine/sddia-telemetry-rollup/src/adapters/memory_queries_fs.rs` | samples con `injected_anchors` |
| `SddIA/engine/execute-process/src/engine/bounded_agent_memory.rs` | persist anclas en Inject |
| `SddIA/engine/execute-process/src/engine/telemetry_reactive.rs` | evidence join + oráculos AC-4 |
| `docs/features/aut-319-useful-hit-rate/{implementation,execution}.md` | forja |

**Fuera de alcance respetado:** sin bump ledger 1.1.0; sin reopen query AUT-307; sin scoring LLM; sin `docs/todos/`.
