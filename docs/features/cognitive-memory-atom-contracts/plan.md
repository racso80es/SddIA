---
feature_name: cognitive-memory-atom-contracts
created: "2026-12-20"
updated: "2026-12-20"
process: feature
branch_name: feat/cognitive-memory-atom-contracts
persist_ref: docs/features/cognitive-memory-atom-contracts
pbi_ref: AUT-303
document_id: PBI-MEM2-01
execution_id: "047370a6-c2b1-4cbf-ab86-157ac81fda45"
refinement_execution_id: "4e130896-d1fd-4ab8-84ce-4fe9426c2a9f"
norm_ref: features-documentation-pattern
agent_planificador: dedalo
target_executor: tekton
phase: ide-implementation
status: ide-complete
phases:
  - id: T0-kernel-dto-1-1-0
    status: done
    intent: Extender contract MemoryAtom/QueryBudget/UpsertAtomResult a 1.1.0 aditivo
  - id: T1-mock-suite-lineage
    status: done
    intent: Mock lineage + filtros + presupuestos; suite M2/M3 verde
  - id: T2-lancedb-atoms-repo
    status: done
    intent: Crate memory_atoms + híbrida pre-KNN + upsert superseded_by
  - id: T3-satellite-atoms-ops
    status: done
    intent: Despacho atoms.* en lancedb-memory-adapter + paths relativos
  - id: T4-evolution-isolation
    status: done
    intent: Guard AC-3 evolution_schema intacto + tabla distinta
  - id: T5-verify-ac-capsules
    status: done
    intent: clippy/tests/release selectivo, seal, KA-TOR, DCC, docs forja
rbac_ok: true
scope: "CognitiveMemory 1.1.0 + lancedb_atoms_repo + atoms.* satélite; sin M4 ni MEM-02…05"
tracker_channel: ".SddIA/state/tracker-outbound/AUT-303.jsonl"
---

# Plan / Blueprint — cognitive-memory-atom-contracts

Blueprint ejecutable para **Tekton**. Entrada: `objectives.md`, `clarify.md` (L-*), `spec.md` v1.1.0 (**AUT-303** / **PBI-MEM2-01**).

`target_executor_rbac.allowed_policies` esperadas: `filesystem-ops`, `source-control`, `quality-assurance` (y `system-operations` si el host lo exige para shell).

## Viabilidad RBAC

| Cápsula | ¿Permitida? |
|---------|-------------|
| `skill:filesystem-manager` | sí |
| `skill:shell-executor` | sí (`cargo test/clippy/build` selectivo) |
| `skill:git-manager` | sí — **única** vía Git (**L-GIT**) |
| `action:execute-process` → seal-capsules | sí — post-forja (**L-CAPSULE**) |
| entity-manager mutando evolution/genoma ajeno / taxonomía | **no** — 0 DA-2 indebido |

**Prohibido:** tocar `SddIA/sddia-io/` (frontera de crates); añadir `lancedb`, `arrow` o `tokio` a `SddIA/sddia-core/Cargo.toml`; usar `pub use *` en `cognitive_memory/mod.rs`; introducir campos específicos de software en el puerto (`DOMAIN_BLIND`); TODOs bajo `docs/todos/` (solo Cumulo / `Kaizen_Alert_Required`); tocar `evolution_schema` / `evolution.lance`; compilar `--workspace` en `release`; M4; MEM-02…05.

---

## Fases declarativas

```yaml
phases:
  - name: "T0 Kernel DTO 1.1.0"
    intent: "Campos aditivos MemoryAtom/QueryBudget/QueryAtomsRequest/UpsertAtomResult; CONTRACT_VERSION 1.1.0; range ^1.0.0."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T1 Mock + suite lineage"
    intent: "Upsert superseded_by + filtros/presupuestos en mock; suite verde sin I/O."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T2 lancedb_atoms_repo"
    intent: "Crate TABLE memory_atoms; híbrida only_if→KNN; upsert lineage."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T3 Satellite atoms.*"
    intent: "Ops atoms.* + dep Cargo; cumulo paths relativos; tests fixture."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T4 Evolution isolation"
    intent: "Assert evolution_schema sin diff; cero writes a tabla evolution."
    delegates_to: ["skill:shell-executor", "skill:filesystem-manager"]
  - name: "T5 Verify AC + capsules"
    intent: "AC-1…6: tests, seal, verify-compiled-capsules, DCC, docs forja."
    delegates_to: ["skill:shell-executor", "skill:filesystem-manager", "skill:git-manager", "action:execute-process"]
```

---

## T0 — Kernel DTO 1.1.0 (**L-SEMVER** / **L-ATOM** / **L-BUDGET**)

| # | Entregable | Detalle |
|---|------------|---------|
| T0.1 | `mod.rs` + `contract.rs` | En `mod.rs`: estructura **`pub mod` sin `pub use *`** (`0` wildcards). En `contract.rs`: campos Option `DOMAIN_BLIND` (`domain`, `collection`, `status`, `superseded_by`, `top_k`, `max_tokens`; **`0` campos específicos de software**); helpers `logical_atom_id` / `effective_status`; validaciones `top_k`/`max_tokens`/`status` |
| T0.2 | Versión y deps | `CONTRACT_VERSION = "1.1.0"`; `REQUIRED_CONTRACT_RANGE = "^1.0.0"`; verificar **`0` dependencias `lancedb`, `arrow` ni `tokio` en `SddIA/sddia-core/Cargo.toml`** y **`0` cambios en `SddIA/sddia-io/`** |
| T0.3 | Compilar | `cargo test --manifest-path SddIA/Cargo.toml -p sddia-core --lib` (suite previa puede fallar hasta T1 — o ajustar mínimo) |

**Commit** (`git-manager`): `feat(core): additive CognitiveMemory contract 1.1.0 fields`.

---

## T1 — Mock + suite (**AC-2** / **AC-4** / **L-MOCK**)

| # | Entregable | Detalle |
|---|------------|---------|
| T1.1 | `memory_mock.rs` | Algoritmo upsert §5; filtros domain/collection/status; top_k/max_tokens §4.5 |
| T1.2 | `contract_suite.rs` | Casos lineage + idempotencia + presupuestos + handshake 1.1.0 |
| T1.3 | Verde | `cargo test --manifest-path SddIA/Cargo.toml -p sddia-core --lib` |

**Commit:** `feat(core): memory mock lineage and hybrid budget filters`.

---

## T2 — Crate `lancedb_atoms_repo` (**AC-1** / **AC-3** / **L-TABLE** / **L-HYBRID**)

| # | Entregable | Detalle |
|---|------------|---------|
| T2.1 | Scaffold | `SddIA/infrastructure/adapters/lancedb_atoms_repo/` + `Cargo.toml` package `sddia-infrastructure-lancedb-atoms` |
| T2.2 | Schema | `TABLE_MEMORY_ATOMS = "memory_atoms"` + `memory_atoms_schema()` §7.1 |
| T2.3 | Adapter M2+M3 | `open`/`ensure_table`; **M3** upsert idempotente por `atom_id` escribiendo `superseded_by` y conservando anterior (no merge ciego por id); **M2** `query_atoms` filtro-only + híbrida `only_if` (`namespace`, `domain`, `collection`, `status` activo, `trust_tier`) → `nearest_to` con presupuesto `top_k`/`max_tokens` |
| T2.4 | Tests `--lib` | Roundtrip, `superseded_by`, `trust_tier` obligatorio, `top_k`/`max_tokens`, tabla ≠ `evolution`; garantizar **`file_name.len() <= 128` B (`ecryptfs`)** en todos los nombres de fichero/fixtures de test |
| T2.5 | Workspace | Miembro en `SddIA/Cargo.toml`; ficha `lancedb-atoms-repo.md`; fila `adapters/index.md` |

**Commit:** `feat(infra): lancedb memory_atoms adapter with hybrid query`.

Espejo estructural: preferences/thought (runtime tokio OnceLock, LocalHashingEmbedder, cumulo URI). **Diferencia:** filtro duro **antes** del KNN.

---

## T3 — Satélite `atoms.*` (**AC-5** / **L-SAT** / **L-PATH**)

| # | Entregable | Detalle |
|---|------------|---------|
| T3.1 | Dep | `lancedb-memory-adapter/Cargo.toml` → crate átomos (+ `sddia-core` si hace falta tipar req) |
| T3.2 | Ops | `atoms.handshake_version` / `upsert` / `get` / `query` / `delete` en `main.rs` |
| T3.3 | Paths | Reutilizar `resolve_lancedb_path`; resultados con `table: "memory_atoms"`; 0 absolutas host |
| T3.4 | Tests `--lib` | Fixture `cumulo.paths.json` relativo; roundtrip upsert→query→supersede; nombres de archivo/fixtures con **`file_name.len() <= 128` B (`ecryptfs`)** |

**Commit:** `feat(tools): expose atoms.* ops on lancedb-memory-adapter`.

---

## T4 — Aislamiento evolution y frontera de crates (**AC-3**)

| # | Entregable | Detalle |
|---|------------|---------|
| T4.1 | Diff gate | Confirmar **cero** cambios productivos en `lancedb_evolution_repo` (`evolution_schema` / `evolution.lance` / upsert / knn) y **cero** cambios en `SddIA/sddia-io/` |
| T4.2 | Guardias core | Confirmar `0` `pub use *` en `SddIA/sddia-core/src/ports/cognitive_memory/mod.rs`, `0` campos específicos de software (`DOMAIN_BLIND`), y `0` deps `lancedb`/`arrow`/`tokio` en `SddIA/sddia-core/Cargo.toml` |
| T4.3 | Oráculo tabla | Test o assert: ops átomos operan sobre `TABLE_MEMORY_ATOMS` y no listan/escriben `TABLE_EVOLUTION`; tests `lancedb_evolution_repo` existentes en verde |

Sin commit si no hay diff; si hay test de guarda en atoms repo, va en T2/T4.

---

## T5 — Verificación AC + cápsulas (**AC-6** / **L-CAPSULE**)

| # | Hecho | Verificación |
|---|--------|----------------|
| T5.1 | Congelar código + `--lib` | `cargo clippy` y `cargo test --lib` en `-p sddia-core`, `-p sddia-infrastructure-lancedb-atoms`, `-p lancedb-memory-adapter` (`file_name.len() <= 128` B `ecryptfs`) **antes** de compilar `-p` en `release` |
| T5.2 | Release selectivo | `CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p <pkgs_stale>`; `sddia-core` invalida ~12 binarios `stale` y `lancedb-memory-adapter` tarda ~23 min en `release`; **PROHIBIDO `--workspace`** |
| T5.3 | Seal pre-suite | `execute-process --seal-capsules --inputs '<JSON inline>'` (**nunca ruta de fichero**, `"write_genome": false`, `"write_witness": true`) **antes** de la pasada final `--lib` y de `run-dcc-pre-pr-validation-suite.sh` |
| T5.4 | Invariante KA-TOR-01 | `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json` — `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (**sin** fijar conteo numérico de binarios) |
| T5.5 | `--lib` final + DCC | Pasada `--lib` post-sellado + `bash SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh` → log bajo `persist_ref` |
| T5.6 | Docs y coherencia | `implementation.md`, `execution.md` (**NO citar literales prohibidos ni descartados de `clarify.md`**, `apto_coherence.rs:338-360`) y `validacion.md` en **mapa plano `AC-n: APTO`** |

**Commit(s):** cierre verificación / docs vía `skill:git-manager`.

---

## Orden de ejecución Tekton

1. **T0 → T1** (contrato `DOMAIN_BLIND` `pub mod` sin `pub use *` + suite mock sin I/O).
2. **T2** (persistencia `memory_atoms` M2+M3) → **T3** (satélite `atoms.*`).
3. **T4** (aduana `evolution.lance` + frontera `sddia-io` + deps `sddia-core`) en paralelo o justo tras T2.
4. **T5** congelación `--lib` → build `-p` en `release` → resellado inline → verificación `--lib` + KA-TOR-01 + suite DCC → docs de cierre.

### Secuencia de build obligatoria para la fase IDE (T5 — sin `--workspace`)

> **Aviso de coste:** editar `sddia-core` invalida **~12 binarios `stale`** y `lancedb-memory-adapter` tarda **~23 min** en `release`. Por ello es **obligatorio congelar todo el código y pasar todos los tests `--lib` antes de compilar `-p` en `release`**. **PROHIBIDO `--workspace`**.

1. **Congelar código y validar en debug (`clippy` + `--lib`, `file_name.len() <= 128` B `ecryptfs`):**
   - `cargo clippy --manifest-path SddIA/Cargo.toml -p sddia-core -p sddia-infrastructure-lancedb-atoms -p lancedb-memory-adapter --all-targets -- -D warnings`
   - `cargo test --manifest-path SddIA/Cargo.toml -p sddia-core -p sddia-infrastructure-lancedb-atoms -p lancedb-memory-adapter --lib`
2. **Detectar paquetes `stale` tras congelar código:**
   - `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa verify-compiled-capsules --json`
3. **Compilar en `release` exclusivamente los `-p` afectados (PROHIBIDO `--workspace`):**
   - `CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p <pkg_1> -p <pkg_2> ...`
4. **Resellar cápsulas con JSON inline ANTES de `--lib` final y de `run-dcc-pre-pr-validation-suite.sh`:**
   - `SddIA/target/release/execute-process --seal-capsules --inputs '{"names":[...],"write_genome":false,"write_witness":true}'` (**JSON inline literal; NUNCA ruta de fichero**; `"write_genome": false`, `"write_witness": true`)
5. **Confirmar invariante de cierre KA-TOR-01:**
   - `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa verify-compiled-capsules --json` → exigir `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (sin fijar conteo numérico de binarios)
6. **Pasada `--lib` post-sellado y suite pre-PR DCC:**
   - `cargo test --manifest-path SddIA/Cargo.toml -p sddia-core -p sddia-infrastructure-lancedb-atoms -p lancedb-memory-adapter --lib`
   - `bash SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh` — registrar evidencia bajo `docs/features/cognitive-memory-atom-contracts/`
7. **Coherencia documental de cierre (`apto_coherence.rs:338-360`):**
   - En `execution.md`: **no citar literales prohibidos ni descartados de `clarify.md`**.
   - En `validacion.md`: dejar `checks` como **mapa plano `AC-n: APTO`** (`AC-1: APTO` … `AC-6: APTO`).

No adelantar M4 ni MEM-02…05. No tocar `SddIA/sddia-io/`. No materializar KM en `docs/todos/`.

## Criterios de salida del blueprint

- AC-1…AC-6 según `spec.md` / `objectives.md`.
- Laudos L-SAT, L-ATOM, L-BUDGET, L-HYBRID, L-UPSERT, L-TABLE, L-MOCK, L-PATH, L-SEMVER, L-CAPSULE, L-M4, L-SCOPE, L-TRACKER, L-GIT respetados.
- Sin Kaizen TODOs desde Tekton.
- Tracker: **AUT-303** / documento **PBI-MEM2-01**.

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| Contaminar `evolution.lance` | Tabla `memory_atoms`; T4 diff gate (**L-TABLE**) |
| Romper SemVer / clientes 1.0.0 | Solo Option+default; range `^1.0.0`; bump minor 1.1.0 (**L-SEMVER**) |
| Upsert tipo evolution pisa lineage | Prohibir merge_insert ciego; algoritmo §5 (**L-UPSERT**) |
| KNN sin filtro duro (copy preferences) | `only_if` antes de `nearest_to` (**L-HYBRID**) |
| `max_tokens` ambiguo | Definición proxy §4.5 fija en spec |
| Capsule count al añadir crate | Invariante igualdad; sin número mágico (**L-CAPSULE**) |
| Acrecer M4 / MEM-02…05 | Abort scope creep; L-M4 / L-SCOPE |
| Rutas absolutas host | Solo `cumulo.paths.json` relativo (**L-PATH**) |
