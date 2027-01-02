---
feature_name: aut-383
created: "2027-01-02"
process: bug-fix
branch_name: fix/aut-383
persist_ref: docs/fixes/aut-383
pbi_ref: AUT-383
execution_id: "31979b96-f645-4443-bf33-7645b52b119f"
---

# Objetivos — aut-383

## Misión

PPR --foreground: handoff_accept_pr (pull_request_review.rs L661-L749) corre antes de normalizar verdict y escribir qa-attestation/1.0 (residual_runner.rs L1637-L1677); handoff salta con verdict_not_aprobado.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.

## Criterios (v2)

| id | nombre | estado |
|----|--------|--------|
| AC-1 | Normalizar verdict y emitir qa-attestation/1.0 (try_write_from_ppr) antes del despacho ppr-handoff-accept-pr en PPR --foreground. | open |
| AC-2 | Mantener fail-closed ante veredicto bloqueado/rechazado/no aprobado o fallo validate_apto_coherence / ppr_v2_approval (verdict rechazado, accept_pr_handoff_stat | open |
| AC-3 | Cero eventos extra en events.redb (Telemetria v1.1.0). | open |
| AC-4 | Tests de regresión en execute-process/tests (camino feliz orden + handoff; camino fail-closed). | open |
| AC-5 | P7 Cero Engorde: 0 cambios sddia-core/, sddia-io/, handlers nuevos, match process_name, Cargo.toml deps; LOC execute-process/src+Cargo.toml <= 109000. | open |
