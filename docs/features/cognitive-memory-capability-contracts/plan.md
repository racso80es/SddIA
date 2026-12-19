---
feature_name: cognitive-memory-capability-contracts
created: "2026-12-19"
updated: "2026-12-19"
process: feature
branch_name: feat/cognitive-memory-capability-contracts
persist_ref: docs/features/cognitive-memory-capability-contracts
pbi_ref: AUT-299
document_id: PBI-MEM-03
execution_id: "a7f8c42d-5123-4718-b16a-998aab470279"
refinement_execution_id: "562e7f41-12a3-42ca-a7df-ff00748fc789"
norm_ref: features-documentation-pattern
agent_planificador: dedalo
target_executor: tekton
phase: ide-implementation
status: implemented
phases:
  - id: T0-forge-three-schemas
    status: done
    intent: Forjar tres schemas Sustrato B + sync index.md
  - id: T1-failclosed-verify
    status: done
    intent: Cerrar brazo None => {} + test unitario
  - id: T2-f5-io-contracts
    status: done
    intent: Oráculo F5 io_contracts no vacíos frontera
  - id: T3-verify-capability-contracts
    status: done
    intent: Aduana verde AC-1/AC-2 en repo vivo
  - id: T4-capsules-seal
    status: done
    intent: Resellado sddia-qa + invariante cápsulas 0 DA-2
  - id: T5-docs-forja
    status: done
    intent: implementation.md + execution.md + oráculos
rbac_ok: true
scope: "Schemas memory.* + fail-closed verify + F5 io_contracts lancedb-memory-adapter"
tracker_channel: ".SddIA/state/tracker-outbound/AUT-299.jsonl"
---

# Plan / Blueprint — cognitive-memory-capability-contracts

Blueprint ejecutable para **Tekton**. Entrada: `objectives.md`, `clarify.md` (L-*), `spec.md` v1.0.0 (**AUT-299** / **PBI-MEM-03**).

`target_executor_rbac.allowed_policies` esperadas: `filesystem-ops`, `source-control`, `quality-assurance` (y `system-operations` si el host lo exige para shell / entity-manager).

## Viabilidad RBAC

| Cápsula | ¿Permitida? |
|---------|-------------|
| `skill:filesystem-manager` | sí |
| `skill:shell-executor` | sí (`cargo test -p sddia-qa`, oráculos QA) |
| `skill:git-manager` | sí — **única** vía Git (**L-GIT**) |
| `action:execute-process` → entity-manager `capability-contract` create | **sí** — mandato **L-FORGE** (alta schemas) |
| entity-manager sobre taxonomía / puerto / genoma ajeno | **no** — 0 DA-2 indebido (**L-TAX** / **L-PORT** / **L-CAPSULE**) |

**Prohibido:** TODOs bajo `docs/todos/` (solo Cumulo / `Kaizen_Alert_Required`); editar a mano `x-sddia`/`hash_signature`; mutar `pref_write`/`pref_query`.

---

## Fases declarativas

```yaml
phases:
  - name: "T0 Forge three schemas"
    intent: "create ×3 memory.evolution_store / pref_vector / thought_graph 1.0.0 + index sync."
    delegates_to: ["action:execute-process", "skill:filesystem-manager"]
  - name: "T1 Fail-closed verify"
    intent: "Patch None => {} → error; test ausente disco+índice."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T2 F5 io_contracts"
    intent: "capabilities-manifest: lancedb-memory-adapter.io_contracts no vacío."
    delegates_to: ["skill:shell-executor", "skill:filesystem-manager"]
  - name: "T3 verify-capability-contracts"
    intent: "Oráculo CLI verde; SemVer taxonomía↔disco↔índice."
    delegates_to: ["skill:shell-executor"]
  - name: "T4 Capsules seal"
    intent: "clippy/test sddia-qa; seal; verify-compiled-capsules; 0 DA-2."
    delegates_to: ["skill:shell-executor", "action:execute-process", "skill:git-manager"]
  - name: "T5 Docs forja"
    intent: "implementation.md + execution.md + evidencias oráculo."
    delegates_to: ["skill:filesystem-manager", "skill:git-manager"]
```

---

## T0 — Forjar tres schemas (**AC-1** / **L-FORGE**)

| # | Entregable | Detalle |
|---|------------|---------|
| T0.1 | `schema_json` ×3 | Cuerpos §3.3 `spec.md` **sin** `x-sddia`; enum `trust_tier` MEM-01; `result` stem-específico |
| T0.2 | create ×3 | `entity-manager` / forja `capability_contract` — `entity_name` + `schema_version: "1.0.0"` |
| T0.3 | Sync índice | Verificar filas nuevas en `index.md` (uuid/version/hash = `x-sddia`) |
| T0.4 | Guardas | **No** tocar taxonomía, pref_write/pref_query, ni puerto |

**Salida:** tres `*.schema.json` + tres filas índice. **Commit** (`git-manager`): `feat(norms): forge memory.* capability contracts 1.0.0`.

Orden stems: `memory.evolution_store` → `memory.pref_vector` → `memory.thought_graph`.

---

## T1 — Fail-closed verify (**AC-2** / **L-FAILCLOSED**)

| # | Entregable | Detalle |
|---|------------|---------|
| T1.1 | Patch match | En `verify_capability_contracts.rs`, reemplazar `None => {}` por `errors.push(… ausente en disco e índice …)` según `spec.md` §4.2 |
| T1.2 | Test unitario | Caso taxonomía declara stem sin disco ni índice ⇒ `ok: false` |
| T1.3 | Compilar | `cargo test --manifest-path SddIA/Cargo.toml -p sddia-qa --lib verify_capability_contracts` |

**Commit:** `fix(qa): fail-closed taxonomy gap in verify-capability-contracts`.

---

## T2 — F5 `io_contracts` (**AC-3** / **L-F5**)

| # | Entregable | Detalle |
|---|------------|---------|
| T2.1 | Oráculo | `sddia-qa capabilities-manifest --json` → localizar slug `lancedb-memory-adapter` |
| T2.2 | Assert | `io_contracts` no vacío; incluye los tres stems (vía `provides[].contract` existente) |
| T2.3 | Fallback | Solo si F5 vacío: añadir `io_contracts:` explícito en genoma + resello gobernado (**L-NOCMD** — sin subcomando QA) |

**Commit** (si hubo fallback): `fix(tools): expose memory io_contracts on lancedb-memory-adapter genome`. Si T2.2 basta, no commit de genoma.

---

## T3 — Aduana repo vivo (**AC-1** / **AC-2**)

| # | Entregable | Detalle |
|---|------------|---------|
| T3.1 | CLI | `sddia-qa verify-capability-contracts --json` → `ok: true` |
| T3.2 | Paridad | `checked_contracts == indexed_rows`; stems MEM-03 presentes |
| T3.3 | SemVer | Disco = índice = taxonomía `1.0.0` para los tres |

Registrar stdout JSON en evidencia de forja (`execution.md` / log bajo persist_ref).

---

## T4 — Cápsulas + sellado (**AC-4** / **L-CAPSULE**)

| # | Hecho | Verificación |
|---|--------|----------------|
| T4.1 | Clippy/test | `cargo clippy … -p sddia-qa --all-targets -- -D warnings`; `cargo test … -p sddia-qa --lib` |
| T4.2 | Release selectivo | `CARGO_TARGET_DIR=SddIA/target cargo build --release -p sddia-qa` (y deps afectadas); **prohibido** `--workspace` |
| T4.3 | Seal | `execute-process --seal-capsules` con `"write_genome": false`, `"write_witness": true` para cápsulas afectadas |
| T4.4 | Invariante | `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json` — `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |
| T4.5 | DA-2 | 0 mutaciones taxonomía/puerto/pref_*; forja create de schemas es mandato, no DA-2 |
| T4.6 | DCC | `bash SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh` cuando el host lo exija; log en persist_ref |

**Commit(s):** verificación / seal vía `skill:git-manager`.

---

## T5 — Docs forja

| # | Entregable | Detalle |
|---|------------|---------|
| T5.1 | `implementation.md` | Diff narrado + laudos respetados |
| T5.2 | `execution.md` | Oráculos AC-1…4 + comandos + exit codes |
| T5.3 | Frontmatter | `status` coherente con fase forja |

**Commit:** `docs(feature): cognitive-memory-capability-contracts forja evidence`.

---

## Orden de ejecución Tekton

1. **T0** primero (sin schemas, el fail-closed haría fallar el repo vivo al cerrar el brazo).
2. **T1** (patch + test) → **T3** (aduana verde).
3. **T2** puede ir en paralelo tras T0 (F5 no depende del patch).
4. **T4** tras T1 (binario `sddia-qa` cambió) + T0/T2 estables.
5. **T5** cierre documental.

### Secuencia T4 — compilación selectiva, resellado y suite (sin `--workspace`)

1. `cargo clippy --manifest-path SddIA/Cargo.toml -p sddia-qa --all-targets -- -D warnings`
2. `cargo test --manifest-path SddIA/Cargo.toml -p sddia-qa --lib`
3. Congelar código; listar paquetes afectados si `KA-TOR-01` marca `stale`
4. `CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p sddia-qa` (+ deps tocadas)
5. `execute-process --seal-capsules --inputs '<JSON>'` clave `"names"`, `"write_genome": false`, `"write_witness": true`
6. `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json`
7. `bash SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh` — registrar salida bajo `docs/features/cognitive-memory-capability-contracts/`

No adelantar MEM-02/04/05. No materializar KM en `docs/todos/`.

## Criterios de salida del blueprint

- AC-1…AC-4 según `spec.md` / `objectives.md`.
- Laudos L-STEMS, L-XSDDIA, L-SEMVER, L-ATOM, L-FAILCLOSED, L-F5, L-FORGE, L-LEGACY, L-PORT, L-CAPSULE, L-SCOPE, L-TRACKER, L-GIT, L-NOCMD, L-TAX respetados.
- Sin Kaizen TODOs desde Tekton.
- Tracker: **AUT-299** / documento **PBI-MEM-03**.

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| Aplicar fail-closed **antes** de forjar schemas | Orden T0 → T1; si se invierte, aduana rompe main local |
| Edición manual de `hash_signature` | Solo forja create; aduana detecta desalineación |
| Acrecer MEM-02/05 (subcomando QA / selector) | Abort scope creep; L-NOCMD / L-SCOPE |
| F5 vacío pese a `provides` | Fallback genoma explícito §T2.3; no `qa_io_contracts_ssot` |
| DA-2 por mutar taxonomía «para alinear» | L-TAX: taxonomía ya declara v1.0.0; solo materializar |
| Tocar pref_write/pref_query | L-LEGACY; diff gate en T5 |
