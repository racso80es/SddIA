---
feature_name: aut-214-runtime-profile-precedence
created: "2026-12-10"
process: bug-fix
phase: execution
branch_name: fix/aut-214-runtime-profile-precedence
persist_ref: docs/fixes/aut-214-runtime-profile-precedence
document_id: PBI-CORE-RUNTIME-PROFILE-PRECEDENCE
tracker_ref: AUT-214
execution_id: "6c6e23ce-d211-4f92-b74e-7560242fd942"
agent: tekton
verdict: executed
---

# Execution — AUT-214

## Qué se hizo

Materialización L1–L3 según `spec.md` en el árbol de trabajo (rama `fix/aut-214-runtime-profile-precedence`).

Touchpoints:

- `SddIA/sddia-daemon-runtime/src/lib.rs` — `resolve_execute_process_elf` por profiles; T1a–T1c
- `SddIA/engine/execute-process/src/engine/capsule_paths.rs` — `resolve_native_bin_by_profiles` / `primary_native_bin_path`
- `SddIA/engine/execute-process/src/engine/handlers/system_vitality.rs` — `qa_bin` + T2a–T2b
- `SddIA/engine/execute-process/src/engine/phase_capsules.rs` — `resolve_sddia_qa_bin` + T3a–T3b
- `docs/fixes/aut-214-runtime-profile-precedence/{implementation,execution}.md`

## Oráculos (AUT-166)

| Oráculo | Resultado |
|---------|-----------|
| `sddia-qa run-cargo-test --json -- -p sddia-daemon-runtime --lib resolve_execute_process_elf` | **ok** (`exit_code: 0`, `ok: true`) |
| `sddia-qa run-cargo-test --json -- -p execute-process --lib qa_bin_` | **ok** (`exit_code: 0`, `ok: true`) |
| `sddia-qa run-cargo-test --json -- -p execute-process --lib resolve_sddia_qa_bin_` | **ok** (`exit_code: 0`, `ok: true`) |

### Sobre literal oráculo 1

```json
{"argv":["test","-p","sddia-daemon-runtime","--lib","resolve_execute_process_elf"],"exit_code":0,"ok":true,"stdout_tail":"\nrunning 3 tests\ntest tests::resolve_execute_process_elf_prefers_release_over_newer_debug ... ok\ntest tests::resolve_execute_process_elf_falls_back_to_debug ... ok\ntest tests::resolve_execute_process_elf_release_only_or_none ... ok\n\ntest result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 26 filtered out; finished in 0.00s\n\n"}
```

### Sobre literal oráculo 2

```json
{"argv":["test","-p","execute-process","--lib","qa_bin_"],"exit_code":0,"ok":true,"stdout_tail":"\nrunning 4 tests\ntest engine::handlers::system_vitality::tests::qa_bin_falls_back_to_debug ... ok\ntest engine::phase_capsules::resolve_sddia_qa_profile_precedence_tests::resolve_sddia_qa_bin_prefers_release_over_newer_debug ... ok\ntest engine::handlers::system_vitality::tests::qa_bin_prefers_release_over_newer_debug ... ok\ntest engine::phase_capsules::resolve_sddia_qa_profile_precedence_tests::resolve_sddia_qa_bin_fallback_debug_or_err ... ok\n\ntest result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1145 filtered out; finished in 0.01s\n\n"}
```

### Sobre literal oráculo 3

```json
{"argv":["test","-p","execute-process","--lib","resolve_sddia_qa_bin_"],"exit_code":0,"ok":true,"stdout_tail":"\nrunning 2 tests\ntest engine::phase_capsules::resolve_sddia_qa_profile_precedence_tests::resolve_sddia_qa_bin_prefers_release_over_newer_debug ... ok\ntest engine::phase_capsules::resolve_sddia_qa_profile_precedence_tests::resolve_sddia_qa_bin_fallback_debug_or_err ... ok\n\ntest result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1147 filtered out; finished in 0.00s\n\n"}
```

## KA-TOR-01 (post-release + resello)

`verify-compiled-capsules --json` tras `cargo build --release` de crates tocados y `--seal-capsules` (`write_genome: false`, `write_witness: true`, `names`: `execute-process` + dependientes con `elf_drift` por cambio en `sddia-daemon-runtime`):

```json
{"binary_count":41,"crate_count":41,"missing_count":0,"stale_count":0,"success":true}
```

(`SddIA/target/debug/execute-process` ausente en disco tras saneamiento.)

## AC mapping

| AC | Evidencia | Estado |
|----|-----------|--------|
| AC-1 | Código L1 + oráculo T1 (3 tests) | **ok** |
| AC-2 | Código L2 + oráculos T2/T3 | **ok** |
| AC-3 | Vacunas T1–T3 ejecutadas vía `sddia-qa run-cargo-test` | **ok** |

## Veredicto Tekton

**executed** — código, docs y oráculos Cerbero materializados; listo para resume `bug-fix` (mismo `execution_id`).