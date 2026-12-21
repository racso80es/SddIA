---
feature_name: aut-316
created: "2026-12-21"
process: bug-fix
phase: execution
branch_name: fix/aut-316
persist_ref: docs/fixes/aut-316
pbi_ref: AUT-316
tracker_ref: AUT-316
execution_id: "f8ec2d27-141d-4eb0-b896-bf1f2cc2d1e3"
agent: tekton
verdict: ok
status: forge-complete
phases_closed:
  - id: ola0-oracle-red
    status: done
  - id: f1-forge-pbi-fixture
    status: done
  - id: f2-forge-hu-fixture
    status: done
  - id: ola1-oracle-green
    status: done
---

# Execution — AUT-316

## Invocaciones

1. Relevo Tekton (kalma2-agent-runtime-cursor) — `execution_id` `f8ec2d27-141d-4eb0-b896-bf1f2cc2d1e3`, rama objetivo `fix/aut-316`.
2. Oráculos vía MCP `sddia-workspace-server`: `git_status` + `run_check` (`executable: SddIA/target/release/sddia-qa`).

## Baseline git (`git_status` → git-manager)

Pre-parche:
```text
?? docs/audits/AUT-316.md
?? docs/fixes/aut-316/
```

Post-parche:
```text
 M SddIA/engine/execute-process/src/engine/handlers/forge_hu.rs
 M SddIA/engine/execute-process/src/engine/handlers/forge_pbi/mod.rs
?? docs/audits/AUT-316.md
?? docs/fixes/aut-316/
```

## Oráculos tests (`sddia-qa run-cargo-test -- -p execute-process --lib <filtro>`)

| Oráculo | Resultado |
|---------|-----------|
| Ola 0 — sexteto (6 filtros) | **failed** — `LINEAR_PROJECT_ID_REQUIRED` / panic `tracker_ref` / `out.success` (`oracle-red.log`) |
| Ola 1 — `ac_0b_creates_tracker_ref_with_parent` | **ok** |
| Ola 1 — `aut50_ca2_historia_ref_issue_used_as_parent` | **ok** |
| Ola 1 — `lock_after_create_returns_ids_and_retry_same_issue` | **ok** |
| Ola 1 — `retry_without_ledger_reuses_child_by_forge_key` | **ok** |
| Ola 1 — `ac3c_dry_run_false_preserves_normal_create` | **ok** |
| Ola 1 — `aut50_ca5_forge_hu_returns_tracker_ref` | **ok** |
| Regresión `handlers::forge_pbi::tests` | **ok** — 18 passed; 0 failed |
| Regresión `handlers::forge_hu::tests` | **ok** — 1 passed; 0 failed |

## AC checklist

| ID | Estado |
|----|--------|
| AC-1 sexteto verde | ok |
| AC-2 `tracker.project_id` en helpers | ok (`lab-project-uuid`) |
| AC-3 solo `#[cfg(test)]` / sin ignore | ok |
| AC-4 aduana AUT-294 intacta | ok (diff adaptador vacío) |
| AC-5 vecinos módulo | ok (18+1) |

## Veredicto

**ok** — F1/F2 materializados; Ola 0/1 y `git_status` ejecutados; sin marcadores `NO EJECUTADO` / `Shell Rejected`.
