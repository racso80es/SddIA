---
feature_name: mem3-p3-bounded-query-qa-reindex
created: "2026-12-26"
updated: "2026-12-26"
process: feature
branch_name: feat/mem3-p3-bounded-query-qa-reindex
persist_ref: docs/features/mem3-p3-bounded-query-qa-reindex
pbi_ref: AUT-349
document_id: PBI-CORE-MEM3-P3-BOUNDED-QUERY-QA-REINDEX
refinement_execution_id: "016586a2-ae05-421b-89a7-f8aab0e5ee56"
norm_ref: features-documentation-pattern
agent_planificador: dedalo
target_executor: tekton
phase: ejecucion-tekton
status: execution-complete-awaiting-argos
phases:
  - id: T0-ola0-oracle-red
    status: done
    intent: Capturar oracle-red.log de tests nuevos AC-1…AC-5 antes de cambios productivos
  - id: T1-bounded-tier-err
    status: done
    intent: trust_tier core_sovereign; QueryError ≠ abstención limpia; fixtures nativos
  - id: T2-satellite-stamps-ingest
    status: done
    intent: store.embedding_status RO; ingest reporta descriptor; doc cápsula
  - id: T3-qa-status-reindex-vmi
    status: done
    intent: Overlay store-status; maintain reindex; VMI modelo+dim; evento OPTIONAL
  - id: T4-verify-ac-capsules
    status: done
    intent: AC-1…AC-5, seal, KA-TOR, DCC, docs forja
rbac_ok: true
scope: "Consulta bounded híbrida + metadatos reales + reindex QA; 0 B sddia-io; P7; KA-TOR execute-process + sddia-qa + satélite"
tracker_channel: "linear:AUT-349"
baseline_sha: 11a8db4f
depends_on:
  - AUT-348
execution_id: "d63f0e08-b078-4085-95c2-cf982b9e3dc1"
---
# Plan / Blueprint — mem3-p3-bounded-query-qa-reindex

Blueprint ejecutable para **Tekton**. Entrada: `objectives.md`, `clarify.md` (L-*), `spec.md` v1.0.0 (**AUT-349** / **PBI-CORE-MEM3-P3-BOUNDED-QUERY-QA-REINDEX**).

`target_executor_rbac.allowed_policies` de Tekton: `ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations` (más `chaos-engineering` y `tracker-operations`, no usadas aquí).

## Viabilidad RBAC

Cruce mecánico contra `tekton.md` `allowed_policies` y el `context` de cada cápsula:

| Cápsula | context | ¿Permitida? |
|---------|---------|-------------|
| `skill:filesystem-manager` | `filesystem-ops` | sí |
| `skill:shell-executor` | `system-operations` | sí (`cargo test/clippy/build` selectivo) |
| `skill:git-manager` | `source-control` | sí — **única** vía Git (**L-GIT**) |
| `action:execute-process` | `ecosystem-evolution` | sí — seal-capsules y, si aplica, `entity-manager` para el evento (**L-EVENT** / **L-CAPSULE**) |
| `quality-assurance` como política Tekton | — | **no** está en `allowed_policies`; tests van por `skill:shell-executor` |
| entity-manager mutando genoma ajeno por FS directo | — | **no**; catálogo de evento solo vía `execute-process` → `entity-manager` |

**Prohibido:** relajar `hard_filter_sql`; `trust_tier: None` en bounded; `LanceDbAtomsAdapter` en execute-process; deps `lancedb`/`arrow`/`tokio` en QA o execute-process; constantes hashing como única fuente; reindex Lance dentro de QA; diff `sddia-io`; handlers / `match process_name` nuevos; TODOs bajo `docs/todos/`; `--workspace` en `release`; número mágico de binarios; consulta de memoria en fase execution.

## Patrones aplicados

| UUID | Título | Uso |
|------|--------|-----|
| `b6a9ed14-3a0d-4f5b-8444-d1b867335daf` | ssot-paths-resolution | `persist_ref`, Cúmulo, Lance path y evidencia bajo rutas SSOT; **[PATTERN-b6a9ed14-3a0d-4f5b-8444-d1b867335daf]** en T0/T4 docs |

---

## Fases declarativas

```yaml
phases:
  - name: "T0 Ola 0 oracle red"
    intent: "Añadir solo tests nuevos de AC-1…AC-5 y capturar oracle-red.log antes de código productivo."
    delegates_to: ["skill:shell-executor", "skill:filesystem-manager", "skill:git-manager"]
  - name: "T1 Bounded tier + error"
    intent: "Presupuesto core_sovereign; QueryError en sample; fixtures nativos; oráculo spy híbrido."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T2 Satellite stamps + ingest"
    intent: "Op RO store.embedding_status; ingest reporta embedding_model/dim; documentar cápsula."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T3 QA status reindex + VMI"
    intent: "Overlay real en store-status; maintain reindex/dry_run; VMI desde satélite; evento OPTIONAL."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor", "action:execute-process"]
  - name: "T4 Verify AC + capsules"
    intent: "AC-1…5: tests, P7/IO, seal, verify-compiled-capsules, DCC, docs forja."
    delegates_to: ["skill:shell-executor", "skill:filesystem-manager", "skill:git-manager", "action:execute-process"]
```

---

## T0 — Ola 0 oráculo en rojo (**KZ-PRM-01**)

| # | Entregable | Detalle |
|---|------------|---------|
| T0.1 | Baseline hermético | Registrar en `execution.md`: `git status --porcelain` (vía git-manager); ausencia de `.events` / `orchestration` / `telemetry` / `_lab` en raíz; `systemctl --user list-units 'sddia-*'`; tests baseline con `env -u SDDIA_EVENT_STORE -u SDDIA_EXECUTE_PROCESS_BIN` |
| T0.2 | Tests nuevos **sin** lógica productiva | Añadir únicamente los tests nombrados de `spec.md` §7 (presupuesto `CoreSovereign`, spy híbrido, `Err` → `memory_query_error`, overlay ≠ hashing, `reindex` en maintain, VMI modelo+dim). El comando AC-5 en baseline viejo puede estar verde: **no** usar ese verde como Ola 0 |
| T0.3 | Oráculos AC-1…AC-5 | Ejecutar AC-5. **Debe** fallar por los tests nuevos |
| T0.4 | `oracle-red.log` | Persistir stdout/stderr + exit codes bajo `docs/features/mem3-p3-bounded-query-qa-reindex/oracle-red.log` **[PATTERN-b6a9ed14-3a0d-4f5b-8444-d1b867335daf]** |
| T0.5 | Gate | **No** iniciar T1 productivo sin `oracle-red.log` materializado en rojo |

**Commit** (`git-manager`): `test(memory): capture mem3-p3 bounded query oracle red baseline`.

---

## T1 — Consulta bounded (**AC-1** / **L-TIER** / **L-HYBRID** / **L-ERR** / **L-GUARD** / **L-TEST** / **L-TEKTON**)

| # | Entregable | Detalle |
|---|------------|---------|
| T1.1 | Presupuesto | `trust_tier: Some(TrustTier::CoreSovereign)`; conservar 4/800, namespace nativo, `status=active` |
| T1.2 | Outcome | Variante `QueryError`; `query_bounded_atoms` no traga `Err` |
| T1.3 | Sample / payload | `Err` → `abstain` + `memory_query_error: true`; Ok vacío → `false`; fase no aborta |
| T1.4 | Cápsula | `exit_code != 0` o `success: false` → `Err` con mensaje del cuerpo si existe |
| T1.5 | Fixtures | `sample_atom` → `CoreSovereign`; fragmento assert `core_sovereign` |
| T1.6 | Spy híbrido | `query_text: Some` + presupuesto nuevo no dispara `trust_tier required…` |
| T1.7 | Tekton | `ac4_tekton_skip_no_query_in_enrich` permanece verde |
| T1.8 | Verde parcial | `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p execute-process --lib bounded_agent_memory` |

**Commit:** `fix(memory): inject core_sovereign tier and surface bounded query errors`.

---

## T2 — Satélite stamps + ingest (**AC-2** parcial / **AC-4** parcial / **L-META** / **L-VMI**)

| # | Entregable | Detalle |
|---|------------|---------|
| T2.1 | Op RO | `store.embedding_status` lee sellos por tabla; 0 KNN; 0 mutación; DA-2 |
| T2.2 | Ingest | Alta y `already_indexed` incluyen `embedding_model` / `embedding_dim` del `descriptor()` activo |
| T2.3 | Tests satélite | `--lib` con `local-hashing`; tabla vacía null; homogénea = sello; ingest reporta descriptor |
| T2.4 | Doc cápsula | `lancedb-memory-adapter.md` documenta `reindex` y `store.embedding_status` |
| T2.5 | Verde parcial | `cargo test -p lancedb-memory-adapter --lib` |

**Commit:** `feat(memory): report Lance embedding stamps and ingest descriptor from satellite`.

---

## T3 — QA + VMI + evento (**AC-2** / **AC-3** / **AC-4** / **L-QA-DEPS** / **L-REINDEX-QA** / **L-TABLE** / **L-EVENT** / **L-MANIFEST**)

| # | Entregable | Detalle |
|---|------------|---------|
| T3.1 | Overlay QA | `memory-store-status` invoca la op RO; fallo → null + error, nunca hashing; empty-safe si store ausente |
| T3.2 | Tests status | Overlay inyectado; `cargo_toml_has_no_store_deps`; DA-2; constantes fuera de fuente productiva |
| T3.3 | Maintain | `normalize_actions` admite `reindex`; envelope `table`/`dry_run`; omitida → `all`; inválidos fail-closed |
| T3.4 | Manifest | 0 slugs nuevos; sincronizar IO solo si nombra acciones |
| T3.5 | VMI | `publish_vector_memory_indexed` toma modelo/dim del result; 0 fallback exclusivo a `EMBEDDING_DIM` |
| T3.6 | Evento | `entity-manager` vía `execute-process`: OPTIONAL `embedding_model`, versión 1.2.0; cobertura EDA |
| T3.7 | Verde parcial | `cargo test -p sddia-qa --lib` y tests ingest `--lib` execute-process |

**Commit:** `feat(qa): expose real embedding stamps and satellite reindex on Canal 1`.

---

## T4 — Verificación AC + cápsulas (**AC-1**…**AC-5** / **L-IO** / **L-P7** / **L-CAPSULE**)

| # | Hecho | Verificación |
|---|--------|----------------|
| T4.1 | AC-5 comando | `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p execute-process -p sddia-qa --lib` |
| T4.2 | Auxiliar satélite | `cargo test --manifest-path SddIA/Cargo.toml -p lancedb-memory-adapter --lib` |
| T4.3 | AC-2 Cargo | `cargo_toml_has_no_store_deps` verde en status y maintain |
| T4.4 | AC-5 IO | `skill:git-manager` diff `SddIA/sddia-io/` vs `origin/main` → vacío |
| T4.5 | P7 | 0 handlers nuevos; 0 ramas `match process_name`; execute-process sigue en 26 deps; Cargo sin store |
| T4.6 | Clippy | `-D warnings` en `-p execute-process -p sddia-qa -p lancedb-memory-adapter --all-targets` |
| T4.7 | Release selectivo | `CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p execute-process -p sddia-qa -p lancedb-memory-adapter` y cualquier `-p` stale; **PROHIBIDO `--workspace`**. Repetir perfil debug si el host sella `profile: debug` |
| T4.8 | Seal | `execute-process --seal-capsules` con JSON `names` del blast radius, `write_genome: false`, `write_witness: true`, perfiles `release` y `debug` |
| T4.9 | KA-TOR-01 | `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json` — `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |
| T4.10 | DCC | `bash SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh` → `oracle-green.log` bajo `persist_ref` |
| T4.11 | Docs | `implementation.md`, `execution.md`, `validacion.md` mapa plano `AC-n: APTO` **[PATTERN-b6a9ed14-3a0d-4f5b-8444-d1b867335daf]** |

**Commit(s):** cierre verificación / docs vía `skill:git-manager`.

---

## Orden de ejecución Tekton

1. **T0** obligatorio (rojo de tests nuevos) antes de código productivo.
2. **T1** consulta bounded.
3. **T2** satélite (fuente de stamps y descriptor).
4. **T3** QA + VMI + evento.
5. **T4** congelación `--lib` → build `-p` → seal → KA-TOR-01 → DCC → docs.

### Secuencia de build obligatoria (T4 — sin `--workspace`)

1. **Congelar y validar debug:** clippy + `--lib` AC-5.
2. **Detectar stale:** `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json`.
3. **Release/debug solo `-p` afectados** — PROHIBIDO `--workspace`.
4. **Resellar** `release` + `debug` (`write_genome: false`, `write_witness: true`).
5. **KA-TOR-01** — igualdad binarios/crates; stale/missing 0; success true.
6. **`--lib` post-seal + DCC** — evidencia bajo `docs/features/mem3-p3-bounded-query-qa-reindex/`.
7. **Coherencia:** `execution.md` sin literales prohibidos; `validacion.md` `AC-1: APTO` … `AC-5: APTO`.

No mutar `sddia-io`. No materializar KM en `docs/todos/`.

## Criterios de salida del blueprint

- AC-1…AC-5 según `spec.md` / `objectives.md`, cada uno con oráculo de `spec.md` §7.
- `oracle-red.log` antes de Ola 1; `oracle-green.log` al cierre.
- Laudos L-MISSION, L-TIER, L-HYBRID, L-ERR, L-GUARD, L-PORT, L-META, L-QA-DEPS, L-REINDEX-QA, L-TABLE, L-VMI, L-EVENT, L-MANIFEST, L-TEST, L-TEKTON, L-IO, L-P7, L-CAPSULE, L-DA2, L-DEP, L-SCOPE, L-TRACKER, L-GIT respetados.
- Decisiones D5 de `spec.md` §1 aplicadas.
- Sin Kaizen TODOs desde Tekton.
- Tracker: **AUT-349** / documento **PBI-CORE-MEM3-P3-BOUNDED-QUERY-QA-REINDEX**.

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| Mock filtra `UserVerified` al fijar `core_sovereign` | Fixtures nativos (**L-TEST**) |
| AC-5 baseline ya verde | T0 añade tests nuevos; rojo = esos tests (**KZ-PRM-01**) |
| `--lib` QA invoca satélite real | Overlay inyectable; 0 Lance en CI de sddia-qa |
| Fallback hashing si el satélite falla | null + `embedding_status_error` (**L-META**) |
| Tabla mixta | Sello primera fila + `embedding_homogeneous: false` |
| QA omite `table` y el satélite exige `table` | Propagar `all` (**L-TABLE**) |
| `preferences` explícita en QA | Fail-closed; `all` conserva barrido satélite de cuatro físicas |
| VMI sin descriptor | No hardcodear `EMBEDDING_DIM`; no emitir VMI mentiroso (**L-VMI**) |
| Semilla «2 binarios» | Reseal satélite si se toca; Done = invariante (**L-CAPSULE**) |
| Engordar execute-process | P7; 0 adapter Lance; 0 deps store (**L-P7** / **L-PORT**) |
| Mutar evento a mano | `entity-manager` + cobertura EDA (**L-EVENT**) |
| Diff accidental `sddia-io` | Diff gate T4 (**L-IO**) |
| Saltar Ola 0 | Gate T0: sin `oracle-red.log` rojo no hay T1 |
| Tekton consulta memoria | Skip execution permanece (**L-TEKTON**) |
