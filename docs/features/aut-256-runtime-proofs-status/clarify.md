---
feature_name: aut-256-runtime-proofs-status
created: "2026-12-15"
process: feature
purpose: Estabilizar contrato JSON de solo lectura runtime-proofs-status en sddia-qa (sustituye BYPASS_PROVISIONAL_IDE F4)
branch_name: feat/aut-256-runtime-proofs-status
persist_ref: docs/features/aut-256-runtime-proofs-status
document_id: PBI-CORE-RUNTIME-PROOFS-STATUS
tracker_ref: AUT-256
execution_id: "02441ebd-39a0-4d78-b3e0-e73d37b47347"
agent: mayeuta
---

# Clarificación — AUT-256

## Fricción

- Familia F4 (`CONTRABANDO_SUSTRATO`) usa `[BYPASS_PROVISIONAL_IDE]` (~20–25 % de bypasses Ciclo 2026-12-G, Guardrail de Densidad de Prompt) para inspeccionar atestaciones QA, `pr-merged`, recibos Merkle IOTA, tarjetas/clusters de telemetría, `events.redb`, `.bak` y `reanchor-queue` leyendo sustrato `.SddIA/` desde shell.
- Falta un subcomando determinista de solo lectura en `sddia-qa` que unifique esa consulta en un contrato JSON `DOMAIN_BLIND` sin contrabando de sustrato.
- Brecha F4 / Rama 1 `pr-close-governed`: las atestaciones deben exponerse con detalle estructurado `qa-attestation/1.0` (vigencia incluida), no solo conteo/nombres.

## Decisiones estabilizadas

| ID | Laudo |
|----|-------|
| L-CMD | Subcomando canónico: `runtime-proofs-status --json` en `sddia-qa`, con filtros opcionales `--tracker-ref <ITEM>`, `--commit <SHA>` y `--branch <BRANCH>`. Invocación APTO: `SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> runtime-proofs-status --json` (y variantes con filtros). |
| L-MOD | Módulo nuevo `SddIA/tools/sddia-qa/src/runtime_proofs_status.rs`; `pub mod runtime_proofs_status;` en `lib.rs` (junto a `repo_baseline_status` y `runtime_concurrency_status`); registro en `main.rs` (`usage()` L43–L81 y `match cmd` L213–L322). |
| L-PATHS | Resolver rutas lógicas **exclusivamente** desde `SddIA/core/cumulo.paths.json`: `eda_instance.proofs` (L112), `eda_instance.dlt_reanchor` (L113), `paths.telemetryRoot` (L127), `telemetryCardsRel` (L128), `telemetryClustersRel` (L130); rango ancla L110–L131. |
| L-JSON | Contrato JSON fijo (`DOMAIN_BLIND`, 0 rutas absolutas de host DA-2): bloques `pr_merged`, `dlt_anchor`, `qa_attestations`, `telemetry_cards`, `telemetry_clusters`, `runtime_store` (+ `success` bool si el patrón de hermanos lo exige en implementación). |
| L-PRM | `pr_merged`: por `tracker_ref` → existencia, tamaño, `merge_commit_hash`, `event_id`, `merged_at` desde `.SddIA/proofs/pr-merged/<ITEM>.json`. |
| L-DLT | `dlt_anchor`: localizar recibo Merkle IOTA en raíz de `proofs/` (`merkle_anchored`, `merkle_root`, `transaction_digest`) por `commit` (`merge_commit_hash`) o por `event_id` derivado de `pr-merged`; fichero típico `.SddIA/proofs/<event_id>.json`. |
| L-QA | `qa_attestations`: conteo + nombres relativos bajo `.SddIA/proofs/qa-attestations/` **y** detalle estructurado RO de cada atestación `qa-attestation/1.0` (`qa_attestation.rs`): `name`, `schema`, `branch`/`source_branch` (desde `branch`), `head_sha`, `tree_sha`, `verdict`, `qa_profile`, `issuer_process`/`author`, `correlation_id`, `execution_id`, `issued_at`, `ttl_secs`, vigencia (`is_valid` / `expired` / `age_secs` vs `issued_at + ttl_secs`). Filtro `--branch` aplica a este bloque. |
| L-CARD | `telemetry_cards`: existencia y tamaño en bytes por `tracker_ref` bajo `telemetryRoot` + `telemetryCardsRel`. |
| L-CLUS | `telemetry_clusters`: `count`, `max_name_bytes`, `within_128_bytes` (bool) y lista de infractores relativos (nombres > 128 B; margen seguro bajo límite `ecryptfs` 143 B). |
| L-RT | `runtime_store`: existencia y tamaño de `.SddIA/runtime/events.redb`, conteo de ficheros `.bak`, y estado de `reanchor-queue` (`total_entries`, `matching_refs` respecto a filtros activos). |
| L-RO | Estrictamente solo lectura: 0 mutaciones en `.SddIA/` ni Git. |
| L-DA2 | 0 rutas absolutas de host en la salida JSON (DA-2); solo tokens/basenames/relativos. |
| L-BLIND | Diseño `DOMAIN_BLIND`: agnóstico de cliente; sin hardcodear recuentos de binarios ni rutas abs en prod/tests. |
| L-TEST | Tests unitarios `--lib` en `TempDir`: resolución vía `cumulo.paths.json`, consulta `pr-merged` + recibo Merkle IOTA, `clusters/` con verificación `<= 128` B (+ infractores), conteo `.bak`, ausencia de rutas absolutas de host en JSON. |
| L-PLAN | `plan.md:phases` (fase posterior Tekton) debe alinear fases ejecutables con estrategia `--lib`/`TempDir` y verificación final DA-2 + `DOMAIN_BLIND`. |
| L-DEP | `depends_on: []`. |
| L-ANCHOR | Evidencia locked: `cumulo.paths.json`, `main.rs`, módulo nuevo, rutas `.SddIA/proofs|telemetry|runtime|dlt`, SHA `48602be3`, familia `CONTRABANDO_SUSTRATO`. |

## Fuera de alcance

- Mutaciones de `.SddIA/`, Git, reanchor, o escritura de atestaciones/recibos.
- Sustitución completa del Guardrail de Densidad de Prompt fuera de la familia F4/`BYPASS_PROVISIONAL_IDE`.
- Hardcodes de conteos de binarios o rutas absolutas de host en producción o tests.
- Semillas Kaizen bajo `docs/todos/` (jurisdicción Cumulo / `Kaizen_Alert_Required`).
- Edición de `_agent_handoff.md` (gestión automática del runtime).

## AC (resumen)

| ID | Criterio |
|----|----------|
| CA-1 | `SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> runtime-proofs-status --json` (y con `--tracker-ref` / `--commit` / `--branch`) → JSON válido con todos los bloques del contrato y 0 rutas absolutas (DA-2). |
| CA-2 | Identifica recibos Merkle IOTA por `event_id` (desde `pr-merged/<ITEM>.json`) y por `merge_commit_hash` en `.SddIA/proofs/<event_id>.json`. |
| CA-3 | `qa_attestations` incluye detalle `qa-attestation/1.0` con vigencia calculada; filtro `--branch` operativo. |
| CA-4 | `telemetry_clusters` reporta `count` / `max_name_bytes` / `within_128_bytes` + infractores relativos. |
| CA-5 | Tests `--lib` en `TempDir` validan paths vía `cumulo.paths.json`, `pr-merged`+Merkle, clusters ≤128 B, `.bak` y DA-2. |
| CA-6 | Diseño `DOMAIN_BLIND` (agnóstico de cliente). |

## Evidencia locked (sin erosión)

`.SddIA/dlt/reanchor-queue` · `.SddIA/proofs` · `.SddIA/proofs/pr-merged` · `.SddIA/runtime/events.redb` · `.SddIA/telemetry/cards` · `.SddIA/telemetry/clusters` · `SddIA/core/cumulo.paths.json` · `SddIA/engine/execute-process/src/engine/qa_attestation.rs` · `SddIA/tools/sddia-qa/src/lib.rs` · `SddIA/tools/sddia-qa/src/main.rs` · `SddIA/tools/sddia-qa/src/runtime_proofs_status.rs` · L110 · L112 · L113 · L127 · L128 · L130 · L131 · L213 · L322 · L43 · L81 · `48602be3` · `CONTRABANDO_SUSTRATO` · `DOMAIN_BLIND` · `TempDir` · `clusters/` · `commit` · `count` · `cumulo.paths.json` · `dlt_anchor` · `eda_instance.dlt_reanchor` · `eda_instance.proofs` · `event_id` · `events.redb` · `matching_refs` · `max_name_bytes` · `merge_commit_hash` · `merged_at` · `merkle_anchored` · `merkle_root` · `paths.telemetryRoot` · `pr-merged` · `pr_merged` · `proofs/` · `qa_attestations` · `reanchor-queue` · `runtime-proofs-status` · `runtime_store` · `sddia-qa` · `telemetryCardsRel` · `telemetryClustersRel` · `telemetry_cards` · `telemetry_clusters` · `total_entries` · `tracker_ref` · `transaction_digest` · `within_128_bytes`
