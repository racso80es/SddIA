---
contract_version: "1.0.0"
entity_type: "contracts"
jurisdiction: "Core SddIA"
schema_dialect: "json-schema-draft-2020-12"
capabilities:
  - "contracts-schema-governance"
  - "typed-envelope-validation"
  - "imprenta-reject-before-write"
authorized_templates:
  - "imprenta-artifact"
---

# Contrato de familia — SddIA/contracts (Ola 0)

SSOT de esquemas tipados (JSON Schema Draft 2020-12) para el intercambio interno y la Imprenta determinista (`sddia-artifacts`).

## 1. Anclaje topológico

- Ruta física: `directories.contracts` → `SddIA/contracts/` en `cumulo.paths.json`.
- **Distinto** del mapa topológico `contracts` (rutas a `*-contract.md` de entidades).
- Este documento (`contracts-contract.md`) es el contrato legal de la familia; **no** se registra en el mapa topológico `contracts` en Ola 0.

## 2. Naming y versionado

| Regla | Valor |
|-------|-------|
| Fichero schema | `<id>.schema.json` (id kebab/dot estable) |
| Envelope | `{ "schema": "<id>", "version": "<semver>", "data": { } }` |
| Dialect | Draft 2020-12 |
| Paridad | 1:1 struct Rust (`JsonSchema`) ↔ fichero en disco (gate `verify-contracts-parity`) |

## 3. Catálogo MVP Ola 0 (+ extensión post-Ola0)

| schema id | SemVer | Fichero | DTO Rust |
|-----------|--------|---------|----------|
| `sddia.envelope` | `1.0.0` | `sddia.envelope.schema.json` | `TypedEnvelope` |
| `imprenta.artifact` | `1.0.0` | `imprenta.artifact.schema.json` | `ImprentaArtifactV1` |
| `sddia.agent.review-verdict` | `1.0.0` | `sddia.agent.review-verdict.schema.json` | `ReviewVerdictDto` |
| `sddia.agent.refine-input` | `1.0.0` | `sddia.agent.refine-input.schema.json` | `RefineInputDto` |
| `sddia.agent.refine-output` | `1.0.0` | `sddia.agent.refine-output.schema.json` | `RefineOutputDto` |
| `sddia.evolution.intent` | `1.0.0` | `sddia.evolution.intent.schema.json` | `EvolutionIntentDto` |
| `sddia.cycle.artifact-ref` | `1.0.0` | `sddia.cycle.artifact-ref.schema.json` | `ArtifactRefDto` |
| `sddia.cycle.criteria-state` | `1.0.0` | `sddia.cycle.criteria-state.schema.json` | `CriteriaStateDto` |
| `sddia.cycle.validation-verdict` | `1.0.0` | `sddia.cycle.validation-verdict.schema.json` | `ValidationVerdictDto` |
| `sddia.cycle.scope-trim-evidence` | `1.0.0` | `sddia.cycle.scope-trim-evidence.schema.json` | `ScopeTrimEvidenceDto` |
| `sddia.se.objectives` | `2.0.0` | `sddia.se.objectives.schema.json` | `ObjectivesEnvelopeSchema` |
| `sddia.se.plan` | `2.0.0` | `sddia.se.plan.schema.json` | `PlanEnvelopeSchema` |
| `sddia.se.execution` | `2.0.0` | `sddia.se.execution.schema.json` | `ExecutionEnvelopeSchema` |
| `sddia.se.validacion` | `2.0.0` | `sddia.se.validacion.schema.json` | `ValidacionEnvelopeSchema` |
| `sddia.process.heartbeat` | `1.0.0` | `sddia.process.heartbeat.schema.json` | `ProcessHeartbeatDto` |
| `sddia.process.fractured` | `1.1.0` | `sddia.process.fractured.schema.json` | `ProcessFracturedDto` |
| `sddia.process.loop-fingerprint` | `1.0.0` | `sddia.process.loop-fingerprint.schema.json` | `LoopFingerprintDto` |
| `sddia.process.execution-telemetry` | `1.0.0` | `sddia.process.execution-telemetry.schema.json` | `ProcessExecutionTelemetryDto` |
| `sddia.audit.report` | `1.0.0` | `sddia.audit.report.schema.json` | `AuditReportEnvelopeSchema` |

## 4. Plantillas autorizadas (Imprenta)

Solo plantillas bajo `directories.templates` (`SddIA/templates/`) listadas en `authorized_templates`:

- `imprenta-artifact` → `SddIA/templates/imprenta-artifact/`

## 5. Prohibiciones (D-C9)

- Imprenta **no** emite ni edita código fuente de aplicación (`.rs`, `.ts`, `.cs`, `.py`, …).
- LLM emite JSON tipado; nunca YAML/Markdown estructurado a disco.
- Prohibido reescribir el mapa topológico `contracts`.
- Schemas `sddia.cycle.*` son agnósticos: cero literales de dominio SE (paths documentales, Git/SHA).

## 6. Gate

```text
SddIA/target/debug/sddia-qa verify-contracts-parity [--json]
```
