---
feature_name: aut-339-sddia-aduana-di-migration
created: "2026-12-24"
process: refactorization
agent: tekton
phase: execution-ide
persist_ref: docs/refactors/aut-339-sddia-aduana-di-migration
tracker_ref: AUT-339
item_ref: AUT-339
branch: refactor/aut-339-sddia-aduana-di-migration
execution_id: "9d9e5f15-1b14-4b18-9bd8-38057eab7081"
status: done
---

# Implementation — aut-339-sddia-aduana-di-migration

## Migración T1–T2 (orígenes → `sddia-aduana`)

Ocho módulos de Cerbero DI, capability DI, `execution_guard` y peaje movidos a `SddIA/engine/sddia-aduana/` con shims `pub use` en `execute-process`.

Módulos nuevos en aduana: `core/frontmatter`, `engine/{ports,radamanto_cfg,cancel_flag,fractal_dirs}`, `ports_orchestrator` (`boot_aduana_ports()`), más árbol `engine/execution_guard/` (incl. `aut233_vaccines.rs`).

## T3 — Fachada `invoke_capability`

- Ruta productiva: `run_with_live_watchdog` + `DefaultCapsuleRuntime` (payload y rutas owned, `'static` del hilo watchdog).
- `invoke_capability_with_runtime`: dobles de test con `pulse_phase_changed` (sin watchdog por `&dyn CapsuleRuntime`).

## T4 — Compat QA y residual execute-process

- Seis entradas `LEGACY_SKIP_PENDING_DI` en `gate-no-env-bypass` (L13–L17, L28).
- `aut233_event_1_execute_process.rs` retenido en `execute-process`; llama `boot_aduana_ports()` antes del harness EDA.

## Ajustes posteriores (ide-fix / reconcile)

- Carrera paralela `ac14_*`: eliminado `cleanup_test_pbis` al inicio de `fixture_pbi` en `tracker_markdown_apply.rs` (solo test).
- Reconciliación forense `aut233_vaccines.rs` + `aut233_event_1_execute_process.rs` (gemini-4-hydrogen): sin cambios adicionales en este turno si compilación y `--lib` verdes.

## Barrera P7 (sin engorde)

- `0` cambios en `SddIA/sddia-io/`, `execute-process/Cargo.toml`, `lancedb-memory-adapter`.
- `0` nuevos handlers `match process_name` en execute-process.
- `invoke_git_manager*`: sin cambio semántico en el diff del refactor.
- `sddia-aduana` sin dependencia hacia `execute-process` ni crates satélite prohibidos (`libc` solo `[dev-dependencies]`).

## Sellado KA-TOR-01

Tras `cargo test --lib`, rebuild y sellado dual `execute-process` + `sddia-qa` (perfiles `release` y `debug`); `verify-compiled-capsules` esperado **41/41**, `stale_count: 0`.