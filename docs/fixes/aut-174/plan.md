---
feature_name: aut-174
created: "2026-12-14"
process: bug-fix
purpose: Blueprint AUT-174 workspace-init guards
phases:
  - id: t1-workspace-guards
    status: done
  - id: t2-aut174-tests-seal
    status: done
branch_name: fix/aut-174
persist_ref: docs/fixes/aut-174
tracker_ref: AUT-174
execution_id: "ac7b3088-12e8-4580-acc6-d8f003a39090"
agent: dedalo
phase: diseno-fix
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Plan — AUT-174

## Fases

```yaml
phases:
  - id: t1-workspace-guards
    name: "Guards local_branch_exists + resume/delete"
    status: done
    intent: Fail-closed branch_list; prefijos * y +; may_force_delete y rollback resume-aware.
    delegates_to: ["agent:tekton"]
  - id: t2-aut174-tests-seal
    name: "Tests aut174_* + build -p + seal + KA-TOR-01"
    status: done
    intent: TempDir AC-1..AC-3; release execute-process/sddia-qa; witness seal.
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
```