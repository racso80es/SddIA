---
feature_name: telemetry-anomaly-recovery-hysteresis
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Estabilización de requisitos — auto-recuperación determinista con histéresis para anomalías de telemetría (AUT-264)
branch_name: feat/telemetry-anomaly-recovery-hysteresis
persist_ref: docs/features/telemetry-anomaly-recovery-hysteresis
document_id: AUT-264
tracker_ref: AUT-264
phase: mayeuta-stabilization
mayeuta_verdict: ok
norm_ref: features-documentation-pattern
agents: mayeuta
related:
  - AUT-263
  - AUT-262
  - AUT-261
  - SddIA/sddia-io/src/execution_telemetry_contracts.rs
  - SddIA/engine/sddia-telemetry-rollup
  - SddIA/engine/sddia-telemetry-rollup/Cargo.toml
  - SddIA/engine/sddia-telemetry-rollup/src/ports/anomaly_store.rs
  - SddIA/engine/sddia-telemetry-rollup/src/adapters/anomaly_fs.rs
  - SddIA/engine/execute-process/src/engine/handlers/phagocyte_recovered_fracture_pbis.rs
  - .SddIA/telemetry/anomalies
  - .SddIA/daemons/state/phagocytosed-fractures.json
execution_id: "5749a256-8b49-4ed5-a837-2d8273018721"
anchor_sha: "48602be3"
depends_on_sha: "402827a7"
effort_est: M
---

# Clarificación — telemetry-anomaly-recovery-hysteresis

Transcript Mayeuta (2026-12-16). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla AUT-264 (kaizen → feature): auto-recuperación determinista con histéresis; **0** preguntas abiertas bloqueantes.
Consume dependencia `depends_on: [AUT-263]` satisfecha en `main @ 402827a7`; ancla de crate `48602be3` / `SddIA/engine/sddia-telemetry-rollup/Cargo.toml`.

## D0 — Semilla y evidencia en fuente

| Hecho | Laudo |
|-------|-------|
| Fricción | Sin regla determinista de enfriamiento/cierre, `.SddIA/telemetry/anomalies/` acumula indefinidamente anomalías transitorias en `observed` / `pending_triage`. |
| Herencia descartada | `phagocyte_recovered_fracture_pbis.rs` L23–L91: solo modo fichero (`docs/todos/pending`; `0` fracturas en modo Linear), evalúa `trace_before_lock` de daemons y escribe ledger no idempotente `.SddIA/daemons/state/phagocytosed-fractures.json` (4081 entradas / 13 docs; inactivo desde `2026-09-07`). **No** es base de diseño. |
| Contrato | `AnomalyStatus::Recovered` existe (L214); `AnomalyRecord` (L220–L242) con `#[serde(deny_unknown_fields)]` — campos nuevos exigen `#[serde(default)]` (+ `skip_serializing_if` en `Option`). |
| Motor | Lógica nueva, pura y determinista en `sddia-telemetry-rollup`, desacoplada del fagocito y del ledger de daemons. |
| Puerto/adaptador | Extender `AnomalyStorePort` / `FsAnomalyStore` para listar + aplicar actualizaciones atómicas (`.json.tmp → rename`). |
| DAG / crates T2 | `sddia-io`, `sddia-telemetry-rollup`, consumidores `execute-process` y `sddia-qa`; fan-out `sddia-io` → binarios workspace para cierre `KA-TOR-01`. Sin `--workspace` en iteración (`cargo -p` selectivo). |
| Talla | **M**. |
| Anclas | SHA crate `48602be3`; dependencia AUT-263 en `main @ 402827a7`. |
| `execution_id` | `5749a256-8b49-4ed5-a837-2d8273018721` |
| Rama | `feat/telemetry-anomaly-recovery-hysteresis` |

## D1 — Matriz fricción × alcance estabilizado

| Afirmación (semilla) | Laudo |
|----------------------|-------|
| Campos retrocompatibles en `AnomalyRecord` (`recovered_at_utc`, contador histéresis) | **L-CONTRACT** / **L-SERDE** |
| Motor puro con `clean_windows_threshold` (default `N >= 1`) | **L-PURE** / **L-CFG** |
| Transiciones Observed/PendingTriage → Recovered por N ventanas limpias | **L-HYST** / **L-TRANS** |
| Reaparición reinicia contador; Recovered reaparece → reactivar | **L-RESET** / **L-REACT** |
| Idempotencia sobre Recovered (0 escrituras redundantes) | **L-IDEM** |
| Inmutabilidad Promoted/Linked/Dismissed | **L-TERM** |
| Extensión puerto/adaptador list+update atómico; ≤128 B; DA-2; DOMAIN_BLIND | **L-PORT** / **L-ATOMIC** / **L-NAME** / **L-DA2** / **L-BLIND** |
| 0 acoplamiento al fagocito / ledger daemons | **L-DECOUPLE** |
| Tests `--lib` TempDir + KA-TOR-01 | **L-TEST** / **L-KATOR** |
| Métrica 100 % transitorias → recovered; 0 falsos cierres; 0 regresión PD | **L-METRIC** / **L-BASE** |

## D2 — Laudos (qué / por qué; sin diseño ejecutable)

| ID | Laudo |
|----|-------|
| **L-CONTRACT** | Extender `AnomalyRecord` en `execution_telemetry_contracts.rs` con `recovered_at_utc: Option<String>` y contador de ventanas limpias consecutivas (`clean_windows_count: u64` o equivalente canónico). `AnomalyStatus::Recovered` ya existe; no reinventar el enum. |
| **L-SERDE** | Todo campo nuevo MUST llevar `#[serde(default)]`; `Option<String>` además `skip_serializing_if = "Option::is_none"` para preservar deserialización de JSON ya en disco bajo `deny_unknown_fields`. |
| **L-CRATES** | Documentar crates afectados para `cargo -p` en Tiempo 2: lib `sddia-io`, `sddia-telemetry-rollup`, consumidores directos `execute-process` y `sddia-qa`; señalizar fan-out de `sddia-io` sobre binarios del workspace para cierre `KA-TOR-01` (sin `--workspace` en iteración). |
| **L-PURE** | Núcleo de histéresis puro y determinista en `sddia-telemetry-rollup`: **0** `std::fs` y **0** reloj de sistema directo en el núcleo (instante evaluado inyectado: `evaluated_at_utc`). |
| **L-CFG** | Configuración explícita `clean_windows_threshold: u64` con default determinista `N >= 1`. |
| **L-HYST** | Si un `fingerprint` **no** reaparece en la ventana/ejecución evaluada y su estado es `Observed` o `PendingTriage`, incrementar el contador de ventanas limpias consecutivas. |
| **L-TRANS** | Al alcanzar `clean_windows_count >= clean_windows_threshold`, transicionar atómicamente a `AnomalyStatus::Recovered` con `recovered_at_utc = Some(evaluated_at_utc)`. |
| **L-RESET** | Si el mismo `fingerprint` reaparece antes de alcanzar `N`, reiniciar contador a `0` y mantener `recovered_at_utc = None`. |
| **L-REACT** | Si reaparece estando en `Recovered`: reiniciar contador a `0`, limpiar `recovered_at_utc = None` y reactivar según regla determinista en `accumulate` / `record_pending_triage`. |
| **L-IDEM** | Re-ejecutar el barrido sobre registros ya en `Recovered` es estrictamente idempotente (**0** escrituras redundantes; contraste con 4081 entradas del ledger heredado). |
| **L-TERM** | **Nunca** transicionar a `Recovered` ni modificar anomalías en `Promoted`, `Linked` o `Dismissed` (estados terminales/gobernados). |
| **L-PORT** | Extender `AnomalyStorePort` y `FsAnomalyStore` para listar anomalías persistidas y aplicar/persistir actualizaciones atómicas del barrido de histéresis. |
| **L-ATOMIC** | Persistencia `.json.tmp → rename` (patrón ya canónico del almacén). |
| **L-NAME** | Respetar `file_name.len() <= 128` B (holgura ecryptfs ≈ 143 B). |
| **L-DA2** | **0** rutas absolutas de host en disco, resolución y salidas (solo relativos/tokens/basenames). |
| **L-BLIND** | Diseño `DOMAIN_BLIND`: cero referencias a clientes concretos ni IDE. |
| **L-DECOUPLE** | **0** cambios, imports ni dependencias sobre `phagocyte_recovered_fracture_pbis.rs` ni `.SddIA/daemons/state/phagocytosed-fractures.json`. |
| **L-TEST** | Pruebas unitarias `--lib` con `TempDir`: (1) `N-1` ventanas limpias permanece activa; (2) ventana `N` → `Recovered` + `recovered_at_utc`; (3) reaparición intermedia reinicia contador; (4) inmutabilidad `Promoted`/`Linked`/`Dismissed`; (5) deserialización JSON sin campos nuevos; (6) idempotencia al re-barrer. |
| **L-KATOR** | `KA-TOR-01` verde (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`). |
| **L-METRIC** | **100 %** de anomalías transitorias en `observed`/`pending_triage` sin reaparición durante `N` ventanas limpias transicionan a `recovered` de forma idempotente (**1** actualización por transición de estado). |
| **L-BASE** | **0** falsos cierres sobre `Promoted`/`Linked`/`Dismissed`; **0** regresiones PD citadas (`77` `[BYPASS_PROVISIONAL_IDE]`, `15.0`/PBI en `2026-12-G`; `rework_ratio` tarjetas `0.000`, diario `0.698` en `2026-12-15`) — oráculo Dedalo/Argos. |
| **L-DEP** | Bloqueante satisfecho: AUT-263 en `main @ 402827a7`. |
| **L-SIZE** | Talla **M**. |
| **L-ANCHOR** | Evidencia locked de la semilla; anclas `48602be3` / `402827a7`. |
| **L-DOC** | Artefactos bajo `persist_ref` con norma `features-documentation-pattern` (un `.md` por fase + frontmatter). |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-TRACKER** | Sin semillas Kaizen bajo `docs/todos/` (jurisdicción Cumulo / `Kaizen_Alert_Required`). |
| **L-NON-GOALS** | Fuera de alcance: reutilizar/extender fagocito o ledger `phagocytosed-fractures.json`; backfill histórico de anomalías; mutar estados `Promoted`/`Linked`/`Dismissed`; materializar `plan.md`/`tasks.md`/`spec.md` en esta fase. |

## Fuera de alcance

- Reutilizar o acoplar `phagocyte_recovered_fracture_pbis.rs` / `.SddIA/daemons/state/phagocytosed-fractures.json`.
- Backfill o migración masiva de histórico de anomalías.
- Transicionar o mutar `Promoted`, `Linked` o `Dismissed`.
- Semillas Kaizen bajo `docs/todos/`.
- Edición de `_agent_handoff.md` (gestión automática del runtime).
- `spec.md` / `plan.md` / `tasks.md` (relevo Dedalo).

## AC (resumen)

| ID | Criterio |
|----|----------|
| CA-1 | Campos nuevos en `AnomalyRecord` con `#[serde(default)]`; JSON legado sin campos nuevos deserializa. |
| CA-2 | Tras `N` ventanas limpias consecutivas, `Observed`/`PendingTriage` → `Recovered` con `recovered_at_utc`; `N-1` permanece activa. |
| CA-3 | Reaparición reinicia contador; reaparición en `Recovered` reactiva según regla determinista. |
| CA-4 | `Promoted`/`Linked`/`Dismissed` inmutables ante el barrido; re-barrido sobre `Recovered` = 0 escrituras. |
| CA-5 | Puerto/adaptador list+update atómico; ≤128 B; 0 DA-2; DOMAIN_BLIND; 0 acoplamiento al fagocito. |
| CA-6 | Tests `--lib` TempDir cubren CA-1…CA-4; `KA-TOR-01` verde; 0 regresión PD de semilla. |

## Evidencia locked (sin erosión)

`.SddIA/daemons/state/phagocytosed-fractures.json` · `.SddIA/telemetry/anomalies` · `SddIA/engine/execute-process/src/engine/handlers/phagocyte_recovered_fracture_pbis.rs` · `SddIA/engine/sddia-telemetry-rollup` · `SddIA/engine/sddia-telemetry-rollup/Cargo.toml` · `SddIA/sddia-io/src/execution_telemetry_contracts.rs` · L23 · L91 · L208–L242 · `48602be3` · `402827a7` · AUT-263 · `AnomalyRecord` · `AnomalyStatus` · `AnomalyStatus::Recovered` · `Observed` · `PendingTriage` · `Promoted` · `Linked` · `Dismissed` · `Recovered` · `recovered_at_utc` · `fingerprint` · `TempDir` · `ecryptfs` · `DOMAIN_BLIND` · `KA-TOR-01` · `trace_before_lock` · `docs/todos/pending` · `rework_ratio`
