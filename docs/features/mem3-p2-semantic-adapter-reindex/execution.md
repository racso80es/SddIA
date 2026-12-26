---

feature_name: mem3-p2-semantic-adapter-reindex
created: "2026-12-26"
updated: "2026-12-26"
process: feature
branch_name: feat/mem3-p2-semantic-adapter-reindex
persist_ref: docs/features/mem3-p2-semantic-adapter-reindex
pbi_ref: AUT-348
document_id: PBI-CORE-MEM3-P2-SEMANTIC-ADAPTER-REINDEX
agent: tekton
phase: ejecucion
phases_closed:
  - T0-ola0-oracle-red
  - T1-gemini-http-embed
  - T2-inject-repos-guard
  - T3-satellite-reindex
  - T4-verify-ac-capsules
execution_id: "0cdb9013-4992-48b0-9aff-368e22d34223"
---
# Ejecución — mem3-p2-semantic-adapter-reindex

## T0 — Oráculo rojo

Materializado `oracle-red.log`: fallo pre-implementación AC-5 (`gemini-http-embed` ausente, exit 101).

## T1 — gemini-http-embed

Crate lib-only bajo `SddIA/tools/gemini-http-embed/`; suite contractual con mock lab; sin `main.rs`.

## T2 — Repos LanceDB

Inyección `EmbeddingPort`, `extract_atom_payload_text`, guardia fail-closed, `compact_versions` en preferences.

## T3 — Satélite

`lib+bin`, `env_key`, `resolve_embedding_port`, operación `reindex`.

## T4 — Verificación

AC-5 verde (47 tests `--lib` en forja previa); build selectivo `lancedb-memory-adapter` release/debug; rebuild 42 bins stale + `--seal-capsules` release/debug (`count_ok=42`); KA-TOR invariante verde; `oracle-green.log` (resumen) en forja previa.

## T4.1 — Remediación AC-4 (turno `0cdb9013-…`)

Tests `--lib` deterministas para `reindex` (satélite) y `reindex_embeddings` (×4 repos): fixture heterogéneo (sello `sddia-local-hashing-v1` vs puerto `gemini-embedding-001`), `dry_run`, preservación de campos, idempotencia (`reindexed_count == 0` en segunda pasada), `table: all` con tablas ausentes → `skipped` sin error.

Comando AC-5 re-ejecutado: **56 passed**, **0 failed** (`4+18+10+9+8+7`); stdout en `oracle-green.log`.

Build `lancedb-memory-adapter` release + dev; `--seal-capsules` solo `lancedb-memory-adapter` (release + debug, `write_witness: true`, `write_genome: false`).

KA-TOR: `binary_count=42`, `crate_count=42`, `stale_count=0`, `missing_count=0`, `success=true` (JSON anexo en `oracle-green.log`).

## T4.2 — Remediación REGRESSION_EXECUTE_PROCESS_LAB (turno lab-embedding)

`#[cfg(test)]` en `aiua_stimulus.rs`: `LabLocalHashingEmbeddingGuard` fija `SDDIA_EMBEDDING_PROVIDER=local-hashing` antes de invocar el binario debug `lancedb-memory-adapter` (fail-closed del satélite).

`cargo test -p execute-process --lib aiua_stimulus` → **11 passed**, **0 failed** (stdout en `oracle-green.log`).

Retirado efímero no versionado `lab-linear-store.json` (bóveda instancia; no superficie de entrega).

Build `execute-process` release + dev; `--seal-capsules` execute-process (+ rebuild/resellado `sddia-qa` por `source_drift`); KA-TOR invariante verde.

## T4.3 — Remediación AC-3 (turno `0cdb9013-…`)

Tests `--lib` añadidos en `#[cfg(test)]` de los 4 repos Lance (`ModelMismatch` + `DimensionMismatch` por columna `embedding_dim` en consulta vectorial) y en satélite (`ac3_product_sources_exclude_local_hashing_embedder` vía `include_str!`). Mutex `ENV_LOCK` en `env_key.rs`.

Barrido lectura `spec.md` §9 (AC-1…AC-5): oráculos mecánicos locales presentes para AC-1 (suite mock), AC-2 (clave OS≻bóveda + mutex), AC-3 (esta sección), AC-4 (T4.1), AC-5 (comando `--lib` + KA-TOR). Pendiente custodia Argos: diff `sddia-io` vía git-manager, DCC stdout, re-ejecución formal con `RUSTFLAGS=-Dwarnings` explícito.

Comando AC-5: **64 passed**, **0 failed** (`4+19+11+11+10+9`); stdout en `oracle-green.log` (T4.3).

Build `lancedb-memory-adapter` release + debug; `--seal-capsules` solo `lancedb-memory-adapter` (witnesses release+debug). KA-TOR: `binary_count=42`, `stale_count=0`, `missing_count=0`, `success=true`.

F1/F2 post (sddia-qa): `safe_to_mutate=true`, `git_index_lock=false`, rama `feat/mem3-p2-semantic-adapter-reindex`, `head_short=f8a40f8c`, `porcelain_count=17` (± `env_key.rs`).

## Estado Git

Sin commit ni push; rama `feat/mem3-p2-semantic-adapter-reindex`, `HEAD` `f8a40f8c` (+ cambios locales AC-4 + lab-regression + `persist_ref`).