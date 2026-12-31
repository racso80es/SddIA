---
context:
- quality-assurance
- tool:sddia-audit-kit#persist
contract: process-contract v1.5.0
hash_signature: "sha256:7ebc16c38ad5cb5a30232a9dc7e90221d40a73f6393cddc76f13e9d212dfb737"
inputs:
- stop_after: id de fase opcional
- resume: boolean
- execution_id: UUID v4
- axes: array de 4 perfiles sin duplicados (enum cerrado de system-deep-audit)
- audit_report_payload: Payload persist
- narrative_md: Markdown persist
input_semantics:
  axes:
    kind: array
    len: 4
    unique: true
    values:
    - red-team-security
    - constitutional-drift
    - pruning-man30
    - lab-meta-telemetry
name: wave-zero-probe
outputs:
- probe_status: resultado agregado
phase_invocations:
- invocations:
  - capsule: tool:sddia-audit-kit
    on_error: abort
    stdin_json:
      meta:
        entityId: sddia-audit-kit
        entityKind: tool
        schemaVersion: '2.0'
      request:
        as_of: 1970-01-01T00:00:00Z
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
        as_of: 1970-01-01T00:00:00Z
        execution_id:
          from_process_input: execution_id
        narrative_md:
          from_process_input: narrative_md
        op: persist
        payload:
          from_process_input: audit_report_payload
        producer:
          agent: wave-zero-probe
          execution_id:
            from_process_input: execution_id
  phase_name: Persist report
phases:
- delegates_to:
  - tool:sddia-audit-kit
  id: snapshot
  intent: Snapshot determinista.
  name: Deterministic snapshot
- delegates_to:
  - agent:argos
  id: cognitive_audit
  intent: Cognición read_only.
  name: Cognitive audit
  read_only: true
- delegates_to:
  - tool:sddia-audit-kit
  id: persist
  intent: Persistencia del informe.
  name: Persist report
uuid: a67df258-0f6a-47f0-a509-762511d892ee
version: 1.0.0
workspace_template: .SddIA/workspaces/{process_name}/{execution_id}/
---

# wave-zero-probe

## Propósito

Sonda wave-zero con las mismas tres fases que `system-deep-audit`, parametrizada por `axes` (cuatro elementos, permutación del enum de perfiles).

## Operación

Invocación vía `./sddia-run.sh --process wave-zero-probe`; `phase_invocations` alimentan `tool:sddia-audit-kit#snapshot` y `#persist` con meta capsule-json-io v2.
