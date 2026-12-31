---

feature_name: aut-364
process: bug-fix
phase: execution
agent: tekton
branch_name: fix/aut-364
persist_ref: docs/fixes/aut-364
pbi_ref: AUT-364
status: implemented
execution_id: "4cc80df1-7f3f-49a8-ad30-4cb0db11e265"
---
# Implementation — AUT-364

## Cambio

En `parse_cli_structured_stdout` (`kalma2-agent-runtime-cursor.py`):

- Variable `init_model` capturada de registros `type=system` / `subtype=init` (último no vacío antes del terminal).
- Tras leer `model`/`provider` del terminal `result`, si no hay `model` en el parseo, se asigna `init_model` (D2–D3).
- Docstring actualizado: `model` puede provenir de `result` o de `system/init`.

Sin cambios en `seal_verified_llm_attrs`, `normalize_provider_usage`, peaje Rust ni rollup (`spec` D4/D7).

## Vacunas nuevas

`SddIA/scripts/tools/test_kalma2_runtime_aut364.py` — seis pruebas `aut364_*` según spec §L2 (incl. integración mockeada `run_agent_phase`).

## Evidencia

- `oracle-red.log` — rojo AC-1 antes del fix.
- `oracle-green.log` — regresión completa post-fix.
