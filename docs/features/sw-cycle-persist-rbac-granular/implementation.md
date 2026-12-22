---
feature_name: sw-cycle-persist-rbac-granular
created: "2026-12-22"
updated: "2026-12-22"
process: feature
persist_ref: docs/features/sw-cycle-persist-rbac-granular
branch_name: feat/sw-cycle-persist-rbac-granular
pbi_ref: AUT-328
tracker_ref: AUT-328
execution_id: "5634b3b3-c628-4dc4-a61f-c78f49130752"
norm_ref: features-documentation-pattern
agent: tekton
phase: Turno-1-higiene
items:
  - id: T1-cerbero-di
    path: SddIA/engine/execute-process/src/engine/cerbero_di_rbac.rs
  - id: T1-invoke-gate
    path: SddIA/engine/execute-process/src/engine/capsules.rs
  - id: T1-bind-reactor
    path: SddIA/engine/execute-process/src/engine/capability_di_reactor.rs
  - id: T2-mcp-cerbero
    path: SddIA/tools/sddia-workspace-server/src/cerbero.rs
  - id: T2-mcp-project
    path: SddIA/tools/sddia-workspace-server/src/project.rs
  - id: T2-mcp-server
    path: SddIA/tools/sddia-workspace-server/src/server.rs
  - id: T3-genome
    path: SddIA/tools/sddia-workspace-server.md
---

# Implementación — sw-cycle-persist-rbac-granular (`AUT-328`)

Opción R2: RBAC granular por operación y entrada MCP `sw_cycle_persist` sobre ELF único `sw-cycle-persist`.

`persist_ref`: `docs/features/sw-cycle-persist-rbac-granular` (`PersistKind::Feature`).

## Touchpoints R2

| Path | Cambio |
|------|--------|
| `SddIA/engine/execute-process/src/engine/cerbero_di_rbac.rs` | `collect_persist_op_grants`, `authorize_persist_operation`, invoke-time deny `RbacDenied` |
| `SddIA/engine/execute-process/src/engine/capsules.rs` | Gate `sw-cycle-persist` antes del spawn |
| `SddIA/engine/execute-process/src/engine/capability_di_reactor.rs` | Autorización por `requested_op` / `persist_op` en bind persist |
| `SddIA/tools/sddia-workspace-server/src/project.rs` | `mcp.sw_cycle_persist.allow_seal` default `false` |
| `SddIA/tools/sddia-workspace-server/src/cerbero.rs` | `PersistServerProfile`, `persist_op_allowed`; `--tool` intacto |
| `SddIA/tools/sddia-workspace-server/src/server.rs` | `tools/list` + gate `sw_cycle_persist` + `invoke_skill(..., "sw-cycle-persist")` |
| `SddIA/tools/sddia-workspace-server.md` | Genoma con superficie MCP; hash actualizado vía `entity-manager` |
| `SddIA/core/eda-coverage.json` | Cobertura EDA tras sello de tool |

`SddIA/tools/sddia-workspace-server/src/capsules.rs` (sin diff en Turno 1): `resolve_native_capsule` / `invoke_skill` hacia `sw-cycle-persist`.

## Saneamiento colateral AC-6 (laudado)

Migración `_fixture-*` → `fixture-lab-*`:

- **4** `.rs`: `agent_runtime.rs`, `apto_coherence.rs`, `diff_seal.rs`, `done_gate.rs`
- **6** markdown bajo `docs/features/fixture-lab-done-gate-lab*` (rename + frontmatter); Turno 1 corrige `fixture-lab-done-gate-lab-both/objectives.md:2`

Habilitador de AC-6 sobre slugs inválidos en `main @ 352e12db`; **laudado por el Vértice Biológico** (colateral fuera de `spec.md` §3, trazado para revisión de alcance).

## Oráculos (Turno 1 — `oracle-green.log`)

| Oráculo | Resultado |
|---------|-----------|
| `cargo test -p execute-process --lib` | **1392 passed**, 0 failed, 1 ignored |
| `cargo test -p sddia-workspace-server` | **30 passed** |
| `cargo test -p execute-process --lib cerbero_di_rbac::` | **17 passed** |
| `verify-compiled-capsules --json` | **41/41**, `stale_count: 0`, `missing_count: 0`, `success: true` |
| `verify-tools-index --json` | `success: true`, `findings_count: 0` |

Consumidores de fixtures lab en código: `done_gate.rs` (`feat("fixture-lab-done-gate-lab*")`), `diff_seal.rs` (`persist_ref_is_lab_fixture`, tests `aut53`/`aut54`), `apto_coherence.rs` (`fixture-lab-ka-close`).

Detalle de fases y excepción soberana: `execution.md`.