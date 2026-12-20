---
feature_name: evolution-lance-compaction-legacy-migration
created: "2026-12-20"
updated: "2026-12-20"
process: feature
branch_name: feat/evolution-lance-compaction-legacy-migration
persist_ref: docs/features/evolution-lance-compaction-legacy-migration
pbi_ref: AUT-304
document_id: PBI-MEM2-06
execution_id: "f6756acd-42d8-4514-b15d-9e875c3f8b21"
refinement_execution_id: "f1eef8ab-606c-42cc-90d9-c7acf1b74fec"
norm_ref: features-documentation-pattern
agent_planificador: dedalo
target_executor: tekton
phase: diseno-blueprint
status: blueprint-ready
phases:
  - id: T0-evolution-compact-api
    status: done
    intent: API compact_versions en lancedb_evolution_repo + tests idempotentes
  - id: T1-satellite-ops
    status: done
    intent: Ops evolution.compact_versions + evolution.import_legacy con paths relativos
  - id: T2-schema-json-guards
    status: done
    intent: Guard AC-4 schema + AC-3 JSON retenido + rechazo absolutas
  - id: T3-verify-ac-capsules
    status: done
    intent: clippy/tests/release selectivo, seal, KA-TOR, DCC, docs forja
rbac_ok: true
scope: "M4 compactación evolution.lance + import legado relativo; sin átomos ni memory-maintain"
tracker_channel: ".SddIA/state/tracker-outbound/AUT-304.jsonl"
---

# Plan / Blueprint — evolution-lance-compaction-legacy-migration

Blueprint ejecutable para **Tekton**. Entrada: `objectives.md`, `clarify.md` (L-*), `spec.md` (**AUT-304** / **PBI-MEM2-06**).

`target_executor_rbac.allowed_policies` esperadas: `filesystem-ops`, `source-control`, `quality-assurance` (y `system-operations` si el host lo exige para shell).

## Viabilidad RBAC

| Cápsula | ¿Permitida? |
|---------|-------------|
| `skill:filesystem-manager` | sí |
| `skill:shell-executor` | sí (`cargo test/clippy/build` selectivo) |
| `skill:git-manager` | sí — **única** vía Git (**L-GIT**) |
| `action:execute-process` → seal-capsules | sí — post-forja (**L-CAPSULE**) |
| entity-manager mutando evolution/genoma ajeno / taxonomía | **no** — 0 DA-2 indebido |

**Prohibido:** inventar `migrate_json_to_lancedb`; borrar/mover JSON origen; ensanchar `evolution_schema`; usar conteo vivo de `_versions` como umbral AC; rutas absolutas host en contratos; tocar átomos/`memory_atoms`; implementar `memory-maintain` (MEM2-02); convertir `memory-store-status` en writer; TODOs bajo `docs/todos/` (solo Cumulo / `Kaizen_Alert_Required`); `--workspace` en `release`.

---

## Fases declarativas

```yaml
phases:
  - name: "T0 Evolution compact API"
    intent: "compact_versions sobre TABLE evolution; pin lancedb 0.37.1; test compact×2 Ok."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T1 Satellite ops"
    intent: "evolution.compact_versions + evolution.import_legacy; paths relativos cumulo."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T2 Schema + JSON guards"
    intent: "Snapshot schema cerrado; JSON retenido; rechazo legacy_json_rel absoluto."
    delegates_to: ["skill:shell-executor", "skill:filesystem-manager"]
  - name: "T3 Verify AC + capsules"
    intent: "AC-1…5: tests, seal, verify-compiled-capsules, DCC, docs forja."
    delegates_to: ["skill:shell-executor", "skill:filesystem-manager", "skill:git-manager", "action:execute-process"]
```

---

## T0 — API `compact_versions` (**AC-1** / **L-COMPACT**)

| # | Entregable | Detalle |
|---|------------|---------|
| T0.1 | `EvolutionCompactReport` + `compact_versions` | En `lancedb_evolution_repo/src/lib.rs`: abrir `TABLE_EVOLUTION`; invocar API pública del pin `lancedb = "=0.37.1"` (optimize/compact/prune); mapear errores con `map_lance` |
| T0.2 | Tests `--lib` | (a) compact×2 → ambas `Ok`; (b) datos `get_event_by_id` intactos tras compact; (c) `file_name.len() <= 128` B en fixtures |
| T0.3 | Ficha | Actualizar `lancedb-evolution-repo.md` con API de compactación |
| T0.4 | Compilar | `cargo test --manifest-path SddIA/Cargo.toml -p sddia-infrastructure-lancedb-evolution --lib` |

**Commit** (`git-manager`): `feat(infra): compact evolution.lance versions idempotently`.

**No** borrar `_versions` a mano por FS. **No** usar conteo de versiones como assert de AC.

---

## T1 — Satélite ops (**AC-2** / **L-SAT** / **L-PATH** / **L-IMPORT**)

| # | Entregable | Detalle |
|---|------------|---------|
| T1.1 | `match op` | Añadir `evolution.compact_versions` y `evolution.import_legacy` en `lancedb-memory-adapter/src/main.rs` |
| T1.2 | Compact handler | `resolve_lancedb_path` → `open` → `compact_versions`; respuesta con `table: "evolution"` |
| T1.3 | Import handler | Resolver `legacy_json_rel` (§4.2 spec: default `{vectorStore}/evolution`); **reutilizar** `import_legacy_evolution_json`; `source_retained: true`; 0 absolutas en result |
| T1.4 | Tests `--lib` | Fixture `cumulo.paths.json` relativo; compact×2 vía op; import con JSON bajo path relativo; nombres ≤128 B |

**Commit:** `feat(tools): expose evolution compact and import_legacy ops`.

Dep Cargo: ya existe path-dep a `sddia-infrastructure-lancedb-evolution` — no crate nuevo.

---

## T2 — Guardias schema + JSON (**AC-3** / **AC-4** / **L-SCHEMA** / **L-JSON-KEEP**)

| # | Entregable | Detalle |
|---|------------|---------|
| T2.1 | Schema snapshot | Test o assert: campos de `evolution_schema` = lista canónica spec §5; **0** columnas nuevas |
| T2.2 | JSON retain | Tras `evolution.import_legacy`, ficheros fuente existen byte-igual; import **no** llama `remove_file`/`rename` |
| T2.3 | Path absoluto | Request con `legacy_json_rel` absoluto → error; no toca disco Lance |
| T2.4 | Diff gate | Confirmar **cero** semántica nueva en `count_uncompacted_versions` / no writer en QA; **cero** tocado a átomos |

Sin inventar `migrate_json_to_lancedb`. Sin commit si no hay diff aparte; si hay tests, van en T0/T1/T2.

---

## T3 — Verificación AC + cápsulas (**AC-5** / **L-CAPSULE**)

| # | Hecho | Verificación |
|---|--------|----------------|
| T3.1 | Congelar código + `--lib` | `cargo clippy` y `cargo test --lib` en `-p sddia-infrastructure-lancedb-evolution`, `-p lancedb-memory-adapter` **antes** de `release` |
| T3.2 | Release selectivo | `CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p <pkgs_stale>`; **PROHIBIDO `--workspace`** |
| T3.3 | Seal pre-suite | `execute-process --seal-capsules --inputs '<JSON inline>'` (**nunca ruta de fichero**, `"write_genome": false`, `"write_witness": true`) **antes** de `--lib` final y DCC |
| T3.4 | Invariante KA-TOR-01 | `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json` — `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (**sin** fijar conteo numérico de binarios) |
| T3.5 | `--lib` final + DCC | Pasada `--lib` post-sellado + `bash SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh` → log bajo `persist_ref` |
| T3.6 | Docs y coherencia | `implementation.md`, `execution.md` (**NO citar literales prohibidos/descartados de `clarify.md`**) y `validacion.md` en **mapa plano `AC-n: APTO`** (`AC-1`…`AC-5`) |

**Commit(s):** cierre verificación / docs vía `skill:git-manager`.

---

## Orden de ejecución Tekton

1. **T0** (API compact en repo) → **T1** (ops satélite).
2. **T2** (guardias schema/JSON/path) en paralelo o justo tras T1.
3. **T3** congelación `--lib` → build `-p` en `release` → resellado inline → verificación `--lib` + KA-TOR-01 + suite DCC → docs de cierre.

### Secuencia de build obligatoria (T3 — sin `--workspace`)

> Editar el crate evolution / adapter puede invalidar binarios `stale`. **Congelar** y pasar `--lib` **antes** de `release`. **PROHIBIDO `--workspace`**.

1. **Congelar + validar debug:**
   - `cargo clippy --manifest-path SddIA/Cargo.toml -p sddia-infrastructure-lancedb-evolution -p lancedb-memory-adapter --all-targets -- -D warnings`
   - `cargo test --manifest-path SddIA/Cargo.toml -p sddia-infrastructure-lancedb-evolution -p lancedb-memory-adapter --lib`
2. **Detectar paquetes `stale`:**
   - `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa verify-compiled-capsules --json`
3. **Compilar `release` solo `-p` afectados (PROHIBIDO `--workspace`):**
   - `CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p <pkg_1> -p <pkg_2> ...`
4. **Resellar con JSON inline ANTES de `--lib` final y DCC:**
   - `SddIA/target/release/execute-process --seal-capsules --inputs '{"names":[...],"write_genome":false,"write_witness":true}'`
5. **KA-TOR-01:**
   - `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa verify-compiled-capsules --json` → `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`
6. **`--lib` post-sellado + DCC:**
   - `cargo test --manifest-path SddIA/Cargo.toml -p sddia-infrastructure-lancedb-evolution -p lancedb-memory-adapter --lib`
   - `bash SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh` — evidencia bajo `docs/features/evolution-lance-compaction-legacy-migration/`
7. **Coherencia documental:**
   - `execution.md`: no citar literales prohibidos/descartados de `clarify.md`.
   - `validacion.md`: mapa plano `AC-1: APTO` … `AC-5: APTO`.

No adelantar MEM2-02 ni átomos. No materializar KM en `docs/todos/`.

## Criterios de salida del blueprint

- AC-1…AC-5 según `spec.md` / `objectives.md`.
- Laudos L-SAT, L-COMPACT, L-IMPORT, L-JSON-KEEP, L-SCHEMA, L-THRESHOLD, L-PATH, L-CAPSULE, L-SCOPE, L-DELEGATE, L-QA-RO, L-TRACKER, L-GIT respetados.
- Sin Kaizen TODOs desde Tekton.
- Tracker: **AUT-304** / documento **PBI-MEM2-06**.

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| Inventar migración paralela | Único símbolo `import_legacy_evolution_json` (**L-IMPORT**) |
| Borrar JSON “por limpieza” | Assert retain + prohibir remove (**L-JSON-KEEP**) |
| Ensanchar schema “para métricas compact” | Diff gate columnas (**L-SCHEMA**) |
| AC frágil por `_versions` | Idempotencia Ok×2; no umbral numérico (**L-THRESHOLD**) |
| Rutas absolutas host | Validación + solo relativos cumulo (**L-PATH**) |
| Confundir QA RO con compact RW | No tocar writer en `memory_store_status` (**L-QA-RO**) |
| Acrecer MEM2-02 / átomos | Abort scope creep (**L-SCOPE** / **L-DELEGATE**) |
| Capsule count | Invariante igualdad; sin número mágico (**L-CAPSULE**) |
| API Lance distinta en pin | Acotar a superficie pública `=0.37.1`; fallar explícito si falta símbolo |
