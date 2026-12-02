---
feature_name: man-60-sw-cycle-persist-architecture
created: "2026-12-02"
process: feature
purpose: Materialización Fase 1 — librería sw-cycle-persist + Core CycleArtifactStorePort + cápsula + schemas ciclo
branch_name: feat/man-60-sw-cycle-persist-architecture
persist_ref: docs/features/man-60-sw-cycle-persist-architecture
tracker_ref: MAN-60
document_id: PBI-SW-PERSIST-ARCHITECTURE
execution_id: "e38f81d1-c303-4be6-b2f5-66db39c4b0df"
agent: tekton
phase: ejecucion
status: implemented-pending-rebuild
norm_ref: features-documentation-pattern
---

# Implementation — man-60-sw-cycle-persist-architecture (`MAN-60`)

## Resumen

Genoma productivo Ola 1 materializado vía MCP según `spec.md` / `plan.md` (T0→T5). Core permanece `DOMAIN_BLIND`; dominio en crate librería; cápsula `capsule-json-io` v2 sin cablear clientes (AC-7 / D-P8).

## Artefactos de código

| Pieza | Ruta |
|-------|------|
| Librería | `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/` |
| Workspace members | `SddIA/Cargo.toml` (+ `default-members`) |
| Puerto Core | `SddIA/sddia-core/src/ports/cycle_artifact_store/` |
| Schemas ciclo | `SddIA/contracts/sddia.cycle.*.schema.json` |
| Catálogo/emits | `SddIA/sddia-io/src/cycle_contracts.rs`, `cycle_emit.rs` |
| Paridad | `SddIA/tools/sddia-qa/src/verify_contracts_parity.rs` |
| Cápsula | `SddIA/tools/sw-cycle-persist/` (+ `.md`) |
| Índice tools | pendiente sync fila (definición `.md` creada; ver execution) |

## Librería (AC-1..AC-4)

- `PersistRef`: write plural `docs/{features,fixes,refactors}/`; read alias `docs/refactor/` sin mutar histórico.
- `GitSha40`: solo 40 hex; rechaza `HEAD`/corto/no-hex.
- `ValidacionManifest`: checks secuencia canónica; deserializa mapa legacy.
- `ObjectivesManifest` + ops DI: `resolve_persist_ref`, `read_validacion`, `check_open_acs`, `verify_diff_seal`, `reseal_validacion` sobre `FakeArtifactFs` / `FakeGitRevResolver`.
- Sin `std::fs` / `std::process` en módulos de dominio (`ops`, VOs, manifests).

## Core (AC-6)

- `CycleArtifactStorePort` + DTOs agnósticos + `InMemoryCycleArtifactStore`.
- Schemas Draft 2020-12 `sddia.cycle.*` + `cycle_schema_catalog` / emits schemars.
- Cero literales de dominio SE en el puerto Core (paths `docs/`, YAML, SHAs).

## Cápsula (AC-5)

- Package `sw-cycle-persist-capsule`, bin `sw-cycle-persist`.
- Ops cerradas D-P7; `UNKNOWN_OP` tipado.
- I/O `read_capsule_json_from_args` + `emit_success`/`emit_error`.

## Fase 1 / deuda (AC-7)

**No migrado** (explícito):

- `execute-process`, `sddia-qa verify-diff-digest`, hooks `pre-push`.
- Reescritura histórica `docs/refactor/` → `docs/refactors/`.
- Desacople total `execute-process` (`MAN-30`) → seguimiento + `PBI-SW-PERSIST-CLIENTS-MIGRATION`.

## Limitación runtime (honestidad)

Cerbero MCP **deniega** `cargo` (whitelist). Oráculos verdes `cargo test -p sw-cycle-persist` y rebuild de `sddia-qa`/`sddia-io` **no ejecutados** en esta sesión; Ola 0 rojo documentado en `oracle-red.log`. Argos debe validar tras rebuild en host autorizado.
