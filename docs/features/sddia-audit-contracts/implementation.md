---
feature_name: sddia-audit-contracts
created: "2026-12-30"
updated: "2026-12-30"
process: feature
branch_name: feat/sddia-audit-contracts
persist_ref: docs/features/sddia-audit-contracts
pbi_ref: AUT-355
document_id: PBI-AUD-1
execution_id: "a99cddb6-f73d-431a-8f25-da3882a00846"
norm_ref: features-documentation-pattern
agent: tekton
phase: implementation
items:
  - id: T1
    summary: Crate satélite sddia-audit-contracts, wrappers y GitSha40 local
  - id: T2
    summary: Payload, derived, WaveZeroMatrix, validate y computer
  - id: T3
    summary: Oráculos --lib AC-2
  - id: T4
    summary: Schema envelope, catálogo y conexión verify-contracts-parity en fuentes
---

# Implementation — sddia-audit-contracts (`AUT-355`)

## Resumen

Genoma productivo materializado según `spec.md` / `plan.md`: crate librería satélite `SddIA/crates/sddia-audit-contracts`, schema `sddia.audit.report` y cableado de paridad en fuentes de `sddia-qa`. Kernel, `sddia-io`, `execute-process` y `sw-cycle-persist` permanecen fuera de diff.

## Touchpoints

| Pieza | Ruta |
|-------|------|
| Crate satélite | `SddIA/crates/sddia-audit-contracts/` |
| Workspace | `SddIA/Cargo.toml` miembro `crates/sddia-audit-contracts` (no `default-members`) |
| Lock | `SddIA/Cargo.lock` |
| Schema | `SddIA/contracts/sddia.audit.report.schema.json` |
| Catálogo | `SddIA/contracts/contracts-contract.md` fila `sddia.audit.report` `1.0.0` |
| QA | `SddIA/tools/sddia-qa/Cargo.toml`, `SddIA/tools/sddia-qa/src/verify_contracts_parity.rs` |
| Ola 0 | `docs/features/sddia-audit-contracts/oracle-red.log` |

## Decisiones materializadas

- `AuditRelPath` / `AuditSlug` envuelven `RelRepoPath::parse` / `Slug::parse` sin mutar kernel.
- `GitSha40` local; manifiesto satélite sin `sw-cycle-persist`.
- `ConstitutionRef`: RelRepoPath o ID de documento; DA-2 fail-closed.
- `DerivableState` ignora `wave_zero_matrix`; veredicto solo findings + gaps.
- Envelope schema Draft 2020-12, `$id` `sddia.audit.report`, `additionalProperties: false`.
- Payload `schema_version` `1.0.0`; envelope describe el dual persistible.

## Fuera de alcance (sin diff)

`SddIA/sddia-core/`, `SddIA/sddia-io/`, `SddIA/engine/execute-process/`, `sw-cycle-persist/`, writers DualArtifactStore, `docs/todos/`, `docs/audits/AUT-355.md`.
