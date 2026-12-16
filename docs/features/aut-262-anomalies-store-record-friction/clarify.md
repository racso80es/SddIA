---
feature_name: aut-262-anomalies-store-record-friction
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Estabilización de requisitos — almacén atómico .SddIA/telemetry/anomalies/ y primitiva sddia-qa record-friction (Canal 1)
branch_name: feat/aut-262-anomalies-store-record-friction
persist_ref: docs/features/aut-262-anomalies-store-record-friction
document_id: AUT-262
tracker_ref: AUT-262
phase: mayeuta-stabilization
mayeuta_verdict: ok
norm_ref: features-documentation-pattern
agents: mayeuta
related:
  - AUT-261
  - AUT-257
  - SddIA/core/cumulo.paths.json
  - SddIA/engine/sddia-telemetry-rollup
  - SddIA/engine/sddia-telemetry-rollup/src/adapters/friction_dedupe_fs.rs
  - SddIA/engine/execute-process/src/engine/fracture_dedup.rs
  - SddIA/tools/sddia-qa/src/main.rs
  - SddIA/sddia-io/src/execution_telemetry_contracts.rs
execution_id: "4bdfc613-4d72-4edd-9ec3-73b621b823c8"
anchor_sha: "48602be3"
effort_est: M
refine_item_id: "94c9130e-c2be-4536-be05-c70087dab5ca"
---

# Clarificación — aut-262-anomalies-store-record-friction

Transcript Mayeuta (2026-12-16). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refine-item `94c9130e-c2be-4536-be05-c70087dab5ca` (veredicto `refined`, 0 preguntas abiertas).
Consume contrato AUT-261 (`AnomalyRecord` / `anomaly_fingerprint`) y alinea salida JSON para descubrimiento futuro AUT-257.

## D0 — Semilla y evidencia en fuente

| Hecho | Laudo |
|-------|-------|
| Fricción | No existe almacén `.SddIA/telemetry/anomalies/` ni primitiva Canal 1 `sddia-qa record-friction` para registrar fricciones de frontera (`BoundaryBackend` / `Agent`) sin prosa libre. |
| Cúmulo | `SddIA/core/cumulo.paths.json` L127–L130 declara `telemetryRoot` / `telemetryCardsRel` / `telemetryRollupsRel` / `telemetryClustersRel`; **falta** `telemetryAnomaliesRel`. |
| usage | `sddia-qa` `usage()` L43–L81 y `match cmd` L213–L322 **no** exponen `record-friction`. |
| Contrato | AUT-261 aporta `AnomalyRecord` + `anomaly_fingerprint` en `sddia-io` (evidencia en `execution_telemetry_contracts.rs`). |
| DAG | `sddia-io → sddia-telemetry-rollup → {execute-process, sddia-qa}`; sin dependencia inversa `sddia-qa → execute-process` (Cargo.toml verificados). |
| Patrones FS | Escritura atómica `.json.tmp → rename` (`fracture_dedup.rs` L9–L40); basename ≤128 B incl. `.json.tmp` (`friction_dedupe_fs.rs` L13, L128–L143; `MAX_CLUSTER_FILENAME_BYTES` / ecryptfs). |
| Talla | **M** (Aduana de Forja Compleja: crate librería + subcomando QA + path Cúmulo). |
| Ancla | SHA `48602be3`. |
| `execution_id` | `4bdfc613-4d72-4edd-9ec3-73b621b823c8` |
| Rama | `feat/aut-262-anomalies-store-record-friction` |

## D1 — Matriz fricción × alcance estabilizado

| Afirmación (semilla) | Laudo |
|----------------------|-------|
| Path Cúmulo `telemetryAnomaliesRel: "anomalies/"` | **L-PATH** / **L-DA2** |
| Persistencia atómica por `anomaly_fingerprint` | **L-STORE** / **L-ATOMIC** / **L-NAME** |
| Acumulación idempotente (occurrences, métricas, refs) | **L-ACCUM** |
| 0 backfill histórico executions/clusters | **L-NOBF** |
| Subcomando `record-friction` JSON tipado Canal 1 | **L-CMD** / **L-JSON** / **L-BLIND** |
| Tests `--lib` aislados + KA-TOR-01 | **L-TEST** / **L-KATOR** |
| Dependencia AUT-261; alineación AUT-257 | **L-DEP** / **L-DISC** |

## D2 — Laudos (qué / por qué; sin diseño ejecutable)

| ID | Laudo |
|----|-------|
| **L-PATH** | Declarar `paths.telemetryAnomaliesRel: "anomalies/"` en `SddIA/core/cumulo.paths.json` junto a las claves de telemetría existentes (L127–L130). El almacén resuelve la ruta dinámicamente desde Cúmulo. |
| **L-DA2** | **0** rutas absolutas de host en disco, resolución de paths y `stdout` JSON (solo relativos/tokens/basenames). |
| **L-STORE** | Repositorio atómico de anomalías vive en crate `sddia-telemetry-rollup` bajo `.SddIA/telemetry/anomalies/`, indexado por `anomaly_fingerprint` / `AnomalyRecord` (AUT-261). |
| **L-DAG** | Preservar DAG `sddia-io → sddia-telemetry-rollup → {execute-process, sddia-qa}`; prohibido acoplar `sddia-qa → execute-process`. |
| **L-ATOMIC** | Persistencia mediante escritura atómica `.json.tmp → rename` (patrón `fracture_dedup.rs` L9–L40). |
| **L-NAME** | Aserción obligatoria `file_name.len() <= 128` B incluyendo sufijo `.json.tmp` (holgura ecryptfs `f_namemax ≈ 143`; reutilizar lógica de `friction_dedupe_fs.rs` L13 / L128–L143). |
| **L-ACCUM** | Misma fricción (mismo fingerprint): incrementar `occurrences`, sumar `duration_ms_impacted`, recalcular `pareto_score`, actualizar `last_seen_at_utc`, unión deduplicada de `execution_ids` / `tracker_refs`; un solo fichero. |
| **L-NOBF** | **0** backfill automático desde `.SddIA/telemetry/executions/` o `clusters/` (evitar residuos históricos `aut208-*`). |
| **L-CMD** | Exponer `sddia-qa record-friction [--request-file <path>] --json` en `main.rs` (`usage` L43–L81 y despacho L213–L322): entrada JSON tipada por fichero o stdin no-TTY; sin inferencia de prosa libre. |
| **L-JSON** | `stdout` 100 % JSON puro (`[CONFIG]` solo en `stderr`) con `success`, `fingerprint`, `status`, `occurrences` y `output_schema` autocontenido. |
| **L-DISC** | `output_schema` descubrible por Manifiesto Declarativo de Capacidades (AUT-257); sin dependencia de bloqueo. |
| **L-BLIND** | Diseño `DOMAIN_BLIND`: cero referencias a clientes concretos ni a IDE. |
| **L-ORIGIN** | Alcance de frontera: orígenes `BoundaryBackend` / `Agent` (contrato AUT-261 / `FrictionCodeDto`). |
| **L-TEST** | Tests unitarios Rust `--lib` en laboratorio (`TempDir` / `telemetry_fs_lab()`): **0** mutaciones en `.SddIA/` real; cubren atómica, acumulación, `file_name.len() <= 128` ante fingerprint/`raw_code` largos, rechazo fail-closed de JSON malformado, 0 fugas DA-2. |
| **L-KATOR** | `KA-TOR-01` verde (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`) tras recompilar cápsulas afectadas. |
| **L-BASE** | **0** regresiones respecto a línea base PD citada en semilla (`77` `[BYPASS_PROVISIONAL_IDE]`, `15.0`/PBI en `2026-12-G`; `rework_ratio` tarjetas `0.000`, diario `0.698` en `2026-12-15`) — oráculo Dedalo/Argos; Mayeuta fija el umbral, no el harness. |
| **L-DEP** | Bloqueante: AUT-261 (contrato `AnomalyRecord`, `anomaly_fingerprint`, variantes Backend en `FrictionCodeDto`). |
| **L-SIZE** | Talla **M**. |
| **L-ANCHOR** | Evidencia locked: paths/line_refs/símbolos del refine-input; SHA `48602be3`. |
| **L-DOC** | Artefactos bajo `persist_ref` con norma `features-documentation-pattern` (un `.md` por fase + frontmatter). |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-TRACKER** | Sin semillas Kaizen bajo `docs/todos/` (jurisdicción Cumulo / `Kaizen_Alert_Required`). |
| **L-NON-GOALS** | Fuera de alcance: backfill histórico; prosa libre / NLP de fricción; acoplar IDE/NFT; mutar contrato wire de AUT-261; materializar `plan.md`/`tasks.md`/`spec.md` en esta fase. |

## Fuera de alcance

- Backfill o migración de histórico `executions/` / `clusters/`.
- Inferencia de fricción desde prosa libre.
- Dependencia `sddia-qa → execute-process`.
- Reabrir o alterar el contrato `AnomalyRecord` de AUT-261.
- Semillas Kaizen bajo `docs/todos/`.
- Edición de `_agent_handoff.md` (gestión automática del runtime).
- `spec.md` / `plan.md` / `tasks.md` (relevo Dedalo).

## AC (resumen)

| ID | Criterio |
|----|----------|
| CA-1 | `paths.telemetryAnomaliesRel: "anomalies/"` en Cúmulo; resolución dinámica sin abs host (DA-2). |
| CA-2 | `SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> record-friction --request-file <json> --json` → `rc=0`; persiste/acumula `AnomalyRecord` por fingerprint; `stdout` JSON con `success`/`fingerprint`/`status`/`occurrences`/`output_schema`; 0 abs DA-2. |
| CA-3 | Dos llamadas iguales → mismo fichero, `occurrences == 2`; sin backfill. |
| CA-4 | Tests `--lib` aislados: atómica, acumulación, ≤128 B, fail-closed, 0 DA-2. |
| CA-5 | `KA-TOR-01` verde; 0 regresiones PD de la semilla. |

## Evidencia locked (sin erosión)

`.SddIA/telemetry/anomalies` · `.SddIA/telemetry/executions` · `SddIA/core/cumulo.paths.json` · `SddIA/engine/execute-process/src/engine/fracture_dedup.rs` · `SddIA/engine/sddia-telemetry-rollup` · `SddIA/engine/sddia-telemetry-rollup/Cargo.toml` · `SddIA/engine/sddia-telemetry-rollup/src/adapters/friction_dedupe_fs.rs` · `SddIA/tools/sddia-qa/Cargo.toml` · `SddIA/tools/sddia-qa/src/main.rs` · L9 · L13 · L40 · L43 · L81 · L127 · L128 · L130 · L143 · L213 · L322 · `48602be3` · AUT-257 · AUT-261 · `Agent` · `AnomalyRecord` · `BoundaryBackend` · `DOMAIN_BLIND` · `FrictionCodeDto` · `KA-TOR-01` · `MAX_CLUSTER_FILENAME_BYTES` · `TempDir` · `anomaly_fingerprint` · `clusters/` · `duration_ms_impacted` · `ecryptfs` · `execute-process` · `execution_ids` · `fingerprint` · `last_seen_at_utc` · `occurrences` · `output_schema` · `pareto_score` · `paths` · `raw_code` · `record-friction` · `rework_ratio` · `sddia-qa` · `sddia-telemetry-rollup` · `status` · `stderr` · `stdout` · `telemetryAnomaliesRel` · `telemetryCardsRel` · `telemetryClustersRel` · `telemetryRollupsRel` · `telemetryRoot` · `tracker_refs`
