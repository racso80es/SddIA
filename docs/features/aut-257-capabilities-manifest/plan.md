---
feature_name: aut-257-capabilities-manifest
created: "2026-12-15"
process: feature
purpose: Blueprint de ejecución — capabilities-manifest --json + verify-tools-index --json (AUT-257)
phases:
  - id: ola0_red_oracles_manifest
    status: done
  - id: module_capabilities_manifest_wire
    status: done
  - id: verify_tools_index_json
    status: done
  - id: tempdir_lib_vaccines_da2
    status: done
  - id: release_gates_doc_close
    status: done
branch_name: feat/aut-257-capabilities-manifest
persist_ref: docs/features/aut-257-capabilities-manifest
tracker_ref: AUT-257
document_id: PBI-CORE-CAPABILITIES-MANIFEST
depends_on: []
related:
  - PEGAMENTO_COGNITIVO
  - AUT-254
  - AUT-255
  - AUT-256
execution_id: "d3ec62ee-fbf0-41cf-bcd3-ba2b5ccbdabc"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
resume: true
feature_name_resume: aut-257-capabilities-manifest
---

# Plan — aut-257-capabilities-manifest (`AUT-257`)

Blueprint alineado a `spec.md` y laudos `L-CMD`…`L-ANCHOR`. Esfuerzo **M**. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`. Relevo: `resume: true`, mismo `execution_id`, `feature_name: aut-257-capabilities-manifest`.

## Fases declarativas (ejecutables por Tekton)

```yaml
phases:
  - id: ola0_red_oracles_manifest
    name: "Ola 0 — oráculos en rojo + baseline hermético"
    status: done
    intent: "Evidencia skill:git-manager (status); demostrar ausencia de capabilities-manifest y de aut257_ --lib; capturar verify-tools-index pre-JSON; oracle-red.log antes de genoma productivo (KZ-PRM-01)."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
    verification:
      - "<sddia-qa> capabilities-manifest --json → comando desconocido"
      - "capabilities_manifest.rs inexistente"
      - "cargo test -p sddia-qa --lib aut257_ → ausente/rojo"
  - id: module_capabilities_manifest_wire
    name: "Módulo capabilities_manifest + lib + CLI"
    status: done
    intent: "Crear capabilities_manifest.rs; pub mod en lib.rs; usage()+match en main.rs; collect_manifest RO con schema_version 1.0.0, compiled_capsules dinámico desde cumulo.paths.json, qa_commands, contracts, dynamic_asset NFT-ready; identidades origin/mode; elf_rel sin duplicar SddIA/; DOMAIN_BLIND/DA-2."
    delegates_to: ["agent:tekton"]
    verification:
      - "Compila sddia-qa"
      - "CLI capabilities-manifest --json emite shape v1"
      - "Roots resueltos desde SddIA/core/cumulo.paths.json (compiled_capsules)"
  - id: verify_tools_index_json
    name: "Extender verify-tools-index --json"
    status: done
    intent: "Refactor collect_report; run(repo, json_out); JSON con success/conteos/findings; stdout puro sin stderr en modo JSON; texto plano retrocompatible; export pub mod verify_tools_index en lib.rs; DA-2 en findings."
    delegates_to: ["agent:tekton"]
    verification:
      - "verify-tools-index --json → JSON success/counts/findings"
      - "Sin --json → OK/FAILED texto (paridad)"
      - "Modo JSON: 0 líneas stderr en caso OK y FAIL"
  - id: tempdir_lib_vaccines_da2
    name: "Vacunas TempDir --lib + DA-2"
    status: done
    intent: "Tests aut257_* sobre TempDir: manifiesto v1 determinista; dynamic_asset extensible; elf_rel sin doble SddIA/; VTI JSON ok/mismatch; 0 rutas absolutas de host; gate-eda-unit-no-real-backend; nombres ≤128 B."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
    verification:
      - "sddia-qa run-cargo-test -- -p sddia-qa --lib aut257_ verde"
      - "json_has_absolute_host_paths == false en todos los casos"
  - id: release_gates_doc_close
    name: "Release + gates DA-2/DOMAIN_BLIND + cierre documental"
    status: done
    intent: "cargo build --release -p sddia-qa; CA-1/CA-2 con SDDIA_ALLOW_STALE_RUNTIME=0; verificación final 0 abs host + DOMAIN_BLIND; implementation/execution; Argos validacion; Git skill:git-manager; sin docs/todos/ desde Tekton/Argos."
    delegates_to: ["agent:tekton", "agent:argos"]
    verification:
      - "SDDIA_ALLOW_STALE_RUNTIME=0 <release> capabilities-manifest --json → JSON v1 completo"
      - "SDDIA_ALLOW_STALE_RUNTIME=0 <release> verify-tools-index --json → JSON estructurado"
      - "validacion.md con evidencia real (no inventar APTO)"
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético; `oracle-red.log`: comando desconocido + fichero ausente + VTI pre-flag + filtro `aut257_` rojo/ausente. | AC-* (rojo documentado) |
| **T1** | `capabilities_manifest.rs` + `lib.rs` + `main.rs`; resolución cumulo; JSON v1; `dynamic_asset`; RO; DA-2; identidades. | CA-1, CA-4, CA-5 |
| **T2** | `verify_tools_index.rs` + despacho `main.rs`; `--json` + texto retro; export lib; findings relativos. | CA-2 |
| **T3** | Vacunas `--lib` TempDir (`aut257_*`): determinismo, extensibilidad, VTI ok/mismatch, DA-2. | CA-3, CA-5 |
| **T4** | Release `sddia-qa`; invocaciones canónicas; verificación final DA-2 + `DOMAIN_BLIND`; `implementation.md` / `execution.md`; Argos `validacion.md`; commits `skill:git-manager`; **no** semillas `docs/todos/`. | CA-1…CA-5 |

## Oráculos por ola

| Momento | Comando / prueba | Expectativa |
|---------|------------------|-----------|
| Ola 0 (rojo) | `<sddia-qa> capabilities-manifest --json`; `verify-tools-index --json` pre-PBI; `cargo test -p sddia-qa --lib aut257_` | fallo/ausencia → `oracle-red.log` |
| Post T1 | Compila; CLI emite shape v1 | claves presentes; 0 abs en muestra manual |
| Post T2 | CLI VTI `--json` / sin flag | JSON estructurado; texto retro; stderr limpio con `--json` |
| Post T3 | `sddia-qa run-cargo-test -- -p sddia-qa --lib aut257_` | AC-3 verdes; DA-2 en asserts |
| Post T4 | `SDDIA_ALLOW_STALE_RUNTIME=0 <release> …` + `validacion.md` | CA-1/CA-2 APTO solo con evidencia real; DOMAIN_BLIND |

## Orden y dependencias

```text
T0 → T1 → T2 → T3 → T4
```

- `depends_on: []` — sin bloqueo externo.
- Related **AUT-254** / **AUT-255** / **AUT-256**: reutilizar patrones RO/`--lib`/DA-2/`host_marker`; no mutar su genoma salvo imports compartidos mínimos.
- Related **PEGAMENTO_COGNITIVO** / F5: consumidores adoptan el contrato **fuera** de este PBI.

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git de proceso/ecosistema exclusivamente `skill:git-manager` (sin bypass raw destructivo).
- Subcomandos: **0** mutaciones Git/disco; solo lectura de cumulo/catálogos/índices.
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- No reabrir `L-CMD`…`L-ANCHOR`.
- Oráculo mecánico en rojo en Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- Verdad objetiva: sin corrida autorizada → no inventar APTO.
- Ancla topología: `SddIA/core/cumulo.paths.json` / evidencia `48602be3` — no hardcodear abs ni conteos de binarios.
- Verificación final obligatoria: DA-2 (`0` rutas absolutas de host) + `DOMAIN_BLIND`.
- **0** rutas absolutas de host en `spec.md` / `plan.md` / `tasks.md` / logs de fase.
