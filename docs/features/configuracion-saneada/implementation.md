---
feature_name: configuracion-saneada
created: "2026-12-19"
updated: "2026-12-19"
process: feature
purpose: Registro de implementación — sanitized-config (AUT-293)
branch_name: feat/configuracion-saneada
persist_ref: docs/features/configuracion-saneada
pbi_ref: AUT-293
tracker_ref: AUT-293
execution_id: "4351a3a4-6f8c-469d-b141-7554bdad96fc"
phase: ide-implementation
status: implemented-pre-resume
---

# Implementación — configuracion-saneada (`AUT-293`)

## Alcance materializado

| Artefacto | Acción |
|-----------|--------|
| `SddIA/tools/sddia-qa/src/sanitized_config.rs` | **Nuevo** — matriz estática, `collect_snapshot` / `get` / `set`, CLI `run`, 7 tests `aut293_*` |
| `SddIA/tools/sddia-qa/src/lib.rs` | `pub mod sanitized_config` |
| `SddIA/tools/sddia-qa/src/main.rs` | `sanitized-config` en `usage()` y `match` |
| `SddIA/tools/sddia-qa/src/capabilities_manifest.rs` | slug `sanitized-config` + `F_SANITIZED_CONFIG` + `qa_io_contracts_ssot` |

## Sin tocar

`cumulo.paths.json`, `env.rs`, `sddia-io`, `sddia-core`, `LEGACY_SKIP_PENDING_DI` (24 entradas), `_agent_handoff.md`, `validacion.md`.

## Contrato

Subcomando `sanitized-config`; salida `sddia.qa.sanitized-config.output/1.0.0`; loader `load_hierarchical_env_merged` solo lectura; `unknown_key` para claves no listadas.

## Evidencia

`oracle-red.log`, `oracle-green.log`, `run-dcc-pre-pr-validation-suite.sh` exit 0.