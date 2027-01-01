---
feature_name: aut-375
created: "2026-12-31"
process: refactorization
purpose: Blueprint de ejecución y verificación de la extracción as-built de 4 bloques #[cfg(test)] de execute-process/src hacia execute-process/tests (AUT-375)
branch_name: refactor/aut-375
persist_ref: docs/refactors/aut-375
tracker_ref: AUT-375
pbi_ref: AUT-375
execution_id: "309f81e9-b890-4005-b8a9-9704cb18807e"
status: planificado
phase: diseno-refactor
agents: dedalo
design_mode: as-built-conformance
norm_ref: features-documentation-pattern
project_slug: core
inputs: ["objectives.md", "clarify.md", "spec.md"]
---

# Plan — aut-375

Las referencias A*, S-*, O* y R* apuntan a `spec.md`. Rutas relativas a `SddIA/engine/execute-process/` salvo indicación. Git solo vía `skill:git-manager`.

El corte ya está en el HEAD de `refactor/aut-375` (spec §0). Este plan **no** reejecuta la extracción: verifica y solo corrige si un oráculo falla.

## T0 — Baseline (Tekton)

1. `git-manager status`: árbol limpio. Registrar el SHA de HEAD.
2. Fijar la base pre-corte (R3): último commit en el que `src/forges/factory.rs` tiene 4032 líneas y contiene `#[cfg(test)]`. Anotar el SHA para O4 y O5.
3. Re-confirmar A1-A10 por lectura. Si algo difiere de `spec.md` §1, **parar** y escalar a Dedalo.

## T1 — Ejecución (Tekton): no-op condicionado

1. Sin cambios en `src/` ni en `tests/`.
2. Ejecutar O1. Si está en verde, T1 cierra sin diff.
3. Si O1 falla:
   - Causa en el soporte de lab (R1): corregir solo en `tests/common/mod.rs`, añadiendo `impl Drop for BackendGuard` con `eda_port::clear_port()`.
   - Causa en imports (R2): ajustar solo la cabecera del binario afectado.
   - Cualquier otra causa: **parar** y escalar. Prohibido tocar `src/` fuera de S-VIS y prohibido editar cuerpos de test.

## T2 — Verificación (Argos)

1. O1: `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p execute-process`, con `aut354_ac3_p7_line_budget` en verde.
2. O2: conteo `walkdir_rs` `<= 106,100` (esperado 106,025).
3. O3: inventario `-- --list`: 0 ids antiguos en lib; 37 / 13 / 28 en los binarios `forges_factory`, `telemetry_reactive` y `enrich_fracture_pbi_kaizen`.
4. O4 y O8: diff frente a la base pre-corte del paso T0.2.
5. O5: equivalencia de cuerpos 78/78.
6. O6: búsqueda de prohibidos.
7. O7: `verify-compiled-capsules --json`.
8. Scripts y salidas solo en `/tmp/`, validados con `python3` y purgados al terminar.

## T-close

1. `validacion.md` en `docs/refactors/aut-375/` con veredicto APTO o NO APTO y las cifras de O1-O8. Debe indicar qué cifras se re-midieron y cuáles proceden de `oracle-green.log`.
2. Si T1 produjo diff, commit atómico vía `skill:git-manager` en `refactor/aut-375`. Sin diff no hay commit de código.
3. Sin `git stash`, sin `gh`, sin `source .dev/.env`.

## Reglas de parada

- Cualquier necesidad de tocar `src/` fuera de las 3 aperturas de S-VIS: parar y escalar a Dedalo.
- O2 `> 106,100` o O5 con diferencias no admitidas: NO APTO.
- No se generan TODOs bajo `docs/todos/`. Los hallazgos Kaizen (p. ej. R1) van vía `Kaizen_Alert_Required` o `agent:cumulo`.
