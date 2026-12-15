---
feature_name: aut-257-capabilities-manifest
created: "2026-12-15"
process: feature
branch_name: feat/aut-257-capabilities-manifest
persist_ref: docs/features/aut-257-capabilities-manifest
document_id: PBI-CORE-CAPABILITIES-MANIFEST
tracker_ref: AUT-257
execution_id: "d3ec62ee-fbf0-41cf-bcd3-ba2b5ccbdabc"
---

# Objetivos — aut-257-capabilities-manifest

## Misión

Incorporar el subcomando determinista de solo lectura `capabilities-manifest --json` en `sddia-qa` para emitir el Manifiesto Declarativo de Capacidades v1 (Semilla Estructural §8.1.4: capacidades Core descubribles dinámicamente + ranura extensible `dynamic_asset` NFT-ready sin acoplamiento a proveedor) y añadir soporte `--json` al subcomando existente `verify-tools-index`. Sustituye los `[BYPASS_PROVISIONAL_IDE]` de la familia F5 (`PEGAMENTO_COGNITIVO`).

## Alcance

- Añadir `SddIA/tools/sddia-qa/src/capabilities_manifest.rs`; export `pub mod` en `lib.rs`; registrar en `main.rs` (`usage()` L43–L81 y `match cmd` L213–L322).
- Emitir JSON determinista `schema_version: "1.0.0"` derivado dinámicamente desde `SddIA/core/cumulo.paths.json` y el catálogo real de cápsulas/procesos/contratos (sin hardcodear recuentos de binarios ni rutas absolutas de host DA-2), incluyendo descriptor estructurado `dynamic_asset` (NFT-ready, `DOMAIN_BLIND`, agnóstico de cliente y de red DLT).
- Identidad por capacidad: `uuid`, `slug`, `version`, `origin` ∈ {`core`, `dynamic_asset`}; `mode` ∈ {`sync`, `async`}; rutas ELF relativas sin duplicar `SddIA/`; contratos I/O por token/relativo.
- Extender `SddIA/tools/sddia-qa/src/verify_tools_index.rs` (y despacho `main.rs` L214) para `--json`: payload con `success`, conteos y hallazgos; JSON puro por stdout sin contaminación stderr; texto plano retrocompatible sin el flag. Exportar el módulo en `lib.rs` para vacunas `--lib`.
- Operación estrictamente solo lectura (0 mutaciones Git/disco).
- Tests `--lib` en `TempDir`: manifiesto v1 determinista, `dynamic_asset` extensible, `verify-tools-index --json` válido/desajuste, DA-2; compatibles con `gate-eda-unit-no-real-backend`; nombres de fixture ≤128 B (`ecryptfs`).
- Fase diseño (Dédalo, `stop_after: design`): `plan.md` con `phases` + `tasks.md` para relevo Tekton (`resume: true`, mismo `execution_id`, `feature_name: aut-257-capabilities-manifest`), 0 rutas abs host.
- Ancla locked: `SddIA/core/cumulo.paths.json` SHA `48602be3`. `depends_on: []`.

## Criterios de aceptación

1. `SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> capabilities-manifest --json` → JSON válido con `schema_version`, `compiled_capsules` (dinámico desde `cumulo.paths.json`), `qa_commands`, `contracts` y `dynamic_asset` NFT-ready; 0 rutas absolutas de host (DA-2).
2. `SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> verify-tools-index --json` → JSON estructurado con `success`, conteos y hallazgos; sin `--json` se mantiene texto plano; con `--json`, stdout puro sin contaminación stderr.
3. Tests unitarios `--lib` en `TempDir` validan emisión determinista del manifiesto v1, esquema `dynamic_asset` extensible, `verify-tools-index --json` (válido y desajuste) y 0 fugas DA-2; sin literales de store en `#[cfg(test)]`; nombres ≤128 B.
4. Diseño `DOMAIN_BLIND` (agnóstico de cliente/proveedor).
5. Identidades con `origin`/`mode` y rutas ELF relativas sin duplicar `SddIA/`.

## Semilla (tracker)

```yaml
type: feature
process: feature
project_slug: core
tracker_column: todo
refinement: refined
effort_est: M
value_class: CAPACIDAD
priority: medium
depends_on: []
refined: 2026-12-15
refined_by: mayeuta
refinement_execution_id: ac33441b-bd2a-4b81-a8d5-163fc59f5f99
tracker_ref: AUT-257
```

## Ley aplicada

- Git exclusivamente vía `skill:git-manager` (operaciones de proceso/ecosistema).
- Documentación bajo `features-documentation-pattern` (`clarify.md` / `objectives.md`).
- Jerarquía: Acción → Agente → Skill → Tools.
- Persistencia piloto solo vía MCP `sddia-workspace-server` (aduana 1×N).
