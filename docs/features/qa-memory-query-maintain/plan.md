---
feature_name: qa-memory-query-maintain
created: "2026-12-20"
updated: "2026-12-20"
process: feature
purpose: Blueprint de ejecución — Canal 1 memory-query + memory-maintain vía DI (AUT-306 / PBI-MEM2-02)
phases:
  - id: wire_slugs_manifest
    status: done
  - id: implement_memory_query
    status: done
  - id: implement_memory_maintain
    status: done
  - id: vaccines_build_seal
    status: done
  - id: dcc_pre_pr_suite
    status: done
branch_name: feat/qa-memory-query-maintain
persist_ref: docs/features/qa-memory-query-maintain
tracker_ref: AUT-306
document_id: PBI-MEM2-02
execution_id: "8f09d2be-8fe6-407f-9019-f7619ad54a4f"
refinement_execution_id: "80936b48-fec9-4b2d-8969-2882cf8310a8"
anchor_sha: "003a55c3"
effort_est: S
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
dedalo_verdict: ok
depends_on:
  - AUT-303
  - AUT-304
---

# Plan — qa-memory-query-maintain (`AUT-306`)

Blueprint alineado a `spec.md` y laudos `L-*` en `clarify.md`. Esfuerzo **S**. Una entrega ≈ un PR vía `skill:git-manager`.

Dependencias ya APTO: **AUT-303** (`atoms.query`), **AUT-304** (`evolution.compact_versions` / `evolution.import_legacy`).

## Fases declarativas

```yaml
phases:
  - id: wire_slugs_manifest
    name: "Slugs + F5 / qa_io_contracts_ssot"
    status: done
    intent: >
      Registrar memory-query y memory-maintain en qa_command_slugs (orden estable),
      QA_CLI_FLAG_TABLE con F_MEMORY_IO (--json + --request-file), y qa_io_contracts_ssot
      con sddia.qa.memory-query.output/1.0.0 y sddia.qa.memory-maintain.output/1.0.0.
      Paridad 1:1 tabla↔slugs; sin fijar conteo numérico de qa_commands.
    delegates_to: ["agent:tekton"]
  - id: implement_memory_query
    name: "Módulo memory_query + wiring CLI"
    status: done
    intent: >
      memory_query.rs: parse --json/--request-file/stdin; validar budget+trust_tier;
      resolve_memory_tool_id(CAP_EVOLUTION_STORE); invoke_tool_capsule_json atoms.query
      con repository_path="."; emit sanitize_value + DA-2; lib/main wiring.
    delegates_to: ["agent:tekton"]
  - id: implement_memory_maintain
    name: "Módulo memory_maintain + wiring CLI"
    status: done
    intent: >
      memory_maintain.rs: normalize_actions (default ambas); resolve once; invoke
      evolution.compact_versions e evolution.import_legacy (stop-on-error=no);
      rechazo legacy_json_rel absoluto; emit DA-2; lib/main wiring.
    delegates_to: ["agent:tekton"]
  - id: vaccines_build_seal
    name: "Vacunas, release build, sellado"
    status: done
    intent: >
      cargo test -p sddia-qa --lib (memory_query + memory_maintain + SSOT/Cargo);
      cargo build --release -p sddia-qa (sin --workspace); seal-capsules names sddia-qa
      si hace falta; verify-compiled-capsules --json → KA-TOR-01
      (binary_count==crate_count, stale/missing 0, success true).
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: dcc_pre_pr_suite
    name: "Suite pre-PR + manifiesto F5"
    status: done
    intent: >
      run-dcc-pre-pr-validation-suite.sh; capabilities-manifest --json con ambos slugs
      e io_contracts no vacíos; oracle-green.log; implementation/execution sin KM writes.
    delegates_to: ["agent:tekton"]
```

## Orden y gates

1. **wire_slugs_manifest** antes o en el mismo commit que los módulos (test `aut272_cli_flags_parity_with_slugs` no debe quedar rojo a medias).
2. **implement_*** pueden ir en paralelo lógico tras el wire; preferible un solo PR.
3. **vaccines_build_seal** exige build release + sellado **antes** de DCC si el binario QA cambia.
4. **dcc_pre_pr_suite** cierra forja; Argos no escribe `docs/todos/`.

## Restricciones no relajables (handoff Tekton)

- Delegación vía `memory.provider` / `resolve_memory_tool_id`; sin hardcode tool id productivo.
- Sin deps `lancedb`/`arrow`/`tokio` en `SddIA/tools/sddia-qa/Cargo.toml`.
- `--json` obligatorio; `io_contracts` no vacíos para ambos slugs.
- 0 rutas absolutas de host en JSON emitido.
- No reimplementar MEM2-01/06 en QA; no mutar `memory-store-status`.
- Cápsulas: solo invariante igualdad; prohibido número mágico de binarios.
- Git solo `skill:git-manager`; 0 writes KM desde Tekton/Argos/Dedalo.
