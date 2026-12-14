---
feature_name: aut-248-daily-rollup-sha256-idempotence
created: "2026-12-14"
process: bug-fix
branch_name: fix/aut-248-daily-rollup-sha256-idempotence
persist_ref: docs/fixes/aut-248-daily-rollup-sha256-idempotence
pbi_ref: AUT-248
execution_id: "f850acce-d858-4094-93cd-f1c70161b2dc"
---

# Objetivos — aut-248-daily-rollup-sha256-idempotence

## Misión

AUT-248: DailyRollupFsOutput::write_session sobrescribe incondicionalmente rollups diarios; preservar fichero (sha256, generated_at_utc) cuando no hay delta lógico salvo report.generated_at_utc.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
