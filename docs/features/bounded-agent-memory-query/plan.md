---
feature_name: bounded-agent-memory-query
created: "2026-12-20"
updated: "2026-12-20"
process: feature
branch_name: feat/bounded-agent-memory-query
persist_ref: docs/features/bounded-agent-memory-query
pbi_ref: AUT-307
document_id: PBI-MEM2-04
execution_id: "39930f74-d618-4cef-a4ba-a8ea6499901b"
refinement_execution_id: "6bc50e9d-14df-4479-a0b0-57445c1d687b"
norm_ref: features-documentation-pattern
agent_planificador: dedalo
target_executor: tekton
phase: diseno-blueprint
status: blueprint-ready
phases:
  - id: T0-bounded-memory-module
    status: done
    intent: Módulo Rust presupuesto 4/800 + gate provenance + Inject/Abstain con InMemoryMemoryMock
  - id: T1-phase-eligibility-tekton-skip
    status: done
    intent: Elegibilidad Mayeuta/Dédalo/Argos; oráculo AC-4 sin query en Tekton
  - id: T2-runtime-prompt-hook
    status: done
    intent: Hook pre-build_prompt en kalma2-agent-runtime-cursor + bloque opcional
  - id: T3-binding-atoms-query
    status: done
    intent: Camino lectura productivo atoms.query / DI sin stub de proyección
  - id: T4-verify-ac-capsules
    status: done
    intent: clippy/tests, seal, KA-TOR, DCC, docs forja AC-1…5
rbac_ok: true
scope: "Consulta acotada CognitiveMemoryPort en feature Mayeuta/Dédalo/Argos; Tekton aislado; sin reabrir MEM2-01/03 ni AUT-306"
tracker_channel: ".SddIA/state/tracker-outbound/AUT-307.jsonl"
---

# Plan / Blueprint — bounded-agent-memory-query

Blueprint ejecutable para **Tekton**. Entrada: `objectives.md`, `clarify.md` (L-*), `spec.md` v1.0.0 (**AUT-307** / **PBI-MEM2-04**).

`target_executor_rbac.allowed_policies` esperadas: `filesystem-ops`, `source-control`, `quality-assurance` (y `system-operations` si el host lo exige para shell).

## Viabilidad RBAC

| Cápsula | ¿Permitida? |
|---------|-------------|
| `skill:filesystem-manager` | sí |
| `skill:shell-executor` | sí (`cargo test/clippy/build` selectivo) |
| `skill:git-manager` | sí — **única** vía Git (**L-GIT**) |
| `action:execute-process` → seal-capsules | sí — post-forja (**L-CAPSULE**) |
| entity-manager mutando genoma ajeno / taxonomía | **no** — 0 DA-2 indebido |

**Prohibido:** reabrir `contract.rs` 1.1.0; habilitar `query_atoms` en `CapsuleCognitiveMemoryPort` de cierre; tocar slugs QA `memory-query`/`memory-maintain`; TODOs bajo `docs/todos/` (solo Cumulo / `Kaizen_Alert_Required`); rutas absolutas host en fragmentos; `--workspace` en `release`.

---

## Fases declarativas

```yaml
phases:
  - name: "T0 bounded_agent_memory module"
    intent: "Presupuesto fijo 4/800; normalización provenance; Inject/Abstain; tests mock."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T1 phase eligibility + Tekton skip"
    intent: "is_memory_query_phase; oráculo AC-4 sin query en execution/tekton."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T2 runtime prompt hook"
    intent: "kalma2-agent-runtime-cursor: query pre-build_prompt + bloque opcional."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T3 productive atoms.query binding"
    intent: "Lectura vía CognitiveMemoryPort/atoms.query; 0 stub proyección; fail-soft."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T4 Verify AC + capsules"
    intent: "AC-1…5: tests, seal, verify-compiled-capsules, DCC, docs forja."
    delegates_to: ["skill:shell-executor", "skill:filesystem-manager", "skill:git-manager", "action:execute-process"]
```

---

## T0 — Módulo `bounded_agent_memory` (**AC-1** / **AC-2** / **AC-3** / **L-BUDGET** / **L-THRESHOLD** / **L-PROVENANCE**)

| # | Entregable | Detalle |
|---|------------|---------|
| T0.1 | `bounded_agent_memory.rs` + export | Constantes `top_k=4`, `max_tokens=800`, `max_results=4`; `BoundedMemoryOutcome::{Inject,Abstain}`; `try_format_fragment` según `spec.md` §6 |
| T0.2 | Query vía trait | `query_bounded_atoms(&dyn CognitiveMemoryPort, seed)`; **no** usar `CapsuleCognitiveMemoryPort` |
| T0.3 | Tests `--lib` | Mock: presupuesto respetado; lista vacía → Abstain; átomo sin anclas → excluido; fragmento con tres campos provenance; 0 abs host; `file_name.len() <= 128` B (`ecryptfs`) |

**Commit** (`git-manager`): `feat(engine): bounded agent memory query gate and provenance`.

---

## T1 — Elegibilidad de fase + Tekton skip (**AC-4** / **L-PHASES** / **L-TEKTON**)

| # | Entregable | Detalle |
|---|------------|---------|
| T1.1 | `is_memory_query_phase` | true solo Mayeuta/Dédalo/Argos (stabilization/design/verification) |
| T1.2 | Integración `agent_runtime` | Si se enriquece payload: **nunca** en camino Tekton; flag `memory_query_skipped` cuando skip |
| T1.3 | Oráculo AC-4 | Test/assert: ejecución Tekton no invoca `query_atoms` / `query_bounded_atoms` |

**Commit:** `feat(engine): skip cognitive memory query on tekton execution`.

---

## T2 — Hook prótesis Cursor (**AC-1** / **AC-2** / **L-HOOK** / **L-ABSTAIN**)

| # | Entregable | Detalle |
|---|------------|---------|
| T2.1 | `run_agent_phase` | Tras Evidence Bridge (si aplica), antes de `build_prompt`: consulta acotada si elegible |
| T2.2 | `build_prompt` | Sección `## Bounded Cognitive Memory` solo si hay fragmentos; omitir por completo si Abstain |
| T2.3 | Paridad Tekton | Reutilizar / alinear `is_tekton_execution_phase` — 0 llamadas |
| T2.4 | Smoke ligero | Fixture doc mayeuta/dedalo/argos vs tekton (sin Cursor live si no hay harness); al menos unit del formateador Python o delegación al outcome Rust |

**Commit:** `feat(runtime): inject bounded cognitive memory into agent prompts`.

---

## T3 — Binding productivo `atoms.query` (**L-PORT** / **L-DA2**)

| # | Entregable | Detalle |
|---|------------|---------|
| T3.1 | Camino lectura | Envelope JSON `atoms.query` / DI port — espejo upsert AUT-305; `repository_path` relativo |
| T3.2 | Estrategia query | Preferir filtro-only acotado (`status=active`, presupuestos fijos) según `spec.md` §4.1; documentar en `implementation.md` la estrategia final |
| T3.3 | Fail-soft | Error de cápsula/puerto → Abstain + log/flag; no tumbar fase |
| T3.4 | Contraste | Dejar stub de proyección **sin** implementar query (sigue InvalidRequest) |

**Commit:** `feat(engine): wire atoms.query for bounded agent memory reads`.

---

## T4 — Verificación AC + cápsulas (**AC-5** / **L-CAPSULE**)

| # | Hecho | Verificación |
|---|--------|----------------|
| T4.1 | Congelar código + `--lib` | `cargo clippy` / `cargo test --lib` en `-p execute-process` (y deps tocadas) **antes** de `release` `-p` |
| T4.2 | Release selectivo | `CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p <pkgs_stale>`; **PROHIBIDO `--workspace`** |
| T4.3 | Seal pre-suite | `execute-process --seal-capsules --inputs '<JSON inline>'` (`write_genome: false`, `write_witness: true`; **nunca** ruta de fichero) |
| T4.4 | KA-TOR-01 | `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json` — `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (**sin** número mágico de binarios) |
| T4.5 | `--lib` final + DCC | Pasada post-sellado + `bash SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh` → log bajo `persist_ref` |
| T4.6 | Docs y coherencia | `implementation.md`, `execution.md` (**NO** literales prohibidos/descartados de `clarify.md`) y `validacion.md` mapa plano `AC-n: APTO` |

**Commit(s):** cierre verificación / docs vía `skill:git-manager`.

---

## Orden de ejecución Tekton

1. **T0** (módulo + tests mock) → **T1** (elegibilidad + oráculo Tekton).
2. **T2** (hook prótesis) en paralelo o tras T1.
3. **T3** (binding productivo) tras T0 (necesita API outcome).
4. **T4** congelación `--lib` → build `-p` release → seal → KA-TOR-01 → DCC → docs.

### Secuencia de build obligatoria (T4 — sin `--workspace`)

1. **Congelar y validar debug:** clippy + `--lib` en paquetes tocados (`file_name.len() <= 128` B).
2. **Detectar stale:** `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa verify-compiled-capsules --json`.
3. **Release solo `-p` afectados** — PROHIBIDO `--workspace`.
4. **Resellar** con JSON inline (`write_genome: false`, `write_witness: true`).
5. **KA-TOR-01** — igualdad binarios/crates; stale/missing 0; success true.
6. **`--lib` post-seal + DCC** — evidencia bajo `docs/features/bounded-agent-memory-query/`.
7. **Coherencia:** `execution.md` sin literales prohibidos; `validacion.md` `AC-1: APTO` … `AC-5: APTO`.

No adelantar AUT-306 ni MEM-02…04. No materializar KM en `docs/todos/`.

## Criterios de salida del blueprint

- AC-1…AC-5 según `spec.md` / `objectives.md`.
- Laudos L-MISSION, L-PHASES, L-BUDGET, L-ABSTAIN, L-PROVENANCE, L-TEKTON, L-PORT, L-HOOK, L-THRESHOLD, L-CAPSULE, L-DA2, L-DEP, L-SCOPE, L-TRACKER, L-GIT respetados.
- Sin Kaizen TODOs desde Tekton.
- Tracker: **AUT-307** / documento **PBI-MEM2-04**.

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| Usar stub de proyección para query | Camino `atoms.query` / DI distinto; T3 contraste (**L-PORT**) |
| Contaminar Tekton “por simetría” | Skip duro + oráculo AC-4 (**L-TEKTON**) |
| Bloque vacío / placeholder | Abstain omite sección (**L-ABSTAIN**) |
| AUT-305 sin `source_uri` literal | Normalización §6 en formateador; no reabrir proyectores (**L-SCOPE**) |
| Satélite exige `trust_tier` en híbrida | Estrategia filtro-only §4.1 (**L-BUDGET**) |
| Fallo I/O tumba fase | Fail-soft → Abstain |
| Capsule count al tocar engine | Invariante igualdad; sin número mágico (**L-CAPSULE**) |
| Abs host en excerpt | Gate DA-2 descarta átomo |
| Acrecer AUT-306 / MEM-02…04 | Abort scope creep (**L-SCOPE**) |
