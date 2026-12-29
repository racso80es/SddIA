---
feature_name: cursor-model-telemetry-seal
created: "2026-12-29"
updated: "2026-12-29"
process: feature
purpose: Evidencia de forja Tekton — cierre de oráculos AUT-346
branch_name: feat/cursor-model-telemetry-seal
persist_ref: docs/features/cursor-model-telemetry-seal
pbi_ref: AUT-346
tracker_ref: AUT-346
document_id: PBI-CORE-UBUF-4-CURSOR-MODEL-TELEMETRY-SEAL
execution_id: "7df7c609-4c64-475b-a2ee-b42f9aa6ff9a"
refinement_execution_id: "a3532db5-0c94-427e-80f7-b83c3b7ca468"
agent: tekton
agents: tekton
phase: doc-closure
status: ready-for-dcc
verdict: ok
phases_closed:
  - ola0-red-oracles-and-hermetic-baseline
  - wrapper-verified-seal-l-resolve-surface
  - peaje-ledger-four-seal-cases
  - rollup-additive-provider-model-buckets
  - tests-gates-close
norm_ref: features-documentation-pattern
baseline_sha: 857d7cf2
depends_on: []
related:
  - AUT-169
  - AUT-353
---

# Execution — cursor-model-telemetry-seal (`AUT-346`)

## Forja

| Tarea | Estado |
|-------|--------|
| T0 oracle-red.log | done (`docs/features/cursor-model-telemetry-seal/oracle-red.log`) |
| T1 wrapper sello L-SEAL | done (`py_compile` ok; `test_kalma2_runtime_llm_usage.py` 10/10; guarda `L-RESOLVE-SURFACE` sin `--model` en `run_cli`) |
| T2 peaje S1–S4 | done (`sddia-aduana --lib aut346` 4/4 + `execute-process --lib aut346` 4/4) |
| T3 rollup by_provider_model | done (`sddia-telemetry-rollup --lib aut346` 1/1 + `sddia-qa --lib aut346` 2/2; suite rollup 88/88) |
| T4 suite + cápsulas + docs | done (`oracle-green.log`; suites `--lib` con `RUSTFLAGS="-Dwarnings"`; `KA-TOR-01` 42/42 verde post-sellado; `validacion.md` `global: APTO`) |

Genoma T1–T3 y oráculos AC-1..AC-5 verificados en verde en host IDE. La ejecución inicial en runtime se interrumpió por restricciones de entorno y se completó íntegramente en host IDE; la obsolescencia inicial de cápsulas quedó subsanada mediante compilación y resellado multiperfil (`release` y `debug`) antes del cierre DCC.

## Evidencia de cierre (host IDE)

### Alcance de cambios verificados

```
 M SddIA/engine/execute-process/src/engine/execution_telemetry_peaje.rs
 M SddIA/engine/sddia-aduana/src/engine/execution_telemetry_peaje.rs
 M SddIA/engine/sddia-telemetry-rollup/src/engine/llm_coverage.rs
 M SddIA/engine/sddia-telemetry-rollup/src/lib.rs
 M SddIA/engine/sddia-telemetry-rollup/src/types/report.rs
 M SddIA/scripts/tools/kalma2-agent-runtime-cursor.py
 M SddIA/scripts/tools/test_kalma2_runtime_llm_usage.py
 M SddIA/tools/sddia-qa/src/lib.rs
   docs/audits/AUT-346.md
   docs/features/cursor-model-telemetry-seal/
```

- Baseline DoR: `857d7cf2`; rama de cierre: `feat/cursor-model-telemetry-seal`.
- `SddIA/sddia-io` ausente del diff (`0 B` de cambios, ABI `1.1.0` intacta).

### AC-1 Wrapper Python unittest y `py_compile`

- `python3 -m py_compile SddIA/scripts/tools/kalma2-agent-runtime-cursor.py`: **ok**.
- `python3 SddIA/scripts/tools/test_kalma2_runtime_llm_usage.py`: **ok** — `10 passed / 0 failed`.
- Guarda CLI sin `--model` verificada (`run_cli` sin inyección de `--model`, `L-RESOLVE-SURFACE`).

### AC-2 Peaje / ledger — `aut346`

- `execute-process --lib aut346`: **ok** — `4 passed / 0 failed` (`aut346_s1`..`aut346_s4`).
- `sddia-aduana --lib aut346`: **ok** — `4 passed / 0 failed` (S1 literales; S2 CLI+adaptador; S3 sin copia de `resolved_model` local; S4 omisión Filtro A).

### AC-3 Rollup aditivo `(provider, model)` — `aut346`

- `sddia-telemetry-rollup --lib aut346`: **ok** — `1 passed / 0 failed` (`aut346_mixed_provider_model_buckets`).
- `sddia-qa --lib aut346`: **ok** — `2 passed / 0 failed` (serializa `by_provider_model` no vacío; histórico sin clave → `[]`).
- Nota Filtro A sobre smoke `sddia-qa telemetry-rollup --tracker-ref AUT-353 --json`: exit 0; el ledger histórico de `AUT-353` no contiene pares `(provider, model)` sellados, por lo que `by_provider_model` vacío se omite por diseño. La serialización de cubos no vacíos y mixtos queda validada en los tests `aut346` anteriores.

### AC-4 Radio P7 «Cero Engorde»

- `SddIA/sddia-io`: `0 B` de diff (ABI `1.1.0`).
- `SddIA/engine/execute-process/src/engine/handlers/`: `0` handlers nuevos.
- `Cargo.toml` de `execute-process` y `sddia-qa`: `0` dependencias nuevas.
- `sddia-core`, `sddia-core-memory`, `lancedb-memory-adapter`: sin cambios.
- `SddIA/tools/sddia-qa/src/telemetry_rollup.rs`: sin cambios (proyección intacta).

### AC-5 Suites `--lib` completas (`RUSTFLAGS="-Dwarnings"`) y `KA-TOR-01`

| Crate / Oráculo | Resultado |
|-----------------|-----------|
| `execute-process --lib` (`RUSTFLAGS="-Dwarnings"`) | **ok** — `1392 passed / 0 failed / 1 ignored` |
| `sddia-qa --lib` (`RUSTFLAGS="-Dwarnings"`) | **ok** — `173 passed / 0 failed` |
| `sddia-telemetry-rollup --lib` (`RUSTFLAGS="-Dwarnings"`) | **ok** — `88 passed / 0 failed` |
| Build y resellado multiperfil (`release` + `debug`) | **ok** — `-p execute-process -p sddia-qa` (`count_ok=2, count_err=0` por perfil) + testigo `sddia-invoke` (`count_ok=1` por perfil) |
| `verify-compiled-capsules --json` (`KA-TOR-01`) | **ok** — `binary_count == crate_count` (`42 == 42`), `stale_count: 0`, `missing_count: 0`, `profiles_checked: [release, debug]`, `success: true` |

## Git

Commit y actualización de PR #675 gobernados vía `git-manager` y `delivery-close-cycle` con sellado de `diff_digest` en `validacion.md`.

## Veredicto

**ok** — genoma sellado; oráculos verdes en `oracle-green.log`; `validacion.md` `global: APTO`; `KA-TOR-01` `42/42` (`stale_count: 0`, `missing_count: 0`, `success: true`).
