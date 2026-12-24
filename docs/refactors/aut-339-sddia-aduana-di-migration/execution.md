---
feature_name: aut-339-sddia-aduana-di-migration
execution_id: "9d9e5f15-1b14-4b18-9bd8-38057eab7081"
agent: tekton
phase: ide-fix
status: oracles-green
---

# Ejecución IDE — saneamiento ac14 + watchdog productivo

## ac14_title_updates_frontmatter_not_filename

- Aislado: **ok**.
- Paralelo (`--lib` 4 hilos): fallo previo reproducible por carrera en `fixture_pbi` → `cleanup_test_pbis` borraba `PBI-TEST-*.md` de otros hilos (sin relación con `sddia-aduana::parse_frontmatter`).
- Corrección: eliminar cleanup global al crear fixture (comentario en test helper `tracker_markdown_apply.rs`).

## invoke_capability / run_with_live_watchdog

- Ruta productiva `invoke_capability()`: `run_with_live_watchdog` con datos owned (`PathBuf`, payload clonado) para cumplir `'static` del hilo watchdog.
- `invoke_capability_with_runtime(&dyn CapsuleRuntime)`: solo `pulse_phase_changed` (dobles de test; el trait no es `'static` en el spawn del watchdog).

## Oráculos frescos

Ver `oracle-green.log`: tres `--lib` verdes, gate y KA-TOR 41/41.