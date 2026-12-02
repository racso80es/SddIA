---
feature_name: man-62-sw-cycle-persist-ola-2b
created: "2026-12-02"
process: refactorization
branch_name: refactor/man-62-sw-cycle-persist-ola-2b
persist_ref: docs/refactors/man-62-sw-cycle-persist-ola-2b
tracker_ref: MAN-62
document_id: PBI-SW-PERSIST-CLIENTS-OLA-2B
execution_id: "35859ccb-8819-41f8-ad2c-82f62a046e5e"
agent: tekton
phase: ejecucion
norm_ref: features-documentation-pattern
---

# Implementation — man-62-sw-cycle-persist-ola-2b (MAN-62 / Ola 2B)

## Resumen de cambios

- **AC-1 (literales de prefijo):** Corpus Bloque B (33 paths) sin `docs/features|fixes|refactors|refactor` (Grep estático: 0). Paths vía `PersistRef::canonical` / `PersistKind::canonical_root()` / `persist_kind_roots()` / helpers `feat`/`fix`/`refactor` en tests.
- **T1 write facade:** `engine/cycle_persist/write.rs` — `persist_file_rel`, `persist_file_rel_canonical`, `materialize_objectives`, `write_validacion_canonical`, `ensure_persist_dir`; reexports en `mod.rs`. Tests FakeArtifactFs (escritura plural; alias lectura vs canonical).
- **workspace_init:** default `persist_ref` = `PersistKind::from_process` + `PersistRef::canonical` (corrige refactorization→features). Relativo: `RepoArtifactFs` + `materialize_objectives`; absoluto (anchor): `std::fs` sin literales de prefijo.
- **W1 orquestadores:** `phase_capsules`, `agent_runtime`, `tracker_pbi_meta`, `eda_bus_topology`, `lifecycle_phase_action` — resolve/roots tipados; `read_cycle_validacion` / frontmatter donde aplica.
- **W2+W3:** engine/handlers/tests EP listados en objectives — literales erradicados; materialize_* y fixtures con proyección canónica.
- **W4:** `sddia-artifacts` (dev-dep `sw-cycle-persist` para tests); `sddia_shell_lib.sh` helpers `_sddia_persist_kind_root` / `_sddia_resolve_persist_ref` (cápsula L2 + fallback plural); smokes/kalma2/starter-kit normas alineadas a PersistKind sin hardcode de resolución.

## Mapa de adapters (reuso MAN-61 + writer)

| Superficie | Ubicación |
|------------|-----------|
| Writer helpers | `engine/cycle_persist/write.rs` |
| Resolve / roots / validacion | `engine/cycle_persist/resolve.rs` (MAN-61) |
| ArtifactFs / GitRev / Store L3 | `repo_artifact_fs` / `git_rev_resolver` / `store_adapter` |
| Cápsula L2 shell | `sddia_shell_lib.sh` + binario `sw-cycle-persist` |

## Veredicto parcial

**`blocked`** — Shell `cargo`/`git` rechazado en el entorno de ejecución. AC-1 estático OK; AC-4 (suite) y evidencia git AC-5 no materializables aquí. Sin `validacion.md` APTO (Argos). Cero semillas `docs/todos/` desde Tekton.
