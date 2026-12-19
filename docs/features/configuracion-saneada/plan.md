---
feature_name: configuracion-saneada
created: "2026-12-19"
updated: "2026-12-19"
process: feature
purpose: Blueprint de ejecución — sanitized-config --json (matriz write_only / forbidden / readable_mutable) AUT-293
phases:
  - id: ola0_red_oracles_sanitized_config
    status: done
  - id: module_sanitized_config_matrix
    status: done
  - id: wire_cli_f5_manifest
    status: done
  - id: tempdir_lib_vaccines_da2_gates
    status: done
  - id: release_ka_tor_doc_close
    status: done
branch_name: feat/configuracion-saneada
persist_ref: docs/features/configuracion-saneada
pbi_ref: AUT-293
tracker_ref: AUT-293
tracker_channel: ".SddIA/state/tracker-outbound/AUT-293.jsonl"
refinement_execution_id: "2dc88a8c-ec8b-4218-8b47-939f5b8d2008"
execution_id: "4351a3a4-6f8c-469d-b141-7554bdad96fc"
agent: dedalo
phase: diseno-blueprint
status: ide-impl-complete-pre-resume
norm_ref: features-documentation-pattern
resume: true
feature_name_resume: configuracion-saneada
depends_on: []
related:
  - AUT-287
  - AUT-255
  - AUT-257
  - AUT-272
---

# Plan — configuracion-saneada (`AUT-293`)

Blueprint alineado a `spec.md` y laudos D0–D6 / L-*. Esfuerzo **M**. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`. Relevo: `resume: true`, mismo `execution_id`, `feature_name: configuracion-saneada`.

## Fases declarativas (ejecutables por Tekton)

```yaml
phases:
  - id: ola0_red_oracles_sanitized_config
    name: "Ola 0 — oráculos en rojo + baseline hermético"
    status: done
    intent: "Evidencia skill:git-manager (status); demostrar ausencia de sanitized-config / sanitized_config.rs / aut293_ --lib; capturar capabilities-manifest sin slug; oracle-red.log antes de genoma productivo (KZ-PRM-01)."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
    verification:
      - "<sddia-qa> sanitized-config --json → comando desconocido"
      - "sanitized_config.rs inexistente"
      - "cargo test -p sddia-qa --lib aut293_ → ausente/rojo"
      - "capabilities-manifest --json sin slug sanitized-config"
  - id: module_sanitized_config_matrix
    name: "Módulo sanitized_config + matriz SSOT + loader RO"
    status: done
    intent: "Crear sanitized_config.rs con KeyClass, allowlists write_only/forbidden/readable_mutable (L-DEFAULT), collect_snapshot/get/set, load_hierarchical_env_merged sin mutar std::env, lectura RO de instance.llm_* vía cumulo.paths.json, DA-2 fail-closed, cero shell/source."
    delegates_to: ["agent:tekton"]
    verification:
      - "Compila sddia-qa con el módulo en lib"
      - "classify_key + snapshot determinista sobre TempDir"
  - id: wire_cli_f5_manifest
    name: "Wire main.rs + F5 capabilities_manifest"
    status: done
    intent: "usage()+match sanitized-config; pub mod en lib.rs; qa_command_slugs + QA_CLI_FLAG_TABLE (--json/--get/--set/--value) + io_contracts sddia.qa.sanitized-config.output/1.0.0; paridad aut272 table↔slugs."
    delegates_to: ["agent:tekton"]
    verification:
      - "CLI sanitized-config --json emite schema_version 1.0.0"
      - "capabilities-manifest --json proyecta slug con cli_flags e io_contracts"
  - id: tempdir_lib_vaccines_da2_gates
    name: "Vacunas TempDir --lib + gates env + anti-secreto"
    status: done
    intent: "Tests aut293_* : snapshot oculta secretos; forbidden/unknown fail-closed; readable_mutable roundtrip en tempfile; DA-2; gates gate-no-env-bypass y gate-env-dotenv-shell-hazard verdes sin ampliar LEGACY_SKIP_PENDING_DI; nombres ≤128 B."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
    verification:
      - "sddia-qa run-cargo-test -- -p sddia-qa --lib aut293_ verde"
      - "secretos sintéticos ausentes de stdout/stderr"
      - "gate-no-env-bypass / gate-env-dotenv-shell-hazard OK"
  - id: release_ka_tor_doc_close
    name: "Release + KA-TOR-01 + cierre documental"
    status: done
    intent: "cargo build --release -p sddia-qa; invocaciones canónicas SDDIA_ALLOW_STALE_RUNTIME=0; verify-compiled-capsules --json (binary_count==crate_count, stale/missing 0, success); implementation/execution; Argos validacion; Git skill:git-manager; sin docs/todos/ desde Tekton/Argos."
    delegates_to: ["agent:tekton", "agent:argos"]
    verification:
      - "SDDIA_ALLOW_STALE_RUNTIME=0 <release> sanitized-config --json → AC-1/AC-4"
      - "verify-compiled-capsules --json → KA-TOR-01 limpio"
      - "validacion.md con evidencia real (no inventar APTO)"
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético; `oracle-red.log`: comando desconocido + fichero ausente + `aut293_` rojo/ausente + manifest sin slug. | AC-* (rojo documentado) |
| **T1** | `sanitized_config.rs` + matriz + loader RO + DA-2 + perfiles llm_* desde cúmulo. | AC-1, AC-2, AC-4 |
| **T2** | `lib.rs` + `main.rs` + `capabilities_manifest.rs` (slug/flags/io_contracts). | AC-5 |
| **T3** | Vacunas `--lib` TempDir (`aut293_*`) + gates env verdes sin legacy nuevo. | AC-3, AC-6a |
| **T4** | Release; CLI canónica; `verify-compiled-capsules`; `implementation.md` / `execution.md`; Argos `validacion.md`; commits `skill:git-manager`; **no** semillas `docs/todos/`. | AC-1…AC-6 |

## Oráculos por ola

| Momento | Comando / prueba | Expectativa |
|---------|------------------|-----------|
| Ola 0 (rojo) | `sanitized-config --json`; filtro `aut293_`; manifest slug | fallo/ausencia → `oracle-red.log` |
| Post T1 | Compila; collect_snapshot TempDir | shape v1; secretos ocultos |
| Post T2 | CLI + `capabilities-manifest --json` | slug + `cli_flags` + `io_contracts` |
| Post T3 | `run-cargo-test -- -p sddia-qa --lib aut293_` + gates env | AC-3/AC-6a verdes |
| Post T4 | Release + `verify-compiled-capsules --json` + `validacion.md` | KA-TOR-01; APTO solo con evidencia real |

## Orden y dependencias

```text
T0 → T1 → T2 → T3 → T4
```

- `depends_on: []` — sin bloqueo externo.
- Related **AUT-287**: colateral no bloqueante; no reabrir gate dotenv spacing.
- Related **AUT-255** / **AUT-257** / **AUT-272**: reutilizar DA-2, patrón `--lib`/F5/`cli_flags`; no mutar su genoma salvo imports mínimos.

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git de proceso/ecosistema exclusivamente `skill:git-manager` (sin bypass raw destructivo).
- Primitiva: **0** shell/`source`; loader RO (`load_hierarchical_env_merged`); **0** nuevas entradas `LEGACY_SKIP_PENDING_DI`.
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- No reabrir D0–D6 / L-*.
- Oráculo mecánico en rojo en Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- Verdad objetiva: sin corrida autorizada → no inventar APTO.
- Anclas: `SddIA/core/cumulo.paths.json` (`env_hierarchy`, `instance.llm_*`); **0** rutas absolutas de host en artefactos de fase / JSON emitido.
