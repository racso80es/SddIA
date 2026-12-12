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
verdict: ok
phases_closed:
  - H1
  - H2
  - H3
---

# Execution — AUT-228

## Invocaciones

1. `SDDIA_ALLOW_STALE_RUNTIME=0 SDDIA_AGENT_RELAY_IDE=1 ./sddia-run.sh --process bug-fix --foreground --inputs-file /tmp/aut228_bugfix.json` — `execution_id` `1f766ca1-1802-4ae9-a3e5-7f81bff9645e`, rama `fix/aut-228-hook-common-scan-presented-bus-ac6`.

## Oráculos

| Oráculo | Resultado |
|---------|-----------|
| `bash SddIA/scripts/qa/test-merge-thermo-02-net-prune.sh` (AC-6 + AUT-224 release) | **ok** — `OK test-merge-thermo-02-net-prune`, `exit 0` |
| `bash SddIA/scripts/qa/test-merge-thermo-06-regression.sh` | **ok** — `OK test-merge-thermo-06-regression`, `exit 0` |
| `verify-compiled-capsules --json` (KA-TOR-01) | **ok** — 41/41, `stale_count: 0`, `missing_count: 0`, `success: true` |

## Touchpoints

- `SddIA/scripts/qa/git-hooks/hook_common.sh`
- `docs/fixes/aut-228-hook-common-scan-presented-bus-ac6/`