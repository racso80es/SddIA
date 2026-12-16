---
feature_name: aut-260
created: "2026-12-16"
process: bug-fix
phase: execution
branch_name: fix/aut-260
persist_ref: docs/fixes/aut-260
tracker_ref: AUT-260
execution_id: "0fdf6a54-ddcb-4d34-8224-3050c9e5c8ca"
agent: tekton
status: complete
norm_ref: features-documentation-pattern
related:
  - AUT-165
  - AUT-208
  - AUT-209
  - AUT-225
---

# Implementation — AUT-260

## Veredicto

Diff de producto aplicado en `fix/aut-260`. El diseño vivía en la caché MCP 1×N; esta sesión IDE proyectó `spec.md` al `persist_ref` relativo y cerró L1/L2.

## L1 — helper compartido

`engine/friction_normalize.rs` expone `normalize_friction_entry` y `code_key`.

- `pareto.rs` deja de duplicar el helper y sigue reclasificando `Unclassified` con `map_friction_code`.
- `accumulate_friction_clusters` aplica el mismo helper antes de `code_key`.

Umbral, ventana, dedupe FS y el catálogo `sddia_io::map_friction_code` no cambian.

Tras reclasificar, `dedupe_key` deja de usar el bucket `UNCLASSIFIED` más raw para esos estímulos. Puede haber re-emisiones one-shot frente a atestaciones legadas. Corrige el falso negativo del camino reactivo.

## L2 — vacuna

`aut260_cluster_reclassifies_unclassified_like_pareto`: tres telemetrías en ventana 24h, código `Unclassified`, raw `diff material sin evolution correlacionada`. El estímulo es el que alimenta `Raw_Execution_Finished` → `evaluate_and_emit`.

Asserts: un hit, `friction_code` `EVOL_MATERIAL_UNREGISTERED`, `raw_code` ausente (clave post-normalize), señal `Kaizen_Friction_Cluster_Detected`, paridad con `friction_pareto`.

`aut260_classified_entry_is_not_remapped`: un código ya clasificado no se remapea aunque el raw sea clasificable.

Los tests usan fakes (`FakeKaizenSignalSink`, `FakeFrictionClusterDedupe`). Sin store real.

## Superficies

| Path | Acción |
|------|--------|
| `SddIA/engine/sddia-telemetry-rollup/src/engine/friction_normalize.rs` | alta |
| `SddIA/engine/sddia-telemetry-rollup/src/engine/friction_cluster.rs` | normalize + tests |
| `SddIA/engine/sddia-telemetry-rollup/src/engine/pareto.rs` | consume el helper |
| `SddIA/engine/sddia-telemetry-rollup/src/engine/mod.rs` | módulo |
