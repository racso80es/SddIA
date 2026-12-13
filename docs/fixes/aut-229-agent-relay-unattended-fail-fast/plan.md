---
feature_name: aut-229-agent-relay-unattended-fail-fast
created: "2026-12-13"
process: bug-fix
branch_name: fix/aut-229-agent-relay-unattended-fail-fast
persist_ref: docs/fixes/aut-229-agent-relay-unattended-fail-fast
tracker_ref: AUT-229
execution_id: "a9b02752-8ec1-414f-a184-535051e32a73"
phases:
  - id: H1
    name: is_configured_for + relay reporting en invoke_agent_phase
    status: done
  - id: H2
    name: Tests unitarios AUT-229 (agent_runtime + executor)
    status: done
  - id: H3
    name: Release build, sellado KA-TOR-01 execute-process/sddia-qa
    status: done
---

# Plan — AUT-229

Orden: **H1 → H2 → H3**.