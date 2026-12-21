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
agent_planificador: dedalo
target_executor: tekton
phase: diseno-blueprint
status: done
phases:
  - id: T0-dto-rates-anchors
    status: done
    intent: injection_rate + InjectedAtomAnchorDto + SessionEvidenceIndex + cruce + agregación fail-closed; tests --lib útil/ruido/abstención
  - id: T1-producer-anchors
    status: done
    intent: bounded_agent_memory rellena injected_anchors en Inject; DA-2; layout memory-queries intacto
  - id: T2-session-close-evidence
    status: done
    intent: adapter FS evidencia workspace + materialize agrega con evidence; oráculo session-close AC-4
  - id: T3-compat-guards
    status: done
    intent: serde histórico sin injection_rate; ledger 1.1.0 intacto; assert no null en useful_hit_rate
  - id: T4-verify-ac-capsules
    status: done
    intent: clippy/tests, seal, KA-TOR, DCC, docs forja AC-1…5
rbac_ok: true
scope: "Separar injection_rate de useful_hit_rate real por cruce 0-LLM; sin bump ProcessExecutionTelemetryDto 1.1.0"
tracker_channel: ".SddIA/state/tracker-outbound/AUT-319.jsonl"
execution_id: "e2adf332-a968-4713-a061-4b23ee6ec208"
baseline_sha: b912b51b
---
# Plan / Blueprint — aut-319-useful-hit-rate

Blueprint ejecutable para **Tekton**. Entrada: `objectives.md`, `clarify.md` (L-*), `spec.md` v1.0.0 (**AUT-319**).

`target_executor_rbac.allowed_policies` esperadas: `filesystem-ops`, `source-control`, `quality-assurance` (y `system-operations` si el host lo exige para shell).

## Viabilidad RBAC

| Cápsula | ¿Permitida? |
|---------|-------------|
| `skill:filesystem-manager` | sí |
| `skill:shell-executor` | sí (`cargo test/clippy/build` selectivo) |
| `skill:git-manager` | sí — **única** vía Git (**L-GIT**) |
| `action:execute-process` → seal-capsules | sí — post-forja (**L-CAPSULE**) |
| entity-manager mutando genoma ajeno | **no** |

**Prohibido:** bump `ProcessExecutionTelemetryDto` / schema ejecución 1.1.0; meter métricas en `executions/`; reabrir query/presupuesto AUT-307; TODOs bajo `docs/todos/`; rutas absolutas host; `--workspace` en `release`; asumir `useful_hit_rate = 1.0` por sola inyección; `null` en wire de utilidad.

---

## Fases declarativas

```yaml
phases:
  - name: "T0 DTO rates + anchors + aggregate"
    intent: "injection_rate; anclas; SessionEvidenceIndex; cruce; oráculos útil/ruido/abstención."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T1 producer injected_anchors"
    intent: "bounded_agent_memory escribe anclas en memory-queries; DA-2."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T2 session-close evidence join"
    intent: "collect evidence FS; aggregate_with_evidence; oráculo AC-4 en rollup."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T3 compat + ledger guards"
    intent: "serde histórico; ledger 1.1.0; no null useful_hit_rate."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T4 Verify AC + capsules"
    intent: "AC-1…5: tests, seal, verify-compiled-capsules, DCC, docs forja."
    delegates_to: ["skill:shell-executor", "skill:filesystem-manager", "skill:git-manager", "action:execute-process"]
```

---

## T0 — DTO + cruce + agregación (**AC-1…4** / **L-INJECT** / **L-USEFUL** / **L-DET**)

| # | Entregable | Detalle |
|---|------------|---------|
| T0.1 | `SessionMemoryUsageDto` | Campo `injection_rate: f64` con `serde(default)`; `zeros()` ambos rates 0 |
| T0.2 | `InjectedAtomAnchorDto` + campo en sample | `injected_anchors: Vec<_>` con `serde(default)` |
| T0.3 | `SessionEvidenceIndex` + predicados | `empty()`, `anchor_crosses`, reglas path/fingerprint de `spec.md` §4 |
| T0.4 | `aggregate_memory_samples_with_evidence` | Numeradores según §4.3; wrapper `aggregate_memory_samples` → evidencia vacía |
| T0.5 | Tests `--lib` | Útil / ruido / abstención limpia; histórico sin campos nuevos; assert wire `useful_hit_rate` numérico no-null; actualizar `aggregate_hit_rate_and_zeros` |
| T0.6 | Re-exports | `lib.rs` exporta símbolos nuevos necesarios para execute-process |

**Commit** (`git-manager`): `feat(telemetry-rollup): split injection_rate from useful_hit_rate via evidence cross`.

---

## T1 — Productor de anclas (**L-EVIDENCE** / **L-DA2**)

| # | Entregable | Detalle |
|---|------------|---------|
| T1.1 | Map fragment → anchor | En rama `Inject` de `record_bounded_query_and_sample`; omitir abs host |
| T1.2 | `path_hint` | Prefijos `docs/` / `SddIA/` / `.SddIA/` según `spec.md` §3.2 |
| T1.3 | Tests `--lib` | Inject escribe muestra con `injected_anchors` no vacío; abstain → `[]`; DA-2 (0 `/home/`, 0 `C:\`) |
| T1.4 | Layout | `memory-queries/<date>/<id>.json` sin cambio de árbol |

**Commit:** `feat(engine): persist injected atom anchors on memory query samples`.

---

## T2 — Evidencia session-close (**AC-2** / **AC-4** / **L-ENVELOPE**)

| # | Entregable | Detalle |
|---|------------|---------|
| T2.1 | `adapters/session_evidence_fs.rs` | Escanear `.SddIA/workspaces/*/<execution_id>/` textos; cap bytes; tokens relativos |
| T2.2 | `materialize_telemetry_session_rollup` | Collect → `aggregate_memory_samples_with_evidence` |
| T2.3 | Oráculo session-close | Seed muestras inject sin evidencia → `injection_rate>0`, `useful_hit_rate==0`; seed con workspace que cita path del anchor → useful > 0 |
| T2.4 | Actualizar `ac_session_memory_usage_block_present` | Expectativas nuevas (`injection_rate`; useful fail-closed sin anclas/evidencia) |

**Commit:** `feat(engine): join session evidence for useful_hit_rate on rollup close`.

---

## T3 — Compat / guardianes (**AC-1** / **L-ENVELOPE** / **L-F64**)

| # | Entregable | Detalle |
|---|------------|---------|
| T3.1 | Serde histórico | JSON `SessionMemoryUsageDto` sin `injection_rate` → parse OK; sample sin `injected_anchors` → `[]` |
| T3.2 | Ledger 1.1.0 | Assert `SCHEMA_VERSION` / `deny_unknown_fields`; 0 campos memoria en ejecución |
| T3.3 | Wire useful | Serialize nunca emite `null` para `useful_hit_rate` |

**Commit:** `test(telemetry): guard useful_hit_rate f64 and legacy rollup serde`.

---

## T4 — Verificación AC + cápsulas (**AC-5** / **L-CAPSULE**)

| # | Hecho | Verificación |
|---|--------|----------------|
| T4.1 | Congelar código + `--lib` | `cargo clippy` / `cargo test --lib` en `-p sddia-telemetry-rollup`, `-p execute-process` (y deps tocadas) **antes** de `release` `-p` |
| T4.2 | Release selectivo | `CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p <pkgs_stale>`; **PROHIBIDO `--workspace`** |
| T4.3 | Seal pre-suite | `execute-process --seal-capsules --inputs '<JSON inline>'` (`write_genome: false`, `write_witness: true`; **nunca** ruta de fichero) |
| T4.4 | KA-TOR-01 | `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json` — `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (**sin** número mágico) |
| T4.5 | `--lib` final + DCC | Pasada post-sellado + `bash SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh` → log bajo `persist_ref` |
| T4.6 | Docs y coherencia | `implementation.md`, `execution.md` (**NO** literales prohibidos de `clarify.md`) y `validacion.md` mapa plano `AC-n: APTO` |

**Commit(s):** cierre verificación / docs vía `skill:git-manager`.

---

## Orden de ejecución Tekton

1. **T0** (DTO + cruce) → **T1** (productor anclas).
2. **T2** (evidence + session-close) tras T0+T1.
3. **T3** (compat) en paralelo o tras T0.
4. **T4** congelación `--lib` → build `-p` release → seal → KA-TOR-01 → DCC → docs.

### Secuencia de build obligatoria (T4 — sin `--workspace`)

1. **Congelar y validar debug:** clippy + `--lib` en paquetes tocados (`file_name.len() <= 128` B).
2. **Detectar stale:** `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa verify-compiled-capsules --json`.
3. **Release solo `-p` afectados** — PROHIBIDO `--workspace`.
4. **Resellar** con JSON inline (`write_genome: false`, `write_witness: true`).
5. **KA-TOR-01** — igualdad binarios/crates; stale/missing 0; success true.
6. **`--lib` post-seal + DCC** — evidencia bajo `docs/features/aut-319-useful-hit-rate/`.
7. **Coherencia:** `execution.md` sin literales prohibidos; `validacion.md` `AC-1: APTO` … `AC-5: APTO`.

No adelantar AUT-306 ni MEM-02…04. No materializar KM en `docs/todos/`.

## Criterios de salida del blueprint

- AC-1…AC-5 según `spec.md` / `objectives.md`.
- Laudos L-MISSION, L-INJECT, L-USEFUL, L-F64, L-FAILCLOSED, L-DET, L-EVIDENCE, L-ENVELOPE, L-SCOPE, L-CAPSULE, L-DA2, L-TRACKER, L-GIT respetados.
- Sin Kaizen TODOs desde Tekton.
- Tracker: **AUT-319**.

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| Seguir igualando useful ≈ inject | T0 oráculos + AC-4 session-close (**L-FAILCLOSED**) |
| Muestras históricas sin anclas inflan useful | `serde(default)` → `[]` → cruce negativo |
| Abs host en anclas/tokens | Filtro DA-2 productor + collector |
| Meter campos en ledger 1.1.0 | Guarda T3 + scope (**L-ENVELOPE**) |
| Reabrir query AUT-307 | Solo enriquecer muestra post-outcome (**L-SCOPE**) |
| Collector FS demasiado pesado | Cap bytes/fichero; solo extensiones texto; solo execution_ids de muestras |
| Capsule drift | Invariante igualdad; sin número mágico (**L-CAPSULE**) |
| Test legado `aggregate_hit_rate_and_zeros` | Reescribir expectativas (`injection_rate` vs useful 0) |
