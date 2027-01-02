---
feature_name: sddia-qa-llm-runtime-status
created: "2027-01-02"
updated: "2027-01-02"
process: feature
purpose: Especificación técnica — primitiva sddia-qa llm-runtime-status --json (AUT-380)
base: main
scope: >-
  SddIA/tools/sddia-qa: subcomando RO llm-runtime-status --json; dependencia sddia-aduana;
  registro F5 sddia.qa.llm-runtime-status.output/1.0.0; tests aut380_* --lib;
  P7: 0 LOC execute-process/src; techo 109000 LOC
branch_name: feat/sddia-qa-llm-runtime-status
persist_ref: docs/features/sddia-qa-llm-runtime-status
pbi_ref: AUT-380
tracker_ref: AUT-380
execution_id: "c1f86c42-7bec-40fa-b0d1-190e4a593a55"
refinement_execution_id: "f4edfda0-e909-443f-96fd-c8e47dfe0430"
norm_ref: features-documentation-pattern
agent: tekton
phase: saneamiento-documental
status: spec-ready
depends_on:
  - AUT-378
effort_est: S
value_class: INFRA
baseline_sha: 7d73e9ab
---

# Especificación técnica — sddia-qa-llm-runtime-status (`AUT-380`)

Entrada: `objectives.md`, `clarify.md` y semilla refine **AUT-380** (Canal 1 RO para diagnóstico de matriz LLM). Implementación sellada en commit `01f29ee9` sobre rama `feat/sddia-qa-llm-runtime-status`. Línea base verificada `main @ 7d73e9ab`; presupuesto P7 en `execute-process/src`: **107.856 / 109.000 LOC** (colchón 1.144 LOC). Depende de resolver declarativo **AUT-378** (`sddia-aduana::llm_runtime_resolver`).

## 1. Objetivo

Exponer `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa llm-runtime-status --json` como primitiva **solo lectura**, **0 tokens LLM**, que proyecta la matriz efectiva (v2 y fallback v1) y disponibilidad pasiva de proveedores sin secretos ni rutas absolutas de host (DA-2).

## 2. Superficie productiva (commit `01f29ee9`)

| Artefacto | Rol |
|-----------|-----|
| `SddIA/tools/sddia-qa/src/llm_runtime_status.rs` | Núcleo `collect_report` / `run`; proyecciones vía `resolve_llm_runtime`, `parse_quota_policy` |
| `SddIA/tools/sddia-qa/Cargo.toml` | Dependencia directa `sddia-aduana` |
| `SddIA/tools/sddia-qa/src/lib.rs` / `main.rs` | Wire CLI |
| `SddIA/tools/sddia-qa/src/capabilities_manifest.rs` | Slug `llm-runtime-status`; IO `sddia.qa.llm-runtime-status.output/1.0.0` |

Reutiliza `repo_baseline_status::json_has_absolute_host_paths`, `allowed_agent_runtime_roles`, `is_configured_for`, `local_runtime_config_path` (vía `execute-process`). **No** importa el módulo `sanitized_config` directamente; misma semántica DA-2 en salida.

## 3. Contrato de salida (F5)

- `schema_version`: `1.0.0` (sobre del subcomando).
- `output_schema.$id`: `sddia.qa.llm-runtime-status.output/1.0.0`.
- Campos: `config` (`runtime_schema_version`, `on_quota_exceeded`, `quota_policy`), `providers[]` (transporte, `command_configured`, `availability`), `projections[]` (resolución por proceso/perfil), `agent_runtime` (relay/CLI configurado).
- Fail-closed DA-2: si serialización contiene rutas absolutas → exit `1`, stderr `da2_reject`.

## 4. Criterios de aceptación y oráculos

### AC-1 — JSON conforme F5

- Oráculo: `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa llm-runtime-status --json` → `success: true`, `output_schema.$id` registrado en `capabilities-manifest --json`.
- Vacunas: `aut380_manifest_slug_registered`, live smoke post-sellado.

### AC-2 — Matriz v2/v1 y disponibilidad sin secretos

- Oráculo: proyecciones con `schema` `1.0.0` o `2.0.0`; `providers` con estados `headless_ready` / `relay` / `command_missing`; salida sin literales de API key (`aut380_output_has_no_secret_values`).
- DA-2: `aut380_da2_rejects_absolute_paths_in_config` + `json_has_absolute_host_paths` en stdout.

### AC-3 — Tests `--lib` y P7

- Oráculo: `RUSTFLAGS="-Dwarnings" cargo test -p sddia-qa --lib` → `192 passed; 0 failed` (sesión sellado).
- P7: `git diff 7d73e9ab..HEAD -- SddIA/engine/execute-process/src` vacío; cambios acotados a `SddIA/tools/sddia-qa/`.

## 5. Ola 0

`oracle-red.log` retrospectivo en `7d73e9ab`: módulo y slug ausentes (git show). Post-implementación: `oracle-green.log` en persist_ref.

## 6. Fuera de alcance

Mutación de runtime, inferencia LLM, cambios en `SddIA/sddia-core`, `SddIA/sddia-io`, `execute-process/src`, auto-failover de proveedor.

## 7. Evidencia locked

`SddIA/tools/sddia-qa`, `SddIA/target/release/sddia-qa`, `SddIA/tools/sddia-qa/src/sanitized_config.rs`, `AUT-378`, `llm-runtime-status`, `io_contracts`, `deep_audit`, `effort`, `7d73e9ab`, `109000`.