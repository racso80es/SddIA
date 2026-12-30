---
feature_name: sddia-audit-kit
created: "2026-12-30"
updated: "2026-12-30"
process: feature
branch_name: feat/sddia-audit-kit
persist_ref: docs/features/sddia-audit-kit
pbi_ref: AUT-356
document_id: PBI-AUD-2
execution_id: "b31627c0-ef28-4fff-bba8-040a58175b17"
refinement_execution_id: "df7bdfce-043e-468c-a807-19916e42fd3f"
norm_ref: features-documentation-pattern
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: sddia-audit-kit-satellite-snapshot-persist-p7-zero-fat
phase: Estabilización de Requisitos
agents: mayeuta
effort_est: M
value_class: BLINDAJE
depends_on:
  - AUT-355
---

# Objetivos — sddia-audit-kit

## Misión

Forjar la cápsula satélite Rust **`SddIA/tools/sddia-audit-kit`** (`dynamic_asset/1.0`, `nft_ready: true`, `capsule-json-io v2`, agnóstica de proveedor/modelo LLM) con dos operaciones cerradas:

- **`snapshot`** — agrega de forma determinista el estado Canal 1 (`sddia-qa` sellado) y la evidencia `git log --stat` preinyectada, acotada por `window_days`/`scope_paths`, con 0 rutas absolutas (DA-2) y 0 secretos `.env`.
- **`persist`** — valida `AuditReportPayload` (AUT-355), hidrata `ArtifactEnvelope<AuditReportPayload, AuditReportDerived>` con integridad `state_sha256` + `narrative_sha256` vía `DualArtifactStore`, rechaza `DerivedMismatch` y escribe el par atómico `.json` + `.md` solo bajo `.SddIA/audits/<YYYY-MM>/<execution_id>/`.

**Por qué:** AUT-355 cerró el contrato del informe de auditoría pero no existe cápsula que lo produzca ni lo persista. Sin ella, las auditorías recurrentes arriesgan filtrar rutas host o secretos, persistir sin sobre/integridad, engordar `execute-process` (P7) o mutar Git/Linear durante la auditoría.

## Punto objetivo

> **O-AUD-2:** `tool:sddia-audit-kit#snapshot` devuelve un agregado Canal 1 + Git saneado y determinista; `tool:sddia-audit-kit#persist` produce `.SddIA/audits/<YYYY-MM>/<execution_id>/audit-report.{json,md}` con envelope íntegro y `narrative_md` fuera del JSON; P7 intacta; cápsulas saneadas sin número mágico.

## Alcance

| Dentro | Fuera |
|--------|-------|
| Crate `SddIA/tools/sddia-audit-kit` + manifiesto `SddIA/tools/sddia-audit-kit.md` / índice tools | Cambios en `execute-process`, `sddia-core`, `sddia-io` |
| Ops cerradas `snapshot` / `persist` con `validate_meta` v2 | Ops adicionales (`read`, `seal`, `patch_state`, …) |
| Adaptador FS local que implementa el trait `DualArtifactStore` | Dependencia del códice `sw-cycle-persist`; adaptador FS genérico en Core |
| Invocación de solo lectura del binario sellado `sddia-qa` (7 subcomandos `--json`) | Enlazar `sddia-qa` / `sddia-telemetry-rollup` / `sddia-aduana` como lib |
| `git log --stat` preinyectado en request, filtrado por ventana/paths | Lanzar `git` desde la cápsula; nueva op `log` en `git-manager` |
| Saneador DA-2 + secretos sobre salida de `snapshot` | Lectura/carga de `.env` |
| `as_of` explícito como reloj | Reloj de sistema |
| Persistencia en `.SddIA/audits/<YYYY-MM>/<execution_id>/` | Mutación Git/worktree, Linear, red |
| Compilación selectiva + resellado release/debug | `cargo build --workspace` |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | Cápsula satélite v2 con deps cerradas | AC-1 |
| **O2** | Snapshot Canal 1 + Git saneado y determinista | AC-2 |
| **O3** | Persist dual íntegro y confinado | AC-3 |
| **O4** | Binarios forjados y resellados | AC-4 |
| **O5** | Tests y paridad de contratos verdes | AC-5 |
| **O6** | Inventario de cápsulas saneado | AC-6 |
| **O7** | Barrera P7 intacta | AC-7 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | Crate `SddIA/tools/sddia-audit-kit` implementado como `dynamic_asset/1.0`, `nft_ready: true`, `capsule-json-io v2`, con operaciones cerradas `snapshot` y `persist`; deps exactamente `sddia-audit-contracts`, `sddia-core`, `sddia-io`, `serde`, `serde_json`; `AuditReportPayload` y `GitSha40` consumidos desde `sddia-audit-contracts`; `meta.schemaVersion == "2.0"`, `entityKind == "tool"`, `entityId == "sddia-audit-kit"`. |
| **AC-2** | `snapshot` agrega Canal 1 (`runtime-concurrency-status`, `repo-baseline-status`, `capabilities-manifest`, `verify-compiled-capsules`, `verify-contracts-parity`, `telemetry-rollup`, `list-anomalies`) + `git log --stat` acotado por `window_days`/`scope_paths` con 0 rutas absolutas DA-2 y 0 secretos `.env`; fuentes ausentes/fallidas declaradas en `unverified_gaps`. |
| **AC-3** | `persist` valida `AuditReportPayload`, hidrata `ArtifactEnvelope<AuditReportPayload, AuditReportDerived>` (`identity`/`producer`/`derived`/`integrity`) vía `DualArtifactStore`, rechaza `CycleArtifactStoreError::DerivedMismatch` sin escribir, mantiene `narrative_md` fuera del JSON y escribe el par atómico `.json` + `.md` exclusivamente en `.SddIA/audits/<YYYY-MM>/<execution_id>/`, sin mutar Git/worktree ni Linear. |
| **AC-4** | Compilación selectiva `-p sddia-audit-kit` (y dependientes stale, sin `--workspace`) en `release` + `debug` con `CARGO_TARGET_DIR=SddIA/target`; resellado en ambos perfiles (`execute-process --seal-capsules --inputs-file /tmp/...` con `names`, `write_genome: false`, `write_witness: true`). |
| **AC-5** | `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p sddia-audit-kit -p sddia-audit-contracts --lib` verde (0 DA-2, rechazo `DerivedMismatch`, atomicidad `.json` + `.md`, límite `ecryptfs <= 128 B`) + `sddia-qa verify-contracts-parity --json` verde. |
| **AC-6** | `sddia-qa verify-compiled-capsules --json` (KA-TOR-01) verde por invariante: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; sin hardcodear `42` ni `43`. |
| **AC-7** | Barrera P7: `0` cambios en `SddIA/engine/execute-process/`, `0` en `SddIA/sddia-core/`, `0 B` en `SddIA/sddia-io/`, `0` dependencias prohibidas (`lancedb`, `arrow`, `tokio`, `ureq`) en `SddIA/tools/sddia-qa/Cargo.toml`. |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-356** (Linear; canal tracker AUT-356) |
| Semilla | **PBI-AUD-2** refinada (`refine-item` `df7bdfce-…`, verdict `refined`) |
| Dependencia | **AUT-355** / PBI-AUD-1 — `Done` (`accept-pr`) |
| Core solo trae `DualArtifactStore` en memoria | Adaptador FS local en la cápsula (**L-STORE**) |
| `git-manager` sin op `log` | `git log --stat` preinyectado (**L-GIT**) |
| `.SddIA/audits/` inexistente | La cápsula crea el árbol bajo esa raíz únicamente |
| HEAD de referencia DoR | `a051992438e2bce77366d0eed0a5b6f251271767` |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dédalo: `spec.md` / `plan.md` |
| `execution_id` | `b31627c0-ef28-4fff-bba8-040a58175b17` |

## No objetivos

- Cablear la cápsula en `execute-process` (handlers, ramas `match process_name`, deps).
- Añadir adaptador FS genérico a `sddia-core` o añadir op `log` a `skill:git-manager`.
- Generar el contenido analítico de la auditoría (hallazgos/PBI candidatos): la cápsula agrega y persiste, no audita.
- Sellado (`seal`) del informe o publicación inmutable (IOTA/NFT).
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

- **AUT-355** (PBI-AUD-1) — `Done`; `sddia-audit-contracts` + `sddia.audit.report.schema.json`.
- SSOT: `cycle_artifact_store/*` (Core), `tools/sw-cycle-persist` (patrón), `skills/git-manager` (ops), `tools/sddia-qa` (Canal 1), `SddIA/core/cumulo.paths.json`.
- Norma `features-documentation-pattern`.
- Clarificaciones canónicas: `clarify.md`.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Barrera P7 «Cero Engorde»
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
