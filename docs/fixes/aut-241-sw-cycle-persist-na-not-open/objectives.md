---
feature_name: aut-241-sw-cycle-persist-na-not-open
created: "2026-12-13"
process: bug-fix
branch_name: fix/aut-241-sw-cycle-persist-na-not-open
persist_ref: docs/fixes/aut-241-sw-cycle-persist-na-not-open
tracker_ref: AUT-241
document_id: PBI-FIX-SW-CYCLE-PERSIST-NA-NOT-OPEN
execution_id: "2e712f81-5c99-4a17-b164-38f3dde8b908"
scope_refine_sealed_at: "2026-12-13T14:05:00Z"
scope_cut_laudado: true
scope_reduction_note: "fix S sin plan obligatorio; DOC_PLAN N/A en validacion"
---

# Objetivos — aut-241-sw-cycle-persist-na-not-open

## Misión

parental_close_gate deniega DCC con parent_acs_open=DOC_PLAN cuando validacion.md marca DOC_PLAN como N/A. Causa: CheckResult::parse("N/A") -> Other y is_closed/check_open_acs/all_apto no tratan NotApplicable. Fix: NotApplicable, N/A cerrado, oráculos sw-cycle-persist --lib y execute-process --lib parental_close_gate.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
