---
feature_name: aut-216-accept-pr-event-json-root-leak
created: "2026-12-10"
process: bug-fix
phase: execution
branch_name: fix/aut-216-accept-pr-event-json-root-leak
persist_ref: docs/fixes/aut-216-accept-pr-event-json-root-leak
document_id: PBI-CORE-ACCEPT-PR-EVENT-JSON-ROOT-LEAK
tracker_ref: AUT-216
execution_id: "6dd076e5-579b-4cda-bc81-4c9a45bc1f42"
agent: tekton
verdict: executed
oracle_relay: ok
---

# Execution — AUT-216

## Materializado

| Superficie | Estado |
|------------|--------|
| `route_domain_core.rs` | L1–L5 (helpers, stamp/merge/error dual-mode, batch gate, vacunas `aut216_*`) |
| `implementation.md` / `execution.md` | cascada documental |
| `accept_pr.rs` / `cumulo.paths.json` / subscriptions | **no mutados** (D5) |

## AC (código + oráculo)

- **AC-1:** gate FS + sin path raíz en stamp/merge/batch/error.
- **AC-2:** atestación en `.SddIA/proofs/` + `EventManagerPort`; FS legacy intacto.
- **AC-3:** `sddia-qa run-cargo-test --json -- -p execute-process --lib aut216` → **4 passed**.

### Sobre literal oráculo `aut216`

```json
{"argv":["test","-p","execute-process","--lib","aut216"],"exit_code":0,"ok":true,"stdout_tail":"\nrunning 4 tests\ntest engine::route_domain_core::blocking_tests::aut216_t_batch_1_resolve_path_none_when_pending_empty ... ok\ntest engine::route_domain_core::blocking_tests::aut216_t_fs_1_legacy_pending_still_writes_under_pending ... ok\ntest engine::route_domain_core::blocking_tests::aut216_t_merge_1_port_mode_merges_from_proofs ... ok\ntest engine::route_domain_core::blocking_tests::aut216_t_root_1_stamp_port_mode_no_repo_root_json ... ok\n\ntest result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1158 filtered out; finished in 0.00s\n\n"}
```

## KA-TOR-01

```json
{"binary_count":41,"crate_count":41,"missing_count":0,"stale_count":0,"success":true}
```

## Veredicto

**executed** — código, docs y oráculo Cerbero materializados; listo para resume `bug-fix`.