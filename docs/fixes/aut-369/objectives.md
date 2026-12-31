---
feature_name: aut-369
created: "2026-12-31"
process: bug-fix
branch_name: fix/aut-369
persist_ref: docs/fixes/aut-369
pbi_ref: AUT-369
execution_id: "412efc4a-03d6-406d-9f6f-be935341988f"
---

# Objetivos — aut-369

## Misión

Endurecer Piso 2 en sw-cycle-persist y escritura atómica de RepoArtifactFs según hallazgos WZ-E1-03, WZ-E1-04, WZ-E2-01, WZ-E2-02, WZ-E2-03 y WZ-E2-05 del acta 9c8b5eb8 (AUT-369 / PBI-4a): NoApto.is_closed()==false, soporte NO_APLICABLE/NO-APLICABLE en CheckResult::parse, patch_state/seal sin mutar .md y verify_narrative_hash fail-closed, check_open_acs fail-closed en V2Strict verificando par comp

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
