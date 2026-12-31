---

feature_name: aut-370-productores-v2-epoch-aware
created: "2026-12-31"
updated: "2026-12-31"
process: feature
purpose: Objetivos estabilizados AUT-370 (PBI-4b) — productores y escritores de ciclo epoch-aware sobre sw-cycle-persist v2 con guarda de transición v1 por defecto
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/aut-370-productores-v2-epoch-aware
persist_ref: docs/features/aut-370-productores-v2-epoch-aware
pbi_ref: AUT-370
tracker_ref: AUT-370
refinement_execution_id: "37ebd309-1e15-41cc-885f-e57ef3bf8df2"
norm_ref: features-documentation-pattern
value_class: ARQUITECTURA
effort_est: M
priority: high
mayeuta_verdict: ok
depends_on:
  - AUT-369
execution_id: "93d5ba13-b292-4d46-ac28-431c30669f86"
---
# Objetivos — aut-370-productores-v2-epoch-aware

## Misión

Hacer epoch-aware los productores y escritores de ciclo de `execute-process` (`workspace_init`, `ppr_review_verdict`, `lifecycle_phase_action`, `capsule_feature_pbi_archive`) sobre `FsDualArtifactStore` / `sw-cycle-persist` v2: génesis v2 solo con opt-in explícito, `detect_epoch` como autoridad en expedientes existentes, `criteria >= 1` en `bug-fix`, sin split-brain con Imprenta y sin tocar `sddia-io` ni `sddia-core`.

## Objetivos

| ID | Objetivo | Métrica |
|----|----------|---------|
| O-1 | Génesis v2 opt-in en `workspace_init` con `criteria` deterministas | Con opt-in: par `objectives.{json,md}` `schema_version 2.0.0`, `criteria.len() >= 1`; `bug-fix` sin criterio → error; sin opt-in: salida v1 idéntica a la actual |
| O-2 | Reentrada segura | V2: `integrity.narrative_sha256` sin cambios; V1: sin conversión ni mutación destructiva; mixed → error |
| O-3 | Veredicto PPR sin split-brain | `V2Strict`: par `validacion.{json,md}` vía `FsDualArtifactStore`; `V1ReadOnly`: Imprenta; `imprenta.rs` 0 B diff |
| O-4 | Lifecycle y archivo epoch-aware | `V2Strict`: decisiones desde `execution.json` / `validacion.json` (`pbi_archived` de `ValidacionPayloadV2`); `V1ReadOnly` sin cambios |
| O-5 | Calidad y gobernanza | `--lib` `execute-process` verde (`RUSTFLAGS="-Dwarnings"`, `sddia-qa run-cargo-test`); `verify-contracts-parity` verde; `KA-TOR-01`; Barrera P7; 0 abs host |

## Alcance

Dentro:

- `SddIA/engine/execute-process/src/engine/workspace_init.rs` (L890–L952; extractor de `criteria`; guarda opt-in).
- `SddIA/engine/execute-process/src/engine/ppr_review_verdict.rs` (L73–L108; mapeo `ReviewVerdictDto → ValidacionPayloadV2`).
- `SddIA/engine/execute-process/src/engine/lifecycle_phase_action.rs` (L55–L130).
- `SddIA/engine/execute-process/src/engine/phase_capsules.rs` (`capsule_feature_pbi_archive`, L1975–L2065).
- `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/` (helpers puros de dominio v2: `criteria.rs`, `epoch_io.rs`, proyección puente `VerdictProjectionInput -> ValidacionPayloadV2`, 0 dependencias nuevas en `Cargo.toml`) para mantener `execute-process` dentro del presupuesto P7 (`<= +35` LOC libres reales sobre `108.965 / 109.000`).
- `SddIA/engine/execute-process/tests/aut370_epoch_producers.rs` (tests de integración epoch-aware excluidos del conteo P7 `walkdir_rs`).

Fuera:

- `SddIA/sddia-core/`, `SddIA/sddia-io/` (incl. `imprenta.rs`), `Cargo.toml` de `execute-process` (0 deps/handlers nuevos) y `Cargo.toml` de `sw-cycle-persist` (0 deps nuevas).
- Escritores de agentes de `plan`/`execution` y gates `apto_coherence`/`parental`/`done`/PPR (PBI-4c).
- `diff_seal` v2, DCC, accept-pr, CI (PBI-4d); E2E v1/v2 (PBI-4e); retirada de scraping (PBI-5).
- Migración de expedientes históricos; semillas en `docs/todos/`.

## Criterios de aceptación

AC-1 a AC-7 en `clarify.md` (D4).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- `features-documentation-pattern`; tracker Linear sin copia en `docs/todos/`.
