---
feature_name: aut-350
created: "2026-12-27"
process: bug-fix
branch_name: fix/aut-350
persist_ref: docs/fixes/aut-350
pbi_ref: AUT-350
execution_id: "b880ec55-d798-4ad4-8f96-3f2f6ce24457"
---

# Objetivos — aut-350

## Misión

Regresión AUT-331 en SddIA/engine/execute-process/src/engine/pull_request_review.rs (L943-982): ppr_remote_ci_pre_llm_precheck solo exime merge_already_done e is_docs_only_profile(inputs), omitiendo local_qa: true. En push directo pre-PR (sin PR remoto abierto aún), cae a accept_pr_remote_ci::assess_for_accept_merge (L957), emitiendo remote_pr_unresolvable (accept_pr_remote_ci.rs:232). Eximir loca

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
