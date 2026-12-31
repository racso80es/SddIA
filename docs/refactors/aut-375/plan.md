---
feature_name: aut-375
created: "2026-12-31"
process: refactorization
purpose: Blueprint de ejecución de la extracción mecánica de 4 bloques #[cfg(test)] de execute-process/src hacia execute-process/tests (AUT-375)
branch_name: refactor/aut-375
persist_ref: docs/refactors/aut-375
tracker_ref: AUT-375
pbi_ref: AUT-375
execution_id: "309f81e9-b890-4005-b8a9-9704cb18807e"
status: planificado
phase: diseno-refactor
agents: dedalo
norm_ref: features-documentation-pattern
project_slug: core
inputs: ["objectives.md", "clarify.md", "spec.md"]
---

# Plan — aut-375

Blueprint ordenado. Las referencias S-* y O* apuntan a `spec.md`. Rutas relativas a `SddIA/engine/execute-process/` salvo indicación. Git solo vía `skill:git-manager`.

## T0 — Baseline (antes de tocar nada)

1. `git-manager status` sobre `refactor/aut-375`: `src/` y `tests/` limpios. Registrar SHA de HEAD.
2. Re-verificar con `python3` en `/tmp/` los rangos de `spec.md` V1-V2 (cabecera `#[cfg(test)]`, cierre `}`, EOF y líneas separadoras en blanco). Si alguno se desplazó, recalcular rangos y anotarlo en `validacion.md` antes de seguir.
3. Medir O2-pre (conteo `walkdir_rs`) y O3-pre (`cargo test -p execute-process -- --list`), y guardar ambas salidas en `/tmp/`.
4. Confirmar O1-pre en verde. Si falla en base, **parar** y escalar: no se mezcla deuda previa con el corte.

## T1 — Soporte de lab (sin tocar `src/`)

1. Crear `tests/lab_support/mod.rs` con el contenido de S-LAB.

## T2 — F-A + F-B → `tests/forges_factory.rs`

1. Crear `tests/forges_factory.rs`: doc de cabecera, `mod lab_support;`, imports de raíz S-ROOT.
2. Copiar literal `factory.rs` L2497-L3586 (F-A), una línea en blanco y L3588-L4032 (F-B).
3. Aplicar S-PATH P1 y P4 sobre lo copiado.
4. En `src/forges/factory.rs`: S-VIS en `resolve_meta_contract_path` (L97) y `update_meta_contract_artifact` (L156).
5. Borrar `src/forges/factory.rs` L2496-L4032 (S-CUT), usando los números de línea de la base: el corte va después de las aperturas, que desplazan +2.
6. `cargo test -p execute-process --test forges_factory` con `-Dwarnings`: 37 tests en verde.

## T3 — T → `tests/telemetry_reactive.rs`

1. Crear el fichero con cabecera, `mod lab_support;` y S-ROOT.
2. Copiar literal `telemetry_reactive.rs` L459-L1174 y aplicar S-PATH P2, P3 y P4.
3. S-VIS en `resolve_friction_cluster_config` (L366).
4. Borrar L458-L1174 de la base (desplazamiento +1 tras la apertura).
5. `cargo test -p execute-process --test telemetry_reactive` con `-Dwarnings`: 13 tests en verde.

## T4 — E → `tests/enrich_fracture_pbi_kaizen.rs`

1. Crear el fichero con cabecera, `mod lab_support;` y S-ROOT.
2. Copiar literal `enrich_fracture_pbi_kaizen.rs` L418-L1107 y aplicar S-PATH P1 y P4.
3. Borrar L417-L1107. Sin aperturas.
4. `cargo test -p execute-process --test enrich_fracture_pbi_kaizen` con `-Dwarnings`: 28 tests en verde.

## T-close — Verificación y evidencia

1. O1 completo (lib y todos los binarios) en verde, con `aut354_ac3_p7_line_budget` incluido.
2. O2-post `<= 106,100` y delta −2,942 frente a O2-pre.
3. O3 pre/post: 78 nombres trasladados y 0 cambios en el resto del inventario.
4. O4, O5, O6 y O8 sobre el diff de git-manager.
5. O7 `verify-compiled-capsules --json`.
6. Purgar `/tmp/` de los scripts y salidas de esta ejecución.
7. Redactar `validacion.md` en `docs/refactors/aut-375/` con veredicto APTO o NO APTO y las cifras de O1-O8.
8. Commit atómico vía `skill:git-manager` en `refactor/aut-375`. Sin `git stash`, sin `gh`, sin `source .dev/.env`.

## Reglas de parada

- Cualquier necesidad de tocar `src/` fuera de S-CUT y S-VIS: **parar** y escalar a Dedalo.
- Cualquier test que falle tras el traslado y pasara en T0: diagnosticar sin editar el cuerpo. Si la causa es semántica de lab (S-LAB), se corrige en `tests/lab_support/`; si no, se escala.
- O2-post `> 106,100`: el corte no cierra.
- No se generan TODOs bajo `docs/todos/`. Los hallazgos Kaizen van vía `Kaizen_Alert_Required` o `agent:cumulo`.
