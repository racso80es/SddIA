---
feature_name: aut-370-productores-v2-epoch-aware
created: "2026-12-31"
updated: "2026-12-31"
process: feature
purpose: Estabilización Mayeuta — AUT-370 (PBI-4b) productores y escritores de ciclo epoch-aware (workspace_init, ppr_review_verdict, lifecycle_phase_action, pbi_archive) con guarda de transición v1 por defecto
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/aut-370-productores-v2-epoch-aware
persist_ref: docs/features/aut-370-productores-v2-epoch-aware
pbi_ref: AUT-370
tracker_ref: AUT-370
execution_id: "6624254c-e539-42f2-82bf-7c50d699ca8c"
refinement_execution_id: "37ebd309-1e15-41cc-885f-e57ef3bf8df2"
norm_ref: features-documentation-pattern
value_class: ARQUITECTURA
effort_est: M
priority: high
mayeuta_verdict: ok
laudo: aut-370-productores-epoch-aware-genesis-opt-in-detect-epoch-authority
open_decisions: 0
audit_source: .SddIA/audits/1970-01/9c8b5eb8-0dc5-46ba-b897-35ac4bd4bf6e/audit-report.json
audit_findings:
  - WZ-E1-01
  - WZ-E1-02
  - WZ-E1-05
depends_on:
  - AUT-369
---

# Clarificación — aut-370-productores-v2-epoch-aware

Transcript Mayeuta (2026-12-31). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: **AUT-370** `PBI-CORE-PERSISTENCIA-V2-4B-PRODUCTORES-EPOCH-AWARE` (`refine-item` `37ebd309-1e15-41cc-885f-e57ef3bf8df2`, verdict `refined`, `open_questions: []`).
Provider Linear: sin copia bajo `docs/todos/`. Semilla canónica: ítem refinado `AUT-370` (`refine-item` `37ebd309-1e15-41cc-885f-e57ef3bf8df2`).
Anclaje: workspace-init recreó `feat/aut-370-productores-v2-epoch-aware` desde `main` actualizado con `origin/main` (`phase_reports.json` del workspace `6624254c…`). `git_status` (git-manager): único cambio `?? docs/features/aut-370-productores-v2-epoch-aware/`.
Esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después (`stop_after: [design]`).

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `aut-370-productores-v2-epoch-aware` |
| Rama | `feat/aut-370-productores-v2-epoch-aware` |
| `persist_ref` | `docs/features/aut-370-productores-v2-epoch-aware` |
| Tracker | **AUT-370** (Linear), `type: pbi`, `project_slug: core` |
| `execution_id` | `6624254c-e539-42f2-82bf-7c50d699ca8c` |
| Refine previo | `37ebd309-1e15-41cc-885f-e57ef3bf8df2` — DoR cerrado |
| Dependencia | **AUT-369** (PBI-4a, hardening Piso 2). Índice: `bug-fix` `412efc4a…` `completed`, `accept-pr` `b5ea1f31…` `completed` (`docs/fixes/aut-369`) |
| Habilita | PBI-4d (junto con PBI-4c) |
| Stop planning | esta parada: `clarify.md` + `objectives.md` |

**Peaje:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| `detect_epoch` devuelve `V2Strict` **solo** si existe algún `{slot}.json`; un expediente vacío o solo-`.md` es `V1ReadOnly`; `.json` + `.md` huérfano de otro slot → `Err(MixedSchemaVersion)` | `sw-cycle-persist/src/epoch.rs` (`detect_epoch`, `census_is_mixed`, `any_slot_json`) |
| Slots pareados: `objectives`, `plan`, `execution`, `validacion` | `sw-cycle-persist/src/slots.rs` `PAIRED_SLOTS` |
| `ObjectivesPayloadV2` exige `criteria` no vacío (`validate_objectives_payload`) | `sw-cycle-persist/src/dto_v2/objectives.rs` |
| `ValidacionPayloadV2` incluye `pbi_archived: bool` y SHAs `validated_*_sha: Option<GitSha40>`; `ExecutionDerivedV2.blocked_ids` existe | `dto_v2/validacion.rs`, `dto_v2/execution.rs` |
| `FsDualArtifactStore` (reexportado en `sw_cycle_persist`) aplica `NarrativeIntegrityMismatch` / `MixedSchemaVersion` | `sw-cycle-persist/src/fs_dual_store.rs` L17, L68, L151, L168 |
| `read_validacion` y `check_open_acs` **ya** bifurcan por `detect_epoch` (v2 proyecta desde `validacion.json` / `objectives.json`) | `ops/read_validacion.rs`, `ops/check_open_acs.rs` (AUT-369 / MAN-60) |
| `workspace_init` escribe solo `objectives.md` v1: `fs::write` (L916) o `materialize_objectives` (L940); sin `criteria`; en reentrada muta in-place (`upsert_execution_id_file` L918, `upsert_execution_id_in_markdown` L945) | `engine/workspace_init.rs` L890–L952; acta `WZ-E1-01` |
| `materialize_validacion_after_veredicto` usa Imprenta y escribe solo `validacion.md` con `fs::write` (L107) | `engine/ppr_review_verdict.rs` L73–L108; acta `WZ-E1-02` |
| `persist_forge_artifacts_ready` comprueba solo `implementation.md` + `execution.md`; `validacion_blocks_delivery_close` exige `validacion.md` y lee vía `read_cycle_validacion` (ya epoch-aware) | `engine/lifecycle_phase_action.rs` L55–L130; acta `WZ-E1-05` |
| `capsule_feature_pbi_archive` lee `global` vía `read_cycle_validacion` pero `pbi_archived` desde **frontmatter YAML** de `validacion.md` (`read_frontmatter_map`, L2039) | `engine/phase_capsules.rs` L1975–L2065 |
| `sw-cycle-persist` ya es dependencia de `execute-process` | `SddIA/engine/execute-process/Cargo.toml` |
| `git_status`: árbol limpio salvo el directorio de esta feature | `git_status` vía git-manager |

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Activar v2 por defecto en `workspace_init` | *Ruptura CI v1 / adelantar PBI-4d* | **L-GUARD** — opt-in explícito; por defecto v1. |
| L-02 | Fiarse de `detect_epoch` para decidir la génesis | *Fisura real*: en expediente nuevo siempre da `V1ReadOnly`, nunca emitiría v2 | **L-GENESIS** — opt-in decide solo la génesis; `detect_epoch` es autoridad para expedientes existentes. |
| L-03 | Aplicar opt-in v2 sobre un expediente v1 con `.md` previos | *Split-brain* (`MixedSchemaVersion`) | **L-V1RO** — expediente v1 existente permanece v1, sin conversión. |
| L-04 | Ignorar opt-in ausente en un expediente ya v2 y escribir `.md` v1 | *Split-brain inverso* | **L-AUTH** — expediente v2 existente opera v2 aunque no haya opt-in. |
| L-05 | Tocar `imprenta.rs` o `sddia-io` para mapear el veredicto | *Violación P7 / KA-TOR-01* | **L-P7** — proyección agnóstica `VerdictProjectionInput → ValidacionPayloadV2` en `sw-cycle-persist` + cableado fino en `execute-process` (0 B en `sddia-io` y `sddia-core`). |
| L-06 | Semilla de criterio sintética en `bug-fix` cuando no se extrae nada | *Falso verde* | **L-CRITERIA** — `bug-fix` v2 sin criterio extraíble → fail-closed. |
| L-07 | Convertir en v2 a los escritores de agentes (`plan.md`, `execution.md`) o los gates (`apto_coherence`, `parental`, `done`) | *Alcance PBI-4c* | **L-SCOPE** — fuera. |
| L-08 | Rellenar `validated_*_sha` / `diff_digest` v2 | *Alcance PBI-4d* | **L-SEAL** — `None` permitido hasta PBI-4d. |
| L-09 | Migrar o reescribir expedientes históricos | *Mutación destructiva* | **L-V1RO**. |
| L-10 | Materializar semilla Kaizen en `docs/todos/` | *Jurisdicción KM* | **L-TRACKER**. |
| L-11 | Fijar conteo mágico de binarios | *Oráculo frágil* | **L-CAPSULE**. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | Los cuatro productores/escritores (`workspace_init`, `ppr_review_verdict`, `lifecycle_phase_action`, `capsule_feature_pbi_archive`) operan epoch-aware sobre `sw-cycle-persist` v2 sin split-brain, con v1 como comportamiento por defecto. |
| **L-GUARD** | Guarda de transición (Protocolo de Acero): la génesis v2 exige opt-in explícito. Sin opt-in, la salida es idéntica a la actual para expedientes nuevos y v1. Dedalo fija el nombre y canal del opt-in (input de proceso y/o variable de entorno) y lo documenta en `spec.md`. |
| **L-GENESIS** | El opt-in solo decide la época de un expediente **nuevo** (ningún slot pareado presente). Con opt-in, `workspace_init` emite el par `objectives.{json,md}` vía `FsDualArtifactStore`. |
| **L-AUTH** | Para expedientes existentes la autoridad es `detect_epoch`: `V2Strict` → los productores escriben/leen v2 aunque no haya opt-in; `V1ReadOnly` → v1. |
| **L-V1RO** | Un expediente v1 existente nunca se convierte a v2 (ni con opt-in) y no sufre mutaciones destructivas; el comportamiento v1 vigente (incluido `upsert_execution_id`) se conserva para v1. |
| **L-MIXED** | `Err(MixedSchemaVersion)` de `detect_epoch` es fail-closed en los cuatro productores: se propaga como error, sin fallback a v1. |
| **L-REENTRY-V2** | En reentrada sobre `V2Strict`, `workspace_init` no muta `objectives.md` in-place; `integrity.narrative_sha256` queda intacto. Si el `execution_id` debe registrarse, Dedalo decide el canal (sin tocar la narrativa). |
| **L-CRITERIA** | En génesis v2: `bug-fix` extrae `criteria` (≥ 1) de forma determinista desde la sección `Criterio de cierre` y/o identificadores `AC-*` de la semilla refinada; sin criterio extraíble → error fail-closed. `feature` / `refactorization`: si no hay `AC-*`, una única semilla determinista tipada. Mismo input → mismos `criteria` (id, nombre, orden). Estado inicial `open`. |
| **L-PPR** | `materialize_validacion_after_veredicto` bifurca por `detect_epoch`: `V2Strict` → proyección `ReviewVerdictDto → ValidacionPayloadV2` + narrativa, escritura con `FsDualArtifactStore`; `V1ReadOnly` → ruta Imprenta actual sin cambios. |
| **L-SEAL** | En el mapeo v2, `validated_base_sha` / `validated_head_sha` / `validated_tree_sha` / `diff_digest` pueden ser `None` hasta PBI-4d. Dedalo fija el mapeo de `global`, `checks`, `git_changes`, `pbi_archived` y `non_blocking_findings` desde el DTO. |
| **L-LIFECYCLE** | En `V2Strict`, `persist_forge_artifacts_ready` y `validacion_blocks_delivery_close` deciden sobre `execution.json` / `validacion.json` (incluido `ExecutionDerivedV2.blocked_ids` cuando aplique), sin frontmatter YAML de `.md`. `V1ReadOnly` sin cambios. |
| **L-ARCHIVE** | En `V2Strict`, `capsule_feature_pbi_archive` lee `pbi_archived` de `ValidacionPayloadV2` (`validacion.json`), no de `read_frontmatter_map(validacion.md)`. `V1ReadOnly` sin cambios. |
| **L-P7** | Barrera P7: 0 cambios en `SddIA/sddia-core/`; 0 B en `SddIA/sddia-io/` (incl. `imprenta.rs`); 0 handlers y 0 dependencias nuevas en `SddIA/engine/execute-process/Cargo.toml`. |
| **L-DA2** | 0 rutas absolutas de host en artefactos v2 emitidos ni en payloads de fase nuevos. |
| **L-TEST** | `--lib` de `execute-process` con `RUSTFLAGS="-Dwarnings"` vía `sddia-qa run-cargo-test`, con `FakeArtifactFs`/TempDir: génesis sin opt-in = v1; génesis con opt-in = par v2 válido; `bug-fix` con `Criterio de cierre`/`AC-*` → `criteria ≥ 1`; `bug-fix` sin criterio → error; reentrada v2 conserva `narrative_sha256`; reentrada v1 conserva comportamiento; mixed → error; `ppr_review_verdict` v1 (Imprenta) y v2 (dual); lifecycle/archive v1 y v2. |
| **L-CAPSULE** | `KA-TOR-01`: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; sin número mágico. `sddia-qa verify-contracts-parity --json` verde. |
| **L-SCOPE** | Fuera: escritores de agentes de `plan`/`execution`, gates `apto_coherence`/`parental`/`done`/PPR (PBI-4c); `diff_seal` v2, DCC, accept-pr, CI (PBI-4d); suite E2E v1/v2 (PBI-4e); retirada de scraping (PBI-5); migración de históricos; nuevas dependencias en `sw-cycle-persist/Cargo.toml` o `execute-process/Cargo.toml`. (Los helpers puros de dominio v2 y proyección puente se alojan en `sw-cycle-persist` para cumplir el techo P7 `109_000` de `execute-process`, con solo `35` LOC libres reales en `main @ 65472d38`.) |
| **L-TRACKER** | Canal AUT-370; sin fichero nuevo en `docs/todos/`. KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo. |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | `workspace_init` con opt-in sobre expediente nuevo emite `objectives.{json,md}` válidos (`schema_version: 2.0.0`, `criteria.len() >= 1`, extracción desde `Criterio de cierre`/`AC-*` en `bug-fix`); `bug-fix` sin criterio extraíble → error; en reentrada v2 `integrity.narrative_sha256` no cambia; expedientes v1 existentes no se convierten ni sufren mutaciones destructivas. |
| **AC-2** | `ppr_review_verdict` bifurca por `detect_epoch`: en `V2Strict` escribe el par `validacion.{json,md}` vía `FsDualArtifactStore` sin `MixedSchemaVersion` / `NarrativeIntegrityMismatch`; en `V1ReadOnly` mantiene Imprenta; `SddIA/sddia-io/src/imprenta.rs` con 0 B de diff. |
| **AC-3** | `lifecycle_phase_action` y `capsule_feature_pbi_archive` en `V2Strict` deciden sobre `execution.json` / `validacion.json` (`pbi_archived` desde `ValidacionPayloadV2`), conservando `V1ReadOnly`. |
| **AC-4** | Sin opt-in, la génesis produce exactamente la salida v1 actual (Protocolo de Acero), verificado por pruebas `--lib`; `MixedSchemaVersion` es fail-closed en los cuatro productores. |
| **AC-5** | `--lib` de `execute-process` verde vía `sddia-qa run-cargo-test` con `RUSTFLAGS="-Dwarnings"`; `sddia-qa verify-contracts-parity --json` verde. |
| **AC-6** | `KA-TOR-01`: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. |
| **AC-7** | Barrera P7: 0 cambios en `SddIA/sddia-core/`, 0 B en `SddIA/sddia-io/`, 0 handlers / deps nuevas en `execute-process`; 0 rutas absolutas de host (DA-2). |

---

## D5 — Preguntas abiertas

Ninguna bloqueante. La fisura real detectada —`detect_epoch` devuelve `V1ReadOnly` en un expediente vacío, por lo que "bifurcar por epoch" no basta para la génesis— queda resuelta por **L-GENESIS** / **L-AUTH** / **L-V1RO**.

Riesgo conocido y aceptado (no bloquea este PBI): un expediente génesis v2 queda en estado mixto en cuanto un agente escriba `plan.md` o `execution.md` sin su `.json` (slots pareados). Por eso el opt-in queda apagado por defecto y la cobertura de AUT-370 es `--lib`; el ciclo E2E v2 depende de PBI-4c/4d/4e.

Dedalo fija: nombre y canal del opt-in; formato exacto de ids/nombres de `criteria` y de la semilla determinista; mapeo campo a campo `ReviewVerdictDto → ValidacionPayloadV2`; canal de `execution_id` en reentrada v2; y si la escritura v2 de `validacion` en reentrada sobrescribe o es fail-closed según la semántica de `FsDualArtifactStore::write`.

Limitación de evidencia: no se ejecutó `cargo` ni `sddia-qa` (fuera de la whitelist de `run_check` del MCP); D1 se basa en lectura de fuentes vía `fs_read`.

---

## D6 — Handoff a Dedalo

Entradas: `item.refined.md` (AUT-370), este `clarify.md`, `objectives.md`, acta `9c8b5eb8` (`WZ-E1-01`, `WZ-E1-02`, `WZ-E1-05`), `engine/workspace_init.rs` (L890–L952), `engine/ppr_review_verdict.rs` (L73–L108), `engine/lifecycle_phase_action.rs` (L55–L130), `engine/phase_capsules.rs` (L1975–L2065), `engine/cycle_persist/`, `sw-cycle-persist/src/{epoch.rs,slots.rs,fs_dual_store.rs,dto_v2/,ops/}`, custodia AUT-369 (`docs/fixes/aut-369`).

Restricciones no relajables: v1 por defecto; génesis v2 solo con opt-in; `detect_epoch` autoridad en expedientes existentes; mixed fail-closed; v1 RO sin conversión; `bug-fix` sin criterio → error; P7 (sddia-core / sddia-io / Cargo.toml); 0 abs host; sin KM desde Mayeuta/Tekton/Argos; cápsulas sin número mágico.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
