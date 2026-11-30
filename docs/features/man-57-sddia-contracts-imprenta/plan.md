---
feature_name: man-57-sddia-contracts-imprenta
created: "2026-11-30"
process: feature
purpose: Blueprint de proceso Ola 0 — contracts tipados + Imprenta sddia-artifacts
phases:
  - ola0-red-oracles-and-hermetic-baseline
  - sddia-io-envelope-dto-validate-yaml
  - contracts-ssot-and-parity-gate
  - sddia-artifacts-imprenta-capsule
  - entity-contracts-schema-pointers
  - ci-dcc-wiring-and-close
branch_name: feat/man-57-sddia-contracts-imprenta
persist_ref: docs/features/man-57-sddia-contracts-imprenta
tracker_ref: MAN-57
document_id: PBI-SDDIA-CONTRACTS-IMPRENTA
execution_id: "bc24ded9-9588-44bc-a57c-d1aa05c62d65"
---
# Plan — man-57-sddia-contracts-imprenta

## Fases declarativas (blueprint)

```yaml
phases:
  - id: ola0_red_oracles
    name: "Ola 0 — baseline hermético y oráculos en rojo"
    intent: "Registrar baseline limpio y capturar fallo esperado de AC-1..AC-5 en oracle-red.log antes de tocar genoma/productivo."
    delegates_to: ["tool:sddia-qa", "skill:filesystem-manager"]
  - id: extend_sddia_io
    name: "Extender sddia-io (envelope, DTOs, validate, YAML)"
    intent: "Añadir serde_yaml/schemars, TypedEnvelope, ImprentaArtifactV1, validación y serialización YAML sin I/O a disco."
    delegates_to: ["skill:filesystem-manager"]
  - id: contracts_ssot_parity
    name: "SSOT contracts + gate verify-contracts-parity"
    intent: "Alta directories.contracts, contracts-contract.md, schemas MVP y aduana sddia-qa con paridad 1:1."
    delegates_to: ["skill:filesystem-manager", "tool:sddia-qa"]
  - id: imprenta_capsule
    name: "Cápsula Imprenta sddia-artifacts"
    intent: "Tool CLI que valida JSON contra schema y materializa Markdown/YAML solo tras validación (reject-before-write)."
    delegates_to: ["skill:filesystem-manager", "tool:sddia-artifacts"]
  - id: entity_schema_pointers
    name: "Punteros input_schema/output_schema en contratos de entidad"
    intent: "Declarar rutas bajo directories.contracts en process/agents/actions/skills/tools-contract vía entity-manager."
    delegates_to: ["action:execute-process"]
  - id: ci_close
    name: "CI/DCC, tests verdes y cierre"
    intent: "Cablear gate en workflow/DCC, verificar oráculos en verde, sync órganos si aplica, evolution-register y delivery-close-cycle."
    delegates_to: ["tool:sddia-qa", "skill:git-manager", "action:execute-process"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético (`git status --porcelain` vacío vía evidencia `skill:git-manager`; raíz sin residuos EDA); stubear/registrar oráculos `AC-1..AC-5` y capturar ejecución en rojo en `oracle-red.log` **antes** de materializar schemas/DTOs productivos. | AC-1..AC-5 |
| **T1** | Extender `SddIA/sddia-io`: deps `serde_yaml` + `schemars`; módulos envelope/contracts/validate/imprenta; tests `yaml_special_chars_roundtrip`. | AC-2, AC-4 |
| **T2** | `directories.contracts` en `cumulo.paths.json` (bump SemVer paths); crear `SddIA/contracts/contracts-contract.md` + `sddia.envelope.schema.json` + `imprenta.artifact.schema.json`; implementar `verify_contracts_parity` en `sddia-qa`. | AC-1, AC-2, AC-5 |
| **T3** | Alta tool `sddia-artifacts` (crate + `.md` + fila `tools/index.md`); pipeline validate→materialize; tests `reject_before_write`; plantillas solo bajo `SddIA/templates/`. | AC-3, AC-4 |
| **T4** | Mutar los cinco `*-contract.md` de entidad con `input_schema`/`output_schema` **solo** vía `./sddia-run.sh --process entity-manager` (`update`); verificar cambio de `hash_signature`. | AC-5 |
| **T5** | Cablear `sddia-qa verify-contracts-parity` en `.github/workflows/sddia-index-qa.yml` y `SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh`; `cargo test`/`verify-*` verdes; `sddia-qa evolution-register`; `validacion.md`; `delivery-close-cycle`; Git solo vía `skill:git-manager`. | AC-1..AC-5 |

## Oráculos por ola

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 (rojo) | `SddIA/target/debug/sddia-qa verify-contracts-parity --json` (+ tests stub si aplica) | `ok: false` → `oracle-red.log` |
| Post T2/T3 | `verify-contracts-parity --json`; `cargo test -p sddia-io yaml_special_chars_roundtrip`; `cargo test -p sddia-artifacts reject_before_write` | verde |
| Cierre | Suite DCC + workflow index-qa incluyen el gate | CI verde |

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas; Git solo `skill:git-manager`.
- Prohibido editar genoma de entidad a mano; Kaizen TODOs solo vía `agent:cumulo` o evento `Kaizen_Alert_Required`.
- No ampliar alcance a migración de `validacion.md` / evolution / refine-item ni a reescritura del mapa topológico `contracts`.
