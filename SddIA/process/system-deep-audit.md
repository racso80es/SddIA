---
context:
- quality-assurance
- tool:sddia-audit-kit#persist
contract: process-contract v1.5.0
hash_signature: "sha256:5df150cfe330b4817502a277d83b865147c815e0cd88f7739c775840b27997c9"
inputs:
- stop_after: id de fase para parada (opcional)
- resume: boolean reanudación
- execution_id: UUID v4 de ejecución
- profile: enum red-team-security|constitutional-drift|pruning-man30|lab-meta-telemetry
- audit_report_payload: Payload para persist (fase 3)
- narrative_md: Markdown para persist
input_semantics:
  profile:
    kind: enum
    values:
    - red-team-security
    - constitutional-drift
    - pruning-man30
    - lab-meta-telemetry
name: system-deep-audit
outputs:
- audit_report_paths: Rutas bajo .SddIA/audits/
- execution_status: estado del orquestador
phase_invocations:
- invocations:
  - capsule: tool:sddia-audit-kit
    on_error: abort
    stdin_spec:
      meta:
        entityId: sddia-audit-kit
        entityKind: tool
        schemaVersion: '2.0'
      request:
        as_of:
          from_process_state: as_of_utc
        op: snapshot
        scope_paths: []
        window_days: 7
  phase_name: Deterministic snapshot
- invocations:
  - capsule: tool:sddia-audit-kit
    on_error: abort
    stdin_spec:
      meta:
        entityId: sddia-audit-kit
        entityKind: tool
        schemaVersion: '2.0'
      request:
        as_of:
          from_process_state: as_of_utc
        execution_id:
          from_process_input: execution_id
        narrative_md:
          from_process_input: narrative_md
          or_workspace_file: narrative.md
        op: persist
        payload:
          from_process_input: audit_report_payload
          or_workspace_file: audit_report_payload.json
        producer:
          agent: system-deep-audit
          execution_id:
            from_process_input: execution_id
  phase_name: Persist report
phases:
- delegates_to:
  - tool:sddia-audit-kit
  id: snapshot
  intent: 'Fase 1: evidencia Canal 1 vía tool:sddia-audit-kit snapshot.'
  name: Deterministic snapshot
- delegates_to:
  - agent:argos
  id: cognitive_audit
  intent: 'Fase 2: agente read_only; escribe audit_report_payload.json y narrative.md en la raíz del workspace de ejecución.'
  name: Cognitive audit
  read_only: true
- delegates_to:
  - tool:sddia-audit-kit
  id: persist
  intent: 'Fase 3: par audit-report bajo .SddIA/audits/.'
  name: Persist report
uuid: 4d88b7f5-b307-4d9c-b368-be3202eb7d99
version: 1.0.0
workspace_template: .SddIA/workspaces/{process_name}/{execution_id}/
---

# system-deep-audit

## Propósito

Auditoría profunda en tres fases (snapshot, cognitiva read_only, persist) sobre `tool:sddia-audit-kit` con RBAC Cerbero R2 por operación.

## Operación

Invocación vía `./sddia-run.sh --process system-deep-audit`; fases declarativas en frontmatter (`phase_invocations` para stdin capsule-json-io). Fase 2 `read_only`; Fase 3 exige grant `tool:sddia-audit-kit#persist`.

`state.as_of_utc` se fija en bootstrap; snapshot y persist comparten el mismo `as_of`. Fase 3 encadena artefactos de Fase 2 desde el workspace (`audit_report_payload.json`, `narrative.md`) cuando no hay inputs explícitos.
