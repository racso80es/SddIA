---
feature_name: aut-256-runtime-proofs-status
created: "2026-12-15"
process: feature
branch_name: feat/aut-256-runtime-proofs-status
persist_ref: docs/features/aut-256-runtime-proofs-status
document_id: PBI-CORE-RUNTIME-PROOFS-STATUS
tracker_ref: AUT-256
execution_id: "02441ebd-39a0-4d78-b3e0-e73d37b47347"
---

# Objetivos — aut-256-runtime-proofs-status

## Misión

Incorporar el subcomando determinista de solo lectura `runtime-proofs-status` `--json` (filtros opcionales `--tracker-ref <ITEM>`, `--commit <SHA>`, `--branch <BRANCH>`) en `sddia-qa` para consultar atestaciones QA (`qa-attestation/1.0` con vigencia), pruebas `pr-merged`, recibos de anclaje DLT IOTA, tarjetas de telemetría, salud de `clusters/` (conteo, `max_name_bytes`, `within_128_bytes` + infractores), tamaño de `events.redb`, conteo `.bak` y estado de `reanchor-queue` sin leer sustrato `.SddIA/` desde shell. Sustituye los `[BYPASS_PROVISIONAL_IDE]` de la familia F4 (`CONTRABANDO_SUSTRATO`).

## Alcance

- Añadir `SddIA/tools/sddia-qa/src/runtime_proofs_status.rs`; export `pub mod runtime_proofs_status;` en `lib.rs`; registrar en `main.rs` (`usage()` L43–L81 y `match cmd` L213–L322).
- Resolver rutas solo desde `SddIA/core/cumulo.paths.json` (`eda_instance.proofs` L112, `eda_instance.dlt_reanchor` L113, `paths.telemetryRoot` L127, `telemetryCardsRel` L128, `telemetryClustersRel` L130; rango L110–L131).
- Contrato JSON `DOMAIN_BLIND` / DA-2 (0 rutas absolutas de host):
  - `pr_merged`: existencia, tamaño, `merge_commit_hash`, `event_id`, `merged_at` por `tracker_ref`.
  - `dlt_anchor`: `merkle_anchored`, `merkle_root`, `transaction_digest` por `commit` o `event_id`.
  - `qa_attestations`: conteo, nombres relativos y detalle estructurado RO (`name`, `schema`, `branch`/`source_branch`, `head_sha`, `tree_sha`, `verdict`, `qa_profile`, `issuer_process`/`author`, `correlation_id`, `execution_id`, `issued_at`, `ttl_secs`, `is_valid`/`expired`/`age_secs`).
  - `telemetry_cards`: existencia y tamaño en bytes por `tracker_ref`.
  - `telemetry_clusters`: `count`, `max_name_bytes`, `within_128_bytes`, infractores relativos.
  - `runtime_store`: `events.redb` (existencia/tamaño), conteo `.bak`, `reanchor-queue` (`total_entries`, `matching_refs`).
- Solo lectura (0 mutaciones `.SddIA/`/Git); sin hardcodes de conteos de binarios.
- Tests `--lib` en `TempDir` (paths vía `cumulo.paths.json`, `pr-merged`+Merkle IOTA, clusters ≤128 B, `.bak`, DA-2).
- `plan.md:phases` (Tekton) alineará fases ejecutables con `--lib`/`TempDir` y verificación DA-2 + `DOMAIN_BLIND`.
- Ancla locked: `SddIA/core/cumulo.paths.json` SHA `48602be3`. `depends_on: []`.

## Criterios de aceptación

1. `SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> runtime-proofs-status --json` (y con `--tracker-ref` / `--commit` / `--branch`) emite JSON válido con todos los bloques y 0 rutas absolutas de host (DA-2).
2. Identifica recibos Merkle IOTA por `event_id` derivado de `pr-merged/<ITEM>.json` y por `merge_commit_hash` en `.SddIA/proofs/<event_id>.json`.
3. `qa_attestations` expone detalle `qa-attestation/1.0` con vigencia; filtro `--branch` operativo.
4. `telemetry_clusters` valida nombres `<= 128` B e incluye infractores relativos.
5. Tests unitarios `--lib` en `TempDir` cubren resolución de paths, `pr-merged`+Merkle, clusters, `.bak` y DA-2.
6. Diseño `DOMAIN_BLIND` (agnóstico de cliente).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager` (operaciones de proceso/ecosistema).
- Documentación bajo `features-documentation-pattern` (`clarify.md` / `objectives.md`).
- Jerarquía: Acción → Agente → Skill → Tools.
- Persistencia piloto solo vía MCP `sddia-workspace-server` (aduana 1×N).
