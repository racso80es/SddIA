---
feature_name: aut-194-ppr-presented-dedupe-no-poison-on-fail
created: "2026-12-07"
process: bug-fix
branch_name: fix/aut-194-ppr-presented-dedupe-no-poison-on-fail
persist_ref: /home/racso/Proyectos/SddIA/docs/fixes/aut-194-ppr-presented-dedupe-no-poison-on-fail
pbi_ref: AUT-194
execution_id: "b756e8dc-0eab-401c-ad08-be0cf4641512"
---

# Objetivos — aut-194-ppr-presented-dedupe-no-poison-on-fail

## Misión

Cuando `pull-request-review` falla o termina bloqueado al ser despachado por `route_domain_core`, `dispatch_subscriber_with_ports` invoca igualmente `release_ppr_dedupe`, que sella la lápida duradera `{hex}.json` (`ppr-presented-dedupe-complete`) bajo `.SddIA/proofs/`. Como resultado, cualquier reintento posterior sobre el mismo par `(branch, head_commit)` —incluido un evento `Local_QA_Requested`

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
