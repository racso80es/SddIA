---
feature_name: aut-305-memory-projectors
created: "2026-12-20"
updated: "2026-12-20"
process: feature
branch_name: feat/aut-305-memory-projectors
persist_ref: docs/features/aut-305-memory-projectors
pbi_ref: AUT-305
document_id: PBI-MEM2-03
execution_id: "dee3b5b7-5dab-4f65-afb4-5c33df003cff"
refinement_execution_id: "d6df734e-97a5-4b77-9fb9-329e950a413b"
norm_ref: features-documentation-pattern
agent_planificador: dedalo
target_executor: tekton
phase: diseno-blueprint
status: blueprint-ready
phases:
  - id: T0-native-projector-module
    status: done
    intent: Módulo memory_atom_project + store_key relativa + mapeo Recovered→episodic_memory
  - id: T1-coactivation-capability
    status: done
    intent: PassiveCoactivationSnapshot → capability_usage sin telemetría nueva
  - id: T2-close-hook
    status: done
    intent: Hook fail-soft post-aggregate_execution_terminal en residual_runner/executor
  - id: T3-sw-memory-projector
    status: done
    intent: Crate sw-memory-projector fuera de sddia-core con literales opacos SE
  - id: T4-lib-oracles
    status: done
    intent: Suites --lib con InMemoryMemoryMock; guarda AC-3/AC-5
  - id: T5-verify-ac-capsules
    status: done
    intent: clippy/tests/release selectivo, seal, KA-TOR, DCC, docs forja
rbac_ok: true
scope: "Proyectores nativo+SE vía CognitiveMemoryPort 1.1.0; sin M4 ni MEM-02…05 ni tipos SE en core"
tracker_channel: ".SddIA/state/tracker-outbound/AUT-305.jsonl"
---

# Plan / Blueprint — aut-305-memory-projectors

Blueprint ejecutable para **Tekton**. Entrada: `objectives.md`, `clarify.md` (L-*), `spec.md` v1.0.0 (**AUT-305** / **PBI-MEM2-03**).

`target_executor_rbac.allowed_policies` esperadas: `filesystem-ops`, `source-control`, `quality-assurance` (y `system-operations` si el host lo exige para shell).

## Viabilidad RBAC

| Cápsula | ¿Permitida? |
|---------|-------------|
| `skill:filesystem-manager` | sí |
| `skill:shell-executor` | sí (`cargo test/clippy/build` selectivo) |
| `skill:git-manager` | sí — **única** vía Git (**L-GIT**) |
| `action:execute-process` → seal-capsules | sí — post-forja (**L-CAPSULE**) |
| entity-manager mutando evolution/genoma ajeno / taxonomía | **no** — 0 DA-2 indebido |

**Prohibido:** añadir tipos `software-engineering` a `sddia-core`; abrir LanceDB en `--lib` de proyectores; TODOs bajo `docs/todos/` (solo Cumulo / `Kaizen_Alert_Required`); mutar contrato 1.1.0 / `evolution.lance`; “arreglar” VMI `store_path` en este corte; compilar `--workspace` en `release`; M4; MEM-02…05.

---

## Fases declarativas

```yaml
phases:
  - name: "T0 Native projector module"
    intent: "memory_atom_project: store_key relativa + Recovered→episodic_memory vía CognitiveMemoryPort."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T1 Coactivation capability_usage"
    intent: "PassiveCoactivationSnapshot desde phase_reports/receipts/di_binding → capability_usage."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T2 Close hook"
    intent: "run_close_projections fail-soft tras aggregate_execution_terminal."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T3 sw-memory-projector"
    intent: "Crate SE opaco + wiring execute-process; 0 tipos en core."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T4 Lib oracles"
    intent: "--lib mock lineage + coact + SE + store_key; sin LanceDB."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T5 Verify AC + capsules"
    intent: "AC-1…6: tests, seal, verify-compiled-capsules, DCC, docs forja."
    delegates_to: ["skill:shell-executor", "skill:filesystem-manager", "skill:git-manager", "action:execute-process"]
```

---

## T0 — Módulo nativo episodios (**AC-1** / **AC-5** / **L-NATIVE** / **L-PATH**)

| # | Entregable | Detalle |
|---|------------|---------|
| T0.1 | `memory_atom_project.rs` | Constantes `NS_NATIVE`, `COLL_EPISODIC`; `relative_lancedb_store_key`; mapeo `AnomalyRecord` recovered → `MemoryAtom`; `project_recovered_anomalies(port, anomalies, store_key)` |
| T0.2 | Lectura store | Usar `AnomalyStorePort::list_anomalies` + filtro `AnomalyStatus::Recovered` (sin mutar puerto) |
| T0.3 | Puerto | Solo `CognitiveMemoryPort::upsert_atom`; payload con `store_key` relativa |
| T0.4 | Compilar | `cargo test --manifest-path SddIA/Cargo.toml -p execute-process --lib` (casos T0 pueden aterrizar en T4) |

**Commit** (`git-manager`): `feat(execute-process): project recovered anomalies to episodic_memory atoms`.

---

## T1 — Co-activación pasiva (**AC-2** / **L-COACT**)

| # | Entregable | Detalle |
|---|------------|---------|
| T1.1 | Snapshot | `PassiveCoactivationSnapshot` + builder desde `phase_reports` / `telemetry_receipts` / `di_binding` (kinds `capsule`\|`contract`\|`file`) |
| T1.2 | Proyección | `project_passive_coactivation` → `collection=capability_usage`; omitir identidades vacías |
| T1.3 | Paths en file | Solo paths relativos; strip/reject absolutas (**L-PATH**) |

**Commit:** `feat(execute-process): project passive coactivation to capability_usage atoms`.

---

## T2 — Hook de cierre (**L-NATIVE** / **L-COACT**)

| # | Entregable | Detalle |
|---|------------|---------|
| T2.1 | `run_close_projections` | Orquesta T0+T1(+T3 si perfil SE); fail-soft |
| T2.2 | `residual_runner` | Tras `aggregate_execution_terminal`, antes de thermodynamic |
| T2.3 | Espejo `executor` | Misma llamada en cierres genéricos equivalentes |
| T2.4 | Binding prod | Inyectar `Arc<dyn CognitiveMemoryPort>` (adapter átomos); tests usan mock |

**Commit:** `feat(execute-process): wire memory atom projections at execution close`.

---

## T3 — Crate `sw-memory-projector` (**AC-3** / **L-DOMAIN** / **L-OPAQUE**)

| # | Entregable | Detalle |
|---|------------|---------|
| T3.1 | Scaffold | `…/crates/sw-memory-projector/` + `Cargo.toml` package `sw-memory-projector` |
| T3.2 | API | `project_software_engineering_atoms(port, inputs)` con literales `DOMAIN_SE` / `NS_SE` |
| T3.3 | Workspace | Miembro `SddIA/Cargo.toml`; dep en `execute-process` |
| T3.4 | Guarda AC-3 | Test/script: `sddia-core` sin tipos SE nuevos; string dominio solo en crate SE |
| T3.5 | Hook condicional | Invocar desde `run_close_projections` cuando `domain_profile` / codex SE aplique |

**Commit:** `feat(se): add sw-memory-projector opaque cognitive memory bridge`.

---

## T4 — Oráculos `--lib` (**AC-4** / **AC-1…5** / **L-MOCK**)

| # | Entregable | Detalle |
|---|------------|---------|
| T4.1 | Episodios | Recovered→upsert; reemisión→`superseded_by`; non-recovered skip |
| T4.2 | Co-activación | Tres kinds → `capability_usage`; identidad vacía omitida |
| T4.3 | SE | Upsert con `domain=software-engineering` vía mock |
| T4.4 | Paths | `store_key` relativa; fixture sin absolutas; `file_name.len() <= 128` B |
| T4.5 | Verde | `cargo test --manifest-path SddIA/Cargo.toml -p execute-process -p sw-memory-projector --lib` |

**Commit:** `test(memory): lib oracles for native and SE memory projectors`.

---

## T5 — Verificación AC + cápsulas (**AC-6** / **L-CAPSULE**)

| # | Hecho | Verificación |
|---|--------|----------------|
| T5.1 | Congelar + `--lib` | `cargo clippy` y `cargo test --lib` en `-p execute-process -p sw-memory-projector` (+ `sddia-core` si tocado) **antes** de `release` |
| T5.2 | Release selectivo | `CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p <pkgs_stale>`; **PROHIBIDO `--workspace`** |
| T5.3 | Seal pre-suite | `execute-process --seal-capsules --inputs '<JSON inline>'` (`write_genome: false`, `write_witness: true`; **nunca** ruta de fichero) |
| T5.4 | KA-TOR-01 | `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json` — `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |
| T5.5 | `--lib` final + DCC | Pasada `--lib` post-sellado + `bash SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh` → evidencia bajo `persist_ref` |
| T5.6 | Docs | `implementation.md`, `execution.md` (sin literales prohibidos de clarify), `validacion.md` mapa plano `AC-n: APTO` |

**Commit(s):** cierre verificación / docs vía `skill:git-manager`.

---

## Orden de ejecución Tekton

1. **T0 → T1** (proyección pura testeable con mock).
2. **T3** (crate SE) puede ir en paralelo tras T0 o justo antes del wiring.
3. **T2** (hook) cuando T0+T1(+T3) compilan.
4. **T4** oráculos `--lib` consolidados.
5. **T5** congelación → build `-p` release → seal → KA-TOR → DCC → docs.

### Secuencia de build obligatoria (T5 — sin `--workspace`)

> Añadir crate + tocar `execute-process` invalida binarios stale. **Congelar código y pasar `--lib` antes de `release`.** **PROHIBIDO `--workspace`.**

1. **Debug:**
   - `cargo clippy --manifest-path SddIA/Cargo.toml -p execute-process -p sw-memory-projector --all-targets -- -D warnings`
   - `cargo test --manifest-path SddIA/Cargo.toml -p execute-process -p sw-memory-projector --lib`
2. **Detectar stale:** `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa verify-compiled-capsules --json`
3. **Release selectivo:** `CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p <pkg_…>`
4. **Resellar** con JSON inline (`write_genome: false`, `write_witness: true`).
5. **KA-TOR-01** — invariante igualdad; sin número mágico de binarios.
6. **`--lib` post-seal + DCC** — log bajo `docs/features/aut-305-memory-projectors/`.
7. **Docs:** `execution.md` sin literales bloqueantes; `validacion.md` `AC-1: APTO` … `AC-6: APTO`.

No adelantar M4 ni MEM-02…05. No materializar KM en `docs/todos/`.

## Criterios de salida del blueprint

- AC-1…AC-6 según `spec.md` / `objectives.md`.
- Laudos L-NATIVE, L-COACT, L-DOMAIN, L-OPAQUE, L-PORT, L-MOCK, L-PATH, L-CAPSULE, L-DEP, L-SCOPE, L-TRACKER, L-GIT respetados.
- Sin Kaizen TODOs desde Tekton.
- Tracker: **AUT-305** / documento **PBI-MEM2-03**.

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| Inventar telemetría de co-activación | Solo snapshot de artefactos ya materializados (**L-COACT**) |
| Contaminar Shared Kernel con tipos SE | Crate `sw-memory-projector` + guarda AC-3 (**L-OPAQUE**) |
| Abrir LanceDB en `--lib` | Solo `InMemoryMemoryMock` (**L-MOCK**) |
| Filtrar “convergida” mal | Canonical = `AnomalyStatus::Recovered` |
| Propagar absolutas (patrón VMI) | Helper `relative_lancedb_store_key`; asserts AC-5; VMI fuera de alcance |
| Fallo de proyección tumba cierre | Fail-soft post-veredicto (**T2**) |
| Capsule count al añadir crate | Invariante igualdad; sin número mágico (**L-CAPSULE**) |
| Acrecer MEM-02…05 / fix VMI | Abort scope creep (**L-SCOPE**) |
