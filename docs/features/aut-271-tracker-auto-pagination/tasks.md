---
feature_name: aut-271-tracker-auto-pagination
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Checklist atómico de tareas para Tekton — list_issues auto-paginado y list_truncated fail-closed (AUT-271)
branch_name: feat/aut-271-tracker-auto-pagination
persist_ref: docs/features/aut-271-tracker-auto-pagination
pbi_ref: AUT-271
tracker_ref: AUT-271
document_id: AUT-271
execution_id: "f8950a69-8a77-4f88-ba38-e9dc3552e793"
refinement_execution_id: "98ce8c5d-2aa4-4afa-8c09-57e742072364"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Tareas de Implementación — aut-271-tracker-auto-pagination (`AUT-271`)

Checklist operativo para `Tekton` al reanudar `EXEC: f8950a69-8a77-4f88-ba38-e9dc3552e793` sobre la rama `feat/aut-271-tracker-auto-pagination`. Todas las operaciones Git se ejecutan vía `skill:git-manager` (`SddIA/target/release/git-manager`).

## Ola 0 — Oráculos en rojo (antes de editar `.rs` productivos)
- [x] Verificar estado de rama/worktree con `F2` (`sddia-qa repo-baseline-status --json`) y confirmar ausencia de `pages_fetched`/`list_truncated` y tests `aut271_*`.
- [ ] Capturar evidencia de rojo inicial en `docs/features/aut-271-tracker-auto-pagination/oracle-red.log` (`cargo test -p sddia-io --lib aut271_`, `cargo test -p linear-tracker-adapter --bin linear-tracker-adapter aut271_`, `cargo test -p file-tracker-adapter --lib aut271_`).

## T1 — Contrato común tipado en `sddia-io` (`AC-1`, `AC-2`)
- [x] Crear `SddIA/sddia-io/src/tracker_list_issues.rs` y exponer `pub mod tracker_list_issues;` en `SddIA/sddia-io/src/lib.rs`:
  - `DEFAULT_MAX_PAGES: u32 = 50`, `DEFAULT_MAX_ITEMS: usize = 1000`.
  - `ListIssuesParams` (`paginate_all: bool = false`, `only_open: bool = false`, `state_types: Option<Vec<String>>`, `label: Option<String>`, `labels: Vec<String>`, `max_pages: u32 = 50`, `max_items: usize = 1000`, `first`, `after`) + `ListIssuesParams::from_value(&Value)` + helper `merged_labels`.
  - `ListIssuesPageInfo { has_next_page: bool, end_cursor: Option<String> }` y `ListIssuesResult { items: Vec<Value>, pages_fetched: u32, total_returned: usize, list_truncated: bool, page_info: ListIssuesPageInfo }`.
- [x] Añadir tests unitarios `--lib` (`aut271_list_issues_params_defaults`, `aut271_merged_labels_dedupe`, `aut271_result_shape_serialization`) y verificar `cargo test -p sddia-io --lib aut271_`.
- [ ] Commit atómico vía `skill:git-manager`: `feat(aut-271): contrato list_issues en sddia-io`.

## T2 — Auto-paginación y filtros en `linear-tracker-adapter` (`AC-2`…`AC-5`, `AC-7`)
- [x] Actualizar `SddIA/tools/linear-tracker-adapter/src/main.rs`:
  - `build_list_issues_query` (`L277-L308`): incluir `state { name type }` y soporte de filtro GraphQL por `state: { type: { in: $stateTypes } }` (derivado de `only_open` / `state_types` con intersección AND) y `labels` fusionado con `label`.
  - `issue_reduced` (`L178-L206`): preservar `state` (nombre) y añadir `state_type` aditivo (`node.pointer("/state/type")`).
  - `run_list_issues` (`L726-L773`): mantener `list_issues_first` (`L705-L724`, clamp `<= 20`); cuando `paginate_all == true`, iterar cursor `after` sobre `pageInfo { hasNextPage endCursor }` respetando `max_pages` y `max_items`, devolviendo `ListIssuesResult` con `list_truncated: true` en modo fail-closed si el tope corta con `hasNextPage == true` o ítems restantes. Cuando `paginate_all == false`, devolver 1 página con `pages_fetched: 1`, `total_returned: items.len()`, `list_truncated: has_next_page`.
  - `lab_inline_mock` (`L432-L508`): alinear filtros (`only_open`, `state_types`, `label`/`labels`, `max_items`) y metadatos de salida (`pages_fetched`, `total_returned`, `list_truncated`, `page_info`).
- [x] Actualizar documentación de contrato en `SddIA/tools/linear-tracker-adapter.md`.
- [x] Añadir tests sin red real con `tiny_http` (en `[dev-dependencies]`):
  - `aut271_paginate_all_multipage` (≥2 páginas, agregación completa, `list_truncated: false` al agotar y `list_truncated: true` al cortar por `max_pages`/`max_items`).
  - `aut271_paginate_false_truncation_flag` (`pages_fetched: 1`, `list_truncated == has_next_page`).
  - `aut271_query_builder_state_type_and_filters` + `aut271_lab_inline_mock_filters_and_meta`.
- [x] Verificar `cargo test -p linear-tracker-adapter --bin linear-tracker-adapter aut271_`.
- [ ] Commit atómico vía `skill:git-manager`: `feat(aut-271): auto-paginación y filtros en linear-tracker-adapter`.

## T3 — Simetría contractual en `file-tracker-adapter` y passthrough `tracker:lifecycle` (`AC-2`, `AC-6`, `AC-7`)
- [x] Actualizar `SddIA/tools/file-tracker-adapter/Cargo.toml`: añadir `sddia-io = { path = "../../sddia-io" }` en `[dependencies]` y `tempfile = "3.10"` en `[dev-dependencies]`.
- [x] Actualizar `SddIA/tools/file-tracker-adapter/src/lib.rs` (`list_issues`, `L233-L276`):
  - Consumir `ListIssuesParams::from_value(req)` y recorrer los buckets en una sola pasada (`pages_fetched: 1`).
  - Parsear frontmatter (`status`, `labels`/`label`) y aplicar filtros `only_open`, `state_types`, `label`/`labels` y acote `max_items`.
  - Preservar campos existentes del ítem (`kind`, `title`, `path` relativo sin rutas absolutas de host, `issue_ref`) añadiendo `state` y `state_type` aditivos.
  - Emitir `ListIssuesResult` simétrico: `items`, `pages_fetched: 1`, `total_returned: items.len()`, `list_truncated: total_matched > max_items`, `page_info: { has_next_page: false, end_cursor: null }`.
- [x] Añadir tests en `TempDir`: `aut271_file_list_meta_filters`, `aut271_file_list_truncated_when_exceeds_max_items`, `aut271_file_list_no_host_abs_paths` (incluyendo aserción `file_name.len() <= 128` B si se generan artefactos efímeros en tests).
- [x] Añadir/ejecutar test `--lib` en `SddIA/engine/execute-process/src/engine/tracker_lifecycle_port.rs` (`L125-L202`) validando passthrough de `list_issues` con `paginate_all`/`only_open`/`max_items` y preservación de `list_truncated`.
- [x] Verificar `cargo test -p file-tracker-adapter --lib aut271_` y `cargo test -p execute-process --lib tracker_lifecycle_port`.
- [ ] Commit atómico vía `skill:git-manager`: `feat(aut-271): simetría list_issues en file-tracker-adapter`.

## T4 — Compilación selectiva, sellado y paridad `KA-TOR-01` (`AC-8`)
- [x] Compilar selectivamente en release los crates modificados y dependientes `stale` (`cargo build --release -p sddia-io -p file-tracker-adapter -p linear-tracker-adapter -p execute-process` + cualquier crate reportado por `verify-compiled-capsules`).
- [x] Sellar cápsulas localmente (`--seal-capsules --inputs` con JSON literal) y verificar `SddIA/target/release/sddia-qa verify-compiled-capsules --json` con invariante `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`.
- [x] Verificar DA-2 (`stdout` 100 % JSON puro, `[CONFIG]` solo en `stderr`, 0 rutas absolutas de host).
- [ ] Commit atómico vía `skill:git-manager`: `chore(aut-271): sellado y paridad KA-TOR-01`.

## T5 — Cierre documental de forja y handoff a Argos
- [x] Materializar `implementation.md` y actualizar `execution.md` en `docs/features/aut-271-tracker-auto-pagination/` con evidencias empíricas de comandos, commits y tests (0 rutas absolutas de host, 0 archivos nuevos bajo `docs/todos/`).
- [ ] Commit atómico vía `skill:git-manager`: `docs(aut-271): implementation/execution forja`.
- [ ] Reanudar ciclo hacia `Argos` (`verification`).
