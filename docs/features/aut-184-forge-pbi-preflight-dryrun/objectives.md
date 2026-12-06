---
feature_name: aut-184-forge-pbi-preflight-dryrun
created: "2026-12-06"
process: feature
branch_name: feat/aut-184-forge-pbi-preflight-dryrun
persist_ref: docs/features/aut-184-forge-pbi-preflight-dryrun
document_id: PBI-CORE-FORGE-PBI-PREFLIGHT-DRYRUN
tracker_ref: AUT-184
related:
  - AUT-180
  - AUT-182
  - AUT-183
execution_id: "ba6fa5b0-ab5a-46ff-8151-d01d9f613d6a"
refinement: pending
project_slug: core
priority: medium
effort_est: S
value_class: BLINDAJE
type: kaizen
tracker_column: backlog
---

# Objetivos — aut-184-forge-pbi-preflight-dryrun

## Objetivo

Incorporar en el manejador nativo `forge-pbi` un **preflight determinista (0 tokens LLM)** y un modo **`dry_run`** que ejecuten —antes de `create_issue`— las salvaguardas mecánicas hoy repartidas en prompts de Tormentosa/Mayeuta: DoR por `type`, YAML sin claves duplicadas, gate DA-2, catálogo cerrado Fase 1 de `effort_est`/`value_class`, y detección de recuentos efímeros de cápsulas en Criterios de Aceptación.

## Alcance

1. **Reutilizar DoR (`dor.rs`)** — exponer `pub(crate) mod dor` desde `refine_item` (o módulo compartido) e invocar `dor_gaps` / `dor_ok` / `required_sections` en `forge_pbi::run` antes de `tracker_registration_phase`.
2. **Preflight adicional** — YAML estricto sin claves duplicadas; gate DA-2 `(?<!\.)SddIA/(telemetry|workspaces|radamanto|proofs)`; catálogo `effort_est ∈ {S,M,L}` y `value_class ∈ {CAPACIDAD,FRICCION,BLINDAJE,HIGIENE}` cuando las claves estén presentes; bloqueo de recuentos fijos `N/N` efímeros en Criterios de Aceptación (favorecer invariantes simbólicos).
3. **`dry_run: bool` (default `false`)** — extender contrato `forge-pbi.md` y `forge_pbi::run`; con `true`, devolver DTO (`ok`, `errors`, `warnings`, `duplicate_matches`) sin `create_issue`, sin ledger ni eventos de alta.
4. **Vacunas** — tests unitarios `--lib` vía `sddia-qa run-cargo-test` + paridad `KA-TOR-01`.

## Fuera de alcance

- Honestidad semántica de talla / puntos ciegos de negocio (Tormentosa/Mayeuta).
- Cambios en `refine-item` salvo exposición de `dor`.
- Renderizador Linear.
- Nuevos eventos EDA.

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | Rechazo determinista antes de `create_issue` ante DoR incompleto, YAML con claves duplicadas, violación DA-2 o valores fuera de catálogo en `effort_est`/`value_class`. |
| AC-2 | Detección y **bloqueo** de recuentos fijos efímeros de cápsulas/binarios en Criterios de Aceptación (fixtures sintéticos). |
| AC-3 | `dry_run: true` → preflight + anti-duplicados + DTO estructurado y 0 `create_issue`; `false`/ausente → flujo normal tras preflight OK. |
| AC-4 | Tests `--lib` vía `sddia-qa run-cargo-test` cubren AC-1..AC-3; `KA-TOR-01` con `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. |

## Métrica de mejora

100 % de las validaciones mecánicas previas a `create_issue` ejecutadas de forma determinista (0 tokens LLM) dentro de `forge-pbi`, permitiendo podar salvaguardas repetitivas de prompts operativos tras verificación en ciclo real (Principio X) y habilitando validación previa sin escritura en Linear con `dry_run: true`.

## Ley aplicada

- `features-documentation-pattern` — un `.md` por fase con frontmatter YAML mínimo.
- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- Semillas Kaizen solo `agent:cumulo` / evento `Kaizen_Alert_Required` (Tekton/Argos no escriben `docs/todos/`).
- DA-2: sin inventar rutas de instancia; gate explícito en preflight.

## Dependencias

- [AUT-180](https://linear.app/oscar-perez/issue/AUT-180), AUT-182, AUT-183 — related.
- Rutas locked: `SddIA/engine/execute-process/src/engine/handlers/forge_pbi.rs`, `…/refine_item/dor.rs`, `…/refine_item/mod.rs`, `…/item_lifecycle_frontmatter.rs`, `…/tracker_item_document.rs`, `…/engine/mod.rs`, `SddIA/library/codexes/codex-software-engineering/process/forge-pbi.md`.
