---
feature_name: aut-226-ecosystem-health-gitignore-dcc
created: "2026-12-12"
process: bug-fix
phase: execution
branch_name: fix/aut-226-ecosystem-health-gitignore-dcc
persist_ref: docs/fixes/aut-226-ecosystem-health-gitignore-dcc
document_id: PBI-FIX-ECOSYSTEM-HEALTH-GITIGNORE-DCC
tracker_ref: AUT-226
execution_id: "d9ff5ecd-2808-4990-aaff-19bf11c83896"
agent: tekton
---

# Implementation — AUT-226

## Resumen

Higiene Git: `ecosystem-health.json` pasa a artefacto de instancia ignorado (paridad telemetría / DLQ state). Runtime `fuse_ecosystem_health` sin cambio de ruta.

## Cambios

### H1 — `.gitignore` + índice (AC-1/2)

- Regla `.SddIA/observability/ecosystem-health.json` (AUT-226).
- `git rm --cached` — salida del índice; fichero en disco conservado e ignorado.

### Sin cambio Rust

Ningún `.rs` / `Cargo.toml` mutado; oráculos AC-3/4 sobre árbol existente.