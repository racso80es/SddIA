---

feature_name: pbi-mem2-05-session-close-telemetry
created: "2026-12-20"
updated: "2026-12-20"
process: feature
branch_name: feat/pbi-mem2-05-session-close-telemetry
persist_ref: docs/features/pbi-mem2-05-session-close-telemetry
pbi_ref: AUT-308
document_id: PBI-MEM2-05
refinement_execution_id: "d707e3a2-c697-4d38-ab84-7c884e7b885d"
norm_ref: features-documentation-pattern
agent_planificador: dedalo
target_executor: tekton
phase: diseno-blueprint
status: done
phases:
  - id: T0-memory-usage-dto
    status: done
    intent: DTO SessionMemoryUsage + ContractVersionHealth en sddia-telemetry-rollup; campo hermano en envelope
  - id: T1-sample-channel-producer
    status: done
    intent: Emisión MemoryQuerySample desde bounded_agent_memory (duración, tokens, outcome, handshake)
  - id: T2-session-close-aggregate
    status: done
    intent: Agregar muestras en materialize_telemetry_session_rollup; tests AC-1
  - id: T3-ledger-domain-blind-guards
    status: done
    intent: Oráculos AC-2/AC-3/AC-4 — ledger 1.1.0 intacto; 0 tipos SE en sddia-io
  - id: T4-verify-ac-capsules
    status: done
    intent: clippy/tests, seal, KA-TOR, DCC, docs forja AC-1…5
rbac_ok: true
scope: "Bloque memory_usage en sobre session-close; canal lateral samples; sin bump ProcessExecutionTelemetryDto 1.1.0"
tracker_channel: ".SddIA/state/tracker-outbound/AUT-308.jsonl"
execution_id: "a9297f9b-fdc7-43a3-a4a7-6f5e10f28694"
---
# Plan / Blueprint — pbi-mem2-05-session-close-telemetry

Blueprint ejecutable para **Tekton**. Entrada: `objectives.md`, `clarify.md` (L-*), `spec.md` v1.0.0 (**AUT-308** / **PBI-MEM2-05**).

`target_executor_rbac.allowed_policies` esperadas: `filesystem-ops`, `source-control`, `quality-assurance` (y `system-operations` si el host lo exige para shell).

## Viabilidad RBAC

| Cápsula | ¿Permitida? |
|---------|-------------|
| `skill:filesystem-manager` | sí |
| `skill:shell-executor` | sí (`cargo test/clippy/build` selectivo) |
| `skill:git-manager` | sí — **única** vía Git (**L-GIT**) |
| `action:execute-process` → seal-capsules | sí — post-forja (**L-CAPSULE**) |
| entity-manager mutando genoma ajeno | **no** |

**Prohibido:** bump `ProcessExecutionTelemetryDto` / schema ejecución 1.1.0; meter métricas en `executions/`; reabrir query/presupuesto/Tekton de MEM2-04; TODOs bajo `docs/todos/`; rutas absolutas host; `--workspace` en `release`.

---

## Fases declarativas

```yaml
phases:
  - name: "T0 memory_usage DTO + envelope"
    intent: "SessionMemoryUsageDto; hermano de report; agregador puro; tests serde."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T1 sample channel producer"
    intent: "bounded_agent_memory escribe memory-queries/; duración/tokens/outcome/handshake."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T2 session-close aggregate"
    intent: "materialize_telemetry_session_rollup rellena memory_usage; AC-1."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T3 ledger + DOMAIN_BLIND guards"
    intent: "AC-2/AC-3/AC-4: deny_unknown_fields 1.1.0; load_executions; guarda sddia-io."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T4 Verify AC + capsules"
    intent: "AC-1…5: tests, seal, verify-compiled-capsules, DCC, docs forja."
    delegates_to: ["skill:shell-executor", "skill:filesystem-manager", "skill:git-manager", "action:execute-process"]
```

---

## T0 — DTO + envelope (**AC-1** / **L-ENVELOPE** / **L-METRICS**)

| # | Entregable | Detalle |
|---|------------|---------|
| T0.1 | `types/memory_usage.rs` | `SessionMemoryUsageDto`, `ContractVersionHealthDto`, `aggregate_memory_samples(&[Sample]) -> SessionMemoryUsageDto` según `spec.md` §3 |
| T0.2 | `SessionRollupEnvelopeDto` | Campo `memory_usage: Option<…>` con `default` + `skip_serializing_if` |
| T0.3 | Tests `--lib` rollup | Serde roundtrip; envelope legado sin campo parsea; agregación hit_rate / ceros / healthy |
| T0.4 | Actualizar fixtures aut248/249 | Construir envelope con `memory_usage: None` o Some coherente |

**Commit** (`git-manager`): `feat(telemetry-rollup): session memory_usage envelope block`.

---

## T1 — Canal lateral productor (**L-SOURCE** / **L-DA2**)

| # | Entregable | Detalle |
|---|------------|---------|
| T1.1 | Writer muestras | Path `telemetryRoot/memory-queries/<date>/<id>.json`; basename ≤ 128 B; 0 abs host |
| T1.2 | Instrumentación `bounded_agent_memory` | Cronometrar query; tokens proxy; outcome inject/abstain; `memory_query_error`; handshake opcional compatible con `CONTRACT_VERSION` |
| T1.3 | Skip Tekton | Sin muestra cuando `memory_query_skipped=tekton` |
| T1.4 | Tests `--lib` | TempDir: Inject escribe muestra con tokens>0; Abstain limpia; error → error_abstention; DA-2 |

**Commit:** `feat(engine): persist bounded memory query samples for session rollup`.

---

## T2 — Agregación session-close (**AC-1** / **L-CHANNEL**)

| # | Entregable | Detalle |
|---|------------|---------|
| T2.1 | Loader ventana | Filtrar `observed_at_utc ∈ [since, closed]` |
| T2.2 | `materialize_telemetry_session_rollup` | Asignar `memory_usage` siempre (`Some`, incluso ceros) |
| T2.3 | Idempotencia | `write_session` contempla `memory_usage` en igualdad lógica |
| T2.4 | Oráculo AC-1 | Seed muestras + `ac_session_writes_daily_rollup` extendido: JSON contiene los cinco pilares (hit_rate, tokens, duration, abstención limpia, health) |

**Commit:** `feat(engine): aggregate memory_usage on telemetry session close`.

---

## T3 — Guardianes ledger / DOMAIN_BLIND (**AC-2** / **AC-3** / **AC-4**)

| # | Entregable | Detalle |
|---|------------|---------|
| T3.1 | AC-2 | Assert `SCHEMA_VERSION` 1.1.0; JSON ejecución con `useful_hit_rate` → error serde |
| T3.2 | AC-3 | Fixture ledger 1.1.0 → `LedgerFsTelemetrySource::load_executions` no descarta |
| T3.3 | AC-4 | Guarda: `sddia-io` sin símbolos `SessionMemoryUsage` / literales SE nuevos del bloque |

**Commit:** `test(telemetry): guard execution ledger 1.1.0 against memory fields`.

---

## T4 — Verificación AC + cápsulas (**AC-5** / **L-CAPSULE**)

| # | Hecho | Verificación |
|---|--------|----------------|
| T4.1 | Congelar código + `--lib` | `cargo clippy` / `cargo test --lib` en `-p sddia-telemetry-rollup`, `-p execute-process`, `-p sddia-io` (y deps tocadas) **antes** de `release` `-p` |
| T4.2 | Release selectivo | `CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p <pkgs_stale>`; **PROHIBIDO `--workspace`** |
| T4.3 | Seal pre-suite | `execute-process --seal-capsules --inputs '<JSON inline>'` (`write_genome: false`, `write_witness: true`; **nunca** ruta de fichero) |
| T4.4 | KA-TOR-01 | `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json` — `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (**sin** número mágico) |
| T4.5 | `--lib` final + DCC | Pasada post-sellado + `bash SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh` → log bajo `persist_ref` |
| T4.6 | Docs y coherencia | `implementation.md`, `execution.md` (**NO** literales prohibidos de `clarify.md`) y `validacion.md` mapa plano `AC-n: APTO` |

**Commit(s):** cierre verificación / docs vía `skill:git-manager`.

---

## Orden de ejecución Tekton

1. **T0** (DTO + envelope) → **T1** (samples productor).
2. **T2** (agregación close) tras T0+T1.
3. **T3** (guardianes) en paralelo o tras T0 (no depende de samples reales).
4. **T4** congelación `--lib` → build `-p` release → seal → KA-TOR-01 → DCC → docs.

### Secuencia de build obligatoria (T4 — sin `--workspace`)

1. **Congelar y validar debug:** clippy + `--lib` en paquetes tocados (`file_name.len() <= 128` B).
2. **Detectar stale:** `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa verify-compiled-capsules --json`.
3. **Release solo `-p` afectados** — PROHIBIDO `--workspace`.
4. **Resellar** con JSON inline (`write_genome: false`, `write_witness: true`).
5. **KA-TOR-01** — igualdad binarios/crates; stale/missing 0; success true.
6. **`--lib` post-seal + DCC** — evidencia bajo `docs/features/pbi-mem2-05-session-close-telemetry/`.
7. **Coherencia:** `execution.md` sin literales prohibidos; `validacion.md` `AC-1: APTO` … `AC-5: APTO`.

No adelantar AUT-306 ni MEM-02…04. No materializar KM en `docs/todos/`.

## Criterios de salida del blueprint

- AC-1…AC-5 según `spec.md` / `objectives.md`.
- Laudos L-MISSION, L-ENVELOPE, L-METRICS, L-LEDGER-CLOSED, L-COMPAT, L-SOURCE, L-DOMAIN-BLIND, L-CHANNEL, L-CAPSULE, L-DA2, L-SCOPE, L-TRACKER, L-GIT respetados.
- Sin Kaizen TODOs desde Tekton.
- Tracker: **AUT-308** / documento **PBI-MEM2-05**.

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| Meter campos en `ProcessExecutionTelemetryDto` | Guarda T3 + scope (**L-LEDGER-CLOSED**) |
| Contaminar `WindowRollupReportDto` | Bloque hermano de `report` (**L-ENVELOPE**) |
| Reabrir query MEM2-04 | Solo samples post-outcome (**L-SOURCE** / **L-SCOPE**) |
| Tipos SE en `sddia-io` | DTO solo en rollup + guarda AC-4 |
| Abs host en samples | Paths relativos + assert DA-2 |
| Capsule drift al tocar engine/rollup | Invariante igualdad; sin número mágico (**L-CAPSULE**) |
| Rollups viejos sin campo | `Option` + `serde(default)` |
| Idempotencia rota por `memory_usage` | Incluir en igualdad lógica de `write_session` |
