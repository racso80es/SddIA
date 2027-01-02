---
feature_name: sddia-qa-llm-runtime-status
created: "2027-01-02"
updated: "2027-01-02"
process: feature
purpose: Objetivos estabilizados AUT-380 — primitiva sddia-qa llm-runtime-status --json para diagnóstico de matriz de enrutamiento y disponibilidad
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/sddia-qa-llm-runtime-status
persist_ref: docs/features/sddia-qa-llm-runtime-status
pbi_ref: AUT-380
tracker_ref: AUT-380
execution_id: "c1f86c42-7bec-40fa-b0d1-190e4a593a55"
refinement_execution_id: "f4edfda0-e909-443f-96fd-c8e47dfe0430"
norm_ref: features-documentation-pattern
value_class: INFRA
effort_est: S
priority: 3
mayeuta_verdict: ok
open_decisions: 0
depends_on:
  - AUT-378
baseline_sha: 6ecdd4d5
---

# Objetivos — sddia-qa-llm-runtime-status

## Misión

Dotar a operadores y agentes de Canal 1 de `sddia-qa llm-runtime-status --json`: primitiva determinista, solo lectura y con coste `0` tokens LLM, que proyecta proveedor, modelo y `effort` efectivos por proceso, agente y perfil cognitivo, y la disponibilidad no destructiva de proveedores configurados, una vez vigente la matriz declarativa `AUT-378` (esquema `2.0.0`), con fallback v1. Diagnóstico reproducible sin inferencias, sin secretos y sin rutas absolutas de host. Ancla locked: `baseline_sha` `6ecdd4d5`.

## Objetivos

| ID | Objetivo | Métrica |
|----|----------|---------|
| O-1 | Subcomando RO `llm-runtime-status --json` en `SddIA/tools/sddia-qa/` | Invocación APTO `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa llm-runtime-status --json`; sin `--json` error no-cero; `0` mutaciones |
| O-2 | Proyección de matriz efectiva v2 y fallback v1 vía resolver AUT-378 | JSON observa proceso/agente/perfil, `deep_audit` y `effort` cuando schema es `2.0.0`; ausencia de `schema_version` o `1.0.0` = legado v1 |
| O-3 | Disponibilidad no destructiva desde `sanitized_config` y comprobación pasiva | `0` tokens LLM; `0` secretos; `0` rutas absolutas de host (DA-2); ancla `sanitized_config.rs` `L1-60` |
| O-4 | Contrato F5 `io_contracts` y tests `--lib` deterministas | Schema de salida registrado; tests v2/v1/DA-2/esquema `< 1 ms` sin red; P7 techo `109,000` |

## Alcance

Dentro:

- Subcomando `llm-runtime-status --json` en `SddIA/tools/sddia-qa/` (superficie `SddIA/tools/sddia-qa`, binario `SddIA/target/release/sddia-qa`).
- Proyección con `resolve_llm_runtime` / `parse_quota_policy` de `sddia-aduana` (dependencia `AUT-378`).
- Disponibilidad de `cursor`, `antigravity`, `local-llm` (y demás configurados) desde `SddIA/tools/sddia-qa/src/sanitized_config.rs` (`L1-60`; `SddIA/tools/sddia-qa/src/sanitized_config.rs:L1-60`) y presencia pasiva de command/endpoint/bindings.
- Registro del JSON Schema de salida en contratos F5 (`io_contracts`) y paridad en `sddia-qa`.
- Tests `--lib` de resolución v2, fallback v1, matriz saneada DA-2 y validación de esquema.

Fuera:

- Inferencia, ping HTTP o spawn de CLI de proveedor.
- Mutación de runtime local, vault, Git o disco al diagnosticar.
- `SddIA/sddia-core/`, `SddIA/sddia-core`, `SddIA/sddia-io/`, `SddIA/sddia-io`.
- Slugs comerciales de modelo hardcodeados en Rust.
- Semillas en `docs/todos/`.
- Auto-failover; esta primitiva diagnostica, no conmuta.

## Criterios (v2)

| id | nombre | estado |
|----|--------|--------|
| AC-1 | sddia-qa llm-runtime-status --json conforme a schema F5 io_contracts | open |
| AC-2 | Proyecta matriz v2/v1 y disponibilidad no destructiva; 0 tokens LLM, 0 secretos, 0 rutas absolutas | open |
| AC-3 | Tests --lib en verde (< 1 ms) y barrera P7 intacta (techo 109000) | open |

## Criterios de aceptación

AC-1 a AC-3 en `clarify.md` (D4).

## Evidencia locked (sin erosión)

`SddIA/sddia-core` · `SddIA/sddia-io` · `SddIA/target/release/sddia-qa` · `SddIA/tools/sddia-qa` · `SddIA/tools/sddia-qa/src/sanitized_config.rs` · `L1-60` · `6ecdd4d5` · `AUT-378` · `SddIA/sddia-core/` · `SddIA/sddia-io/` · `SddIA/tools/sddia-qa/` · `SddIA/tools/sddia-qa/src/sanitized_config.rs:L1-60` · `antigravity` · `baseline_sha` · `cursor` · `deep_audit` · `effort` · `io_contracts` · `llm-runtime-status` · `local-llm` · `sanitized_config` · `sddia-qa`

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- `features-documentation-pattern`; tracker Linear sin copia en `docs/todos/`.
- Mayeuta estabiliza qué/por qué; Dedalo diseña. AC permanecen `open` en esta fase.
