---
feature_name: aut-228-hook-common-scan-presented-bus-ac6
created: "2026-12-12"
process: bug-fix
phase: execution
branch_name: fix/aut-228-hook-common-scan-presented-bus-ac6
persist_ref: docs/fixes/aut-228-hook-common-scan-presented-bus-ac6
tracker_ref: AUT-228
execution_id: "1f766ca1-1802-4ae9-a3e5-7f81bff9645e"
agent: tekton
---

# Implementation — AUT-228

## H1 — `hook_common.sh`

- `_scan_filesystem_presented_for_branch`: recorre `$REPO/.events/pending/*.json` y coincide `event_type: PullRequest_Presented` + `branch` (o `payload.branch`).
- `scan_presented_for_branch`: si `SDDIA_EVENT_STORE=filesystem`, usa el bus local primero; si no hay hit, conserva fallback `gh` (`OPEN`/`MERGED`) para runtime productivo.