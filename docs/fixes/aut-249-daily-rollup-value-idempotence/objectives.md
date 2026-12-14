---
feature_name: aut-249-daily-rollup-value-idempotence
created: "2026-12-14"
process: bug-fix
branch_name: fix/aut-249-daily-rollup-value-idempotence
persist_ref: docs/fixes/aut-249-daily-rollup-value-idempotence
execution_id: "d5198c82-17ae-4a63-9c23-a6fae15c76e3"
---

# Objetivos — aut-249-daily-rollup-value-idempotence

## Misión

AUT-249: telemetry daily rollup idempotence — replace typed deserialize equality in DailyRollupFsOutput::write_session with canonical serde_json::Value compare stripping report.generated_at_utc only; realistic populated fixture tests; live telemetry-session-close 2026-12-13 x2 preserves sha256 and generated_at_utc.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
