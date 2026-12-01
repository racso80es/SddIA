---
feature_name: aut-141-ppr-yaml-raii
created: "2026-12-01"
updated: "2026-12-01"
process: bug-fix
phase: Ejecución
branch_name: fix/aut-141-ppr-yaml-raii
persist_ref: docs/fixes/aut-141-ppr-yaml-raii
tracker_ref: AUT-141
document_id: PBI-909e0ee1
uuid: 08a66334-d86e-4550-a207-6ab68f42f846
execution_id: "82333982-3627-4939-9298-b96b574266cd"
agent: tekton
---

# Implementation — AUT-141 PPR YAML RAII

## Resumen

Separación juicio vs serialización en `pull-request-review`: Argos emite `ReviewVerdictDto` JSON; Imprenta (MAN-57/`serde_yaml`) escribe `validacion.md`; el cierre residual restaura `persist_ref` + allowlist efímera también en aborto; `execution_report.status_code` se persiste tras el veredicto final.

## Cambios por superficie

### H0 — Dependencia MAN-57

Confirmado en árbol: `SddIA/contracts/` (`imprenta.artifact`, envelope), `sddia-io::{ImprentaArtifactV1, materialize_*}`.

### H1 — Contrato `ReviewVerdictDto`

- `SddIA/contracts/sddia.agent.review-verdict.schema.json`
- DTO + `to_imprenta_artifact` en `SddIA/sddia-io/src/contracts.rs`
- Catálogo `ola0_schema_catalog` + `emit_review_verdict_schema`
- Paridad: `SddIA/tools/sddia-qa/src/verify_contracts_parity.rs`
- Familia: `SddIA/contracts/contracts-contract.md`

### H2 — Materialización post-F5

- Módulo nuevo `SddIA/engine/execute-process/src/engine/ppr_review_verdict.rs`
- Hook en `residual_runner` tras «Veredicto y bloqueo» (skip si `ppr_verdict_skip_llm`)
- Fricción tipada: `review_verdict_contract_invalid`

### H3 — Cierre RAII

- `restore_persist_ref_worktree` incondicional en PPR (éxito y aborto)
- `restore_ppr_ephemeral_state` allowlist `.SddIA/state/dlq-kaizen-alerts.json`
- Atestación / promote `aprobado` solo si `verdict.success`

### H4 — `execution_report` final

- `try_persist_execution_report` movido **después** de gates/restore que mutan `status_code`

### H5 — Brief / doctrina Argos

- `kalma2-agent-runtime-cursor.py` `role_brief`: PPR → `verdict.json`; prohibido YAML libre de `validacion.md`
- Nota §6 en `SddIA/agents/argos.md` (hash frontmatter sin reseal entity-manager)

### H6 — Tests

- Round-trip colon en `sddia-io` / `ppr_review_verdict`
- Restore efímero + `execution_report.status_code == 1` en crate execute-process

## Fuera de alcance respetado

- Sin tocar worktrees/ramas AUT-137 / AUT-139
- Sin endurecer solo el prompt de comillas
- Sin TODOs bajo `docs/todos/`
