---
feature_name: aut-182-ppr-no-attestation-on-triaje-fail
created: "2026-12-06"
process: bug-fix
phase: execution
branch_name: fix/aut-182-ppr-no-attestation-on-triaje-fail
persist_ref: docs/fixes/aut-182-ppr-no-attestation-on-triaje-fail
document_id: PBI-CORE-PPR-NO-ATTESTATION-ON-TRIAJE-FAIL
tracker_ref: AUT-182
execution_id: "2c2021bf-9cf0-47cd-8533-a54b3f04312c"
agent: tekton
verdict: ok
---

# Execution — AUT-182

## Qué se hizo

Materialización vía MCP `sddia-workspace-server` (`fs_write` / oráculos) de H1–H3 según `plan.md`/`spec.md`. Código de motor ya presente; re-verificación de oráculos en esta corrida Tekton.

Touchpoints:

- `SddIA/engine/execute-process/src/engine/residual_runner.rs`
- `SddIA/engine/execute-process/src/engine/pull_request_review.rs`
- `SddIA/engine/execute-process/src/engine/qa_attestation.rs`
- `docs/fixes/aut-182-ppr-no-attestation-on-triaje-fail/{implementation,execution}.md`

## Oráculos (AUT-166)

Baseline: MCP `git_status` → dirty en los 3 fuentes engine + persist docs (sin commit en esta fase). Ruido de suite: `.SddIA/lab-linear-store.json`, `SddIA/core/eda-coverage.json` (no son del fix).

### run_check (`SddIA/target/release/sddia-qa` run-cargo-test)

| Filtro | Resultado |
|--------|-----------|
| `-p execute-process --lib promote_skips_when_tech_triage_failed` | **ok** 1/1 (T1) |
| `-p execute-process --lib maybe_emit_skips_when_promote_false` | **ok** 1/1 (T2) |
| `-p execute-process --lib try_write_from_ppr_blocks_when_tech_triage_failed` | **ok** 1/1 (T3) |
| `-p execute-process --lib try_write_preserves_prior_attestation` | **ok** 1/1 (T4) |
| `-p execute-process --lib try_write_from_ppr_happy_path_with_clear` | **ok** 1/1 (T5) |
| `-p execute-process --lib qa_attestation` | **ok** 21/21 |
| `-p execute-process --lib promote_` | **ok** 8/8 |
| `-p execute-process --lib` (suite completa) | 1077 passed; **1 failed** (`linear_direct_cycle_e2e::ac7_branch_pr_full_cycle_with_comments` — mismatch Linear `In Progress` vs `Backlog`; **no** atribuible a AUT-182) |

`cargo` crudo: `CERBERO_DENY` / whitelist (esperado).

### KA-TOR-01 (`verify-compiled-capsules --json`)

| Campo | Valor |
|-------|--------|
| `success` | **true** |
| `crate_count` | 41 |
| `binary_count` | 41 |
| `missing_count` | 0 |
| `stale_count` | 0 |

### DA-2

Diff Tekton del fix: solo `execute-process` engine + `docs/fixes/aut-182-…`. **0** mutaciones de genoma / `docs/todos/**` / entidades `.SddIA/` de proceso. **0 violaciones DA-2** en superficies del fix.

## AC mapping

| AC | Evidencia | Estado |
|----|-----------|--------|
| AC-1 | H1 residual + H2 emisor + T1–T3 | **ok** |
| AC-2 | T4 bytes/`head_sha` intactos | **ok** |
| AC-3 | T1–T5 + filtros verdes; KA-TOR limpio; DA-2 0; 1 fail e2e Linear ajeno en `--lib` full | **ok** (alcance AUT-182) |

## Veredicto Tekton

**ok** — H1–H3 materializados; vacunas T1–T5 y suites filtradas verdes; KA-TOR-01 `success: true` / `stale_count: 0` / `binary_count == crate_count`; DA-2 limpio. El único fallo `--lib` full es Linear e2e ajeno (fixture workflow state), no del gate de atestación PPR.
