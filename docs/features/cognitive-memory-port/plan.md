---
feature_name: cognitive-memory-port
created: "2026-12-19"
updated: "2026-12-19"
process: feature
branch_name: feat/cognitive-memory-port
persist_ref: docs/features/cognitive-memory-port
pbi_ref: AUT-298
document_id: PBI-MEM-01
execution_id: "dd88612e-8cc1-4edf-9895-793ee7cb3f78"
refinement_execution_id: "c032a0a7-5407-47a7-8500-d18be5c27168"
norm_ref: features-documentation-pattern
agent_planificador: dedalo
target_executor: tekton
phase: ide-implementation
status: ready-for-resume
phases:
  - id: T0-scaffold-contract-error
    status: done
    intent: Scaffold contract + error + version_gate
  - id: T1-port-mock
    status: done
    intent: CognitiveMemoryPort + InMemoryMemoryMock
  - id: T2-contract-suite
    status: done
    intent: run_cognitive_memory_contract_suite verde
  - id: T3-memory-di-factory
    status: done
    intent: MemoryDiFactory kernel-safe
  - id: T4-reexport-mod
    status: done
    intent: pub mod cognitive_memory en ports/mod.rs
  - id: T5-verify-ac-capsules
    status: done
    intent: clippy, tests, release -p, seal, KA-TOR, DCC suite
rbac_ok: true
scope: "CognitiveMemoryPort DOMAIN_BLIND — módulo ports + mock + suite + MemoryDiFactory"
tracker_channel: ".SddIA/state/tracker-outbound/AUT-298.jsonl"
---

# Plan / Blueprint — cognitive-memory-port

Blueprint ejecutable para **Tekton**. Entrada: `objectives.md`, `clarify.md` (L-*), `spec.md` v1.0.0 (**AUT-298** / **PBI-MEM-01**).

`target_executor_rbac.allowed_policies` esperadas: `filesystem-ops`, `source-control`, `quality-assurance` (y `system-operations` si el host lo exige para shell).

## Viabilidad RBAC

| Cápsula | ¿Permitida? |
|---------|-------------|
| `skill:filesystem-manager` | sí |
| `skill:shell-executor` | sí (`cargo test -p sddia-core`, `cargo tree`) |
| `skill:git-manager` | sí — **única** vía Git (**L-GIT**) |
| `action:execute-process` → entity-manager | **no usar** — 0 DA-2 (**L-CRATE**) |

**Prohibido:** TODOs bajo `docs/todos/` (solo Cumulo / `Kaizen_Alert_Required`).

---

## Fases declarativas

```yaml
phases:
  - name: "T0 Scaffold contract + error"
    intent: "Crear módulo cognitive_memory con TrustTier, MemoryAtom, QueryBudget, errores y CONTRACT_*."
    delegates_to: ["skill:filesystem-manager"]
  - name: "T1 Port + InMemoryMemoryMock"
    intent: "Trait CognitiveMemoryPort Send+Sync y mock sin I/O."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T2 Contract suite"
    intent: "run_cognitive_memory_contract_suite verde sobre el mock."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T3 MemoryDiFactory"
    intent: "Factory kernel-safe con rol test + version_gate; tests resolve/mismatch."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T4 Reexport ports/mod.rs"
    intent: "pub mod cognitive_memory + reexport; sin tocar sddia-io ni core/memory."
    delegates_to: ["skill:filesystem-manager"]
  - name: "T5 Verificación AC + cápsulas"
    intent: "AC-1…4: tests, deps limpias, sddia-io sin diff, invariante cápsulas, docs forja."
    delegates_to: ["skill:shell-executor", "skill:filesystem-manager", "skill:git-manager"]
```

---

## T0 — Scaffold contract + error

| # | Entregable | Detalle |
|---|------------|---------|
| T0.1 | `cognitive_memory/mod.rs` | Declara submódulos; `pub use` internos |
| T0.2 | `contract.rs` | `TrustTier` (3 literales serde snake_case), `MemoryAtom`, `QueryBudget`, req/resp, `CONTRACT_ID/VERSION`, `REQUIRED_CONTRACT_RANGE` |
| T0.3 | `error.rs` | `CognitiveMemoryError` + helper `version_mismatch` |
| T0.4 | `version_gate.rs` | Gate SemVer local (paridad event_manager; sin importar LanceDB) |

**Salida:** tipos compilables. **Commit** (`git-manager`): `feat(core): scaffold CognitiveMemoryPort contract types`.

---

## T1 — Port + mock

| # | Entregable | Detalle |
|---|------------|---------|
| T1.1 | `port.rs` | Trait `CognitiveMemoryPort: Send + Sync` — ops §4.6 spec |
| T1.2 | `memory_mock.rs` | `InMemoryMemoryMock` + fault injection write; cero FS/red |
| T1.3 | Validaciones | `id`/`namespace` no vacíos; `max_results > 0`; trust cerrado |

**Commit:** `feat(core): add CognitiveMemoryPort trait and InMemoryMemoryMock`.

---

## T2 — Contract suite

| # | Entregable | Detalle |
|---|------------|---------|
| T2.1 | `contract_suite.rs` | Casos handshake, upsert/get, trust cerrado, query budget, delete |
| T2.2 | Test | `suite_passes_on_memory_mock` |
| T2.3 | `cargo test -p sddia-core` | Verde en suite (**AC-2**) |

**Commit:** `test(core): cognitive memory contract suite on mock`.

---

## T3 — MemoryDiFactory

| # | Entregable | Detalle |
|---|------------|---------|
| T3.1 | `memory_factory.rs` | `MemoryDiFactory`, `BindingRole`, `with_test_role_defaults`, `resolve` |
| T3.2 | Tests | Rol `test` OK; MAJOR mismatch → `ContractVersionMismatch` |
| T3.3 | Invariante deps | Confirmar `Cargo.toml` sin `lancedb`/`arrow`/`tokio` (**AC-3**) |

**Commit:** `feat(core): MemoryDiFactory kernel-safe for cognitive memory`.

---

## T4 — Reexport

| # | Entregable | Detalle |
|---|------------|---------|
| T4.1 | `ports/mod.rs` | `pub mod cognitive_memory;` + `pub use cognitive_memory::*;` |
| T4.2 | Guardas | **No** editar `sddia-io`, `core/memory`, adapters LanceDB, genoma |

**Commit:** `feat(core): export cognitive_memory port from sddia-core`.

---

## T5 — Verificación AC + cápsulas

| # | Hecho | Verificación |
|---|--------|----------------|
| T5.1 | AC-1…3 | `cargo test -p sddia-core` + assert deps |
| T5.2 | AC-4 IO | Evidencia `sddia-io` sin diff en el PR |
| T5.3 | AC-4 cápsulas | Oráculo `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (sin crate nuevo → conteos estables) |
| T5.4 | AC-4 DA-2 | 0 llamadas entity-manager / mutación genoma |
| T5.5 | Docs forja | `implementation.md` + `execution.md` |

**Commit(s):** cierre verificación; Git solo `skill:git-manager`.

---

## Orden de ejecución Tekton

1. T0 → T1 → T2 (contrato usable + suite).
2. T3 (factory) → T4 (export).
3. T5 (aduana AC + cápsulas + docs).

### Secuencia T5 — compilación selectiva, resellado y suite (sin `--workspace`)

1. `cargo clippy --manifest-path SddIA/Cargo.toml -p sddia-core --all-targets -- -D warnings`
2. `cargo test --manifest-path SddIA/Cargo.toml -p sddia-core --lib`
3. Congelar código; listar paquetes dependientes de `sddia-core` con `cargo metadata --manifest-path SddIA/Cargo.toml --no-deps` (vía `python3`) si `KA-TOR-01` marca `stale`
4. `CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p <pkg> …` solo en paquetes afectados (**prohibido** `cargo build --workspace`)
5. `execute-process --seal-capsules --inputs '<JSON>'` con clave `"names"`, `"write_genome": false`, `"write_witness": true` para cada cápsula afectada (incl. `sddia-qa`, `sw-cycle-persist-capsule` si aplican) **antes** de `--lib` de `execute-process` (si aplica) y de `run-dcc-pre-pr-validation-suite.sh`
6. `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json` — invariante `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`
7. `bash SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh` — registrar salida en `docs/features/cognitive-memory-port/oracle-green.log`

No cablear adapters ni tocar `sddia-io`. No adelantar MEM-02…05.

## Criterios de salida del blueprint

- AC-1…AC-4 según `spec.md` / `objectives.md`.
- Laudos L-DOMAIN, L-ATOM, L-BUDGET, L-ERR, L-MIRROR, L-MOCK, L-FACTORY, L-KERNEL, L-IO, L-CAPSULE, L-SCOPE, L-CRATE, L-TRACKER, L-GIT respetados.
- Sin Kaizen TODOs desde Tekton.
- Tracker: **AUT-298** / documento **PBI-MEM-01**.

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| Contaminar kernel con embeddings/`VectorStore` | Payload JSON opaco; sin campo embedding de primer nivel (**L-KERNEL**) |
| Arrastrar deps pesadas vía factory | Solo builders; grep Cargo (**L-FACTORY**) |
| Acrecer MEM-02…05 | Fuera explícito en spec §10; Tekton aborta scope creep |
| Diff accidental `sddia-io` | Diff gate en T5; revert inmediato |
| Suite con I/O oculto | Prohibir tempfile/fs en mock/suite; review T2 |
