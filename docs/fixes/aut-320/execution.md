---
feature_name: aut-320
created: "2026-12-21"
process: bug-fix
phase: execution
branch_name: fix/aut-320
persist_ref: docs/fixes/aut-320
pbi_ref: AUT-320
tracker_ref: AUT-320
agent: tekton
status: executed
verdict: ok
execution_id: "699500d4-1271-4a58-82ba-38aec7885992"
---

# Execution — AUT-320

## Baseline git (MCP `git_status` → git-manager)

Pre-parche:
```
?? docs/audits/AUT-320.md
?? docs/fixes/aut-320/
```

Post-parche:
```
 M SddIA/infrastructure/adapters/redb_event_adapter/src/lib.rs
?? docs/audits/AUT-320.md
?? docs/fixes/aut-320/
```

## Ola 0

- Evidencia: `docs/fixes/aut-320/oracle-red.log`
- Hallazgo: `maintain` no-op con `compacted: Some(false)` sin llamar a `Database::compact`.

## Oráculos

### Unit — crate adaptador

- executable: `SddIA/target/release/sddia-qa`
- arguments: `run-cargo-test -- -p sddia-infrastructure-redb-event --lib`
- exit: **0**
- resultado:
```
running 6 tests
test tests::aut291_subscribe_suite_redb_ephemeral ... ok
test tests::aut320_maintain_invokes_compact_and_reports_engine_bool ... ok
test tests::aut220_open_idempotent_reopen_and_read_no_extra_writes ... ok
test tests::contract_suite_on_redb_tempdir ... ok
test tests::aut221_drops_legacy_tables_and_counts_removed ... ok
test tests::aut320_one_shot_sanitize_still_compacts ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s
```

### Watcher hygiene (no-regresión invocador)

- executable: `SddIA/target/release/sddia-qa`
- arguments: `run-cargo-test -- -p event-watcher --lib hygiene`
- exit: **0**
- resultado:
```
running 4 tests
test hygiene::tests::backoff_exponential_and_reset ... ok
test hygiene::tests::lock_message_classified ... ok
test hygiene::tests::maintain_called_after_purge_threshold_in_order ... ok
test hygiene::tests::maintain_not_called_under_purge_threshold_without_interval ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

## AC

| ID | Estado |
|----|--------|
| AC-1 | ok — `compact_exclusive` → `Database::compact` |
| AC-2 | ok — `compacted: Some(did)` |
| AC-3 | ok — suite efímera `contract_suite_on_redb_tempdir` verde |
| AC-4 | ok — `aut320_one_shot_sanitize_still_compacts` |
| AC-5 | ok — sin cambio de trait/firma |
| AC-6 | ok — `hygiene.rs` intacto; 0 `docs/todos/` |

## Veredicto

**ok** — oráculos MCP ejecutados con exit 0; parche materializado en `persist_ref` `docs/fixes/aut-320`.
