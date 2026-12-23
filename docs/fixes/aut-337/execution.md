---
feature_name: aut-337
created: "2026-12-23"
process: bug-fix
branch_name: fix/aut-337
persist_ref: docs/fixes/aut-337
tracker_ref: AUT-337
execution_id: "5e568fb7-e86c-4a50-bf94-bd00a70b5ce8"
agent: tekton
phase: Ejecución
verdict: ok
phases_closed:
  - workspace_init
  - design
  - T0
  - T1
  - T2
  - T3
---

# Execution — AUT-337

## T0 — Ola 0

Rojo capturado en `oracle-red.log` **antes** de mutar producto.
`task_slug` ciego a `pr_branch`/`pbi_ref`; PPR cae a label `feature`; Rama 2 `{pr_branch, pbi_ref}` deja anclas vacías; Rama 2 `{pr_branch, tracker_ref}` sintetiza `feat/aut-337` + `docs/features/aut-337`.
`core::defaults`: 3 passed; `aut337_`: 0 tests.

## T1 — Cascada de slug e hidratación

D1 + D6 + `opaque_tracker_id` en `defaults.rs`. Vacuna post-T1 `aut337_ppr_rama2_pbi_ref_fills_slug_and_fix_branch`: 1 passed.

## T2 — Rama y persist tipados

D2–D5 y D8: copia de `pr_branch`, label efectivo, persist inferido o sintético tipado.

## T3 — Vacunas, rebuild y oráculos

Vacunas `aut337_`: 7 passed. Regresión `core::defaults`: 10 passed (3 previos + 7 `aut337_`).

Rebuild KA-TOR-01: **APTO** (host IDE). `cargo check --lib` sin warnings; `cargo build --release` `-p execute-process -p sddia-qa`; `--seal-capsules` release (2/2); `verify-compiled-capsules` `41/41` `stale_count: 0`. Evidencia: `oracle-green.log`.

Git commits: pendiente de fases `doc_closure` / `delivery_close` del proceso.

## Oráculos

### Baseline git — MCP `git_status`
```text
Ola 0:
?? docs/audits/AUT-337.md
?? docs/fixes/aut-337/

Post-parche:
 M SddIA/engine/execute-process/src/core/defaults.rs
?? docs/audits/AUT-337.md
?? docs/fixes/aut-337/
```

### sddia-qa run-cargo-test — `aut337_ppr_rama2_pbi` (post T1)
```text
1 passed; 0 failed
```

### sddia-qa run-cargo-test — `aut337_`
```text
running 7 tests
test core::defaults::tests::aut337_pbi_ref_path_not_used_as_slug ... ok
test core::defaults::tests::aut337_ppr_rama1_prefilled_anchors_unchanged ... ok
test core::defaults::tests::aut337_ppr_rama2_tracker_ref_does_not_synthesize_feat ... ok
test core::defaults::tests::aut337_ppr_blank_persist_follows_fix_branch ... ok
test core::defaults::tests::aut337_ppr_rama2_pbi_ref_fills_slug_and_fix_branch ... ok
test core::defaults::tests::aut337_ppr_rama2_refactor_prefix_preserved ... ok
test core::defaults::tests::aut337_ppr_rama2_feat_prefix_preserved ... ok
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 1421 filtered out
```

### Regresión `core::defaults`
```text
10 passed; 0 failed; 0 ignored; 0 measured; 1418 filtered out
```

### KA-TOR-01 / rebuild
```text
oracle-green.log — check/test/release/seal/verify 41/41 success
```

## AC

| ID | Estado |
|----|--------|
| AC-1 | APTO — vacuna `aut337_ppr_rama2_pbi_ref_fills_slug_and_fix_branch` |
| AC-2 | APTO — vacunas tracker/refactor/feat; rama conserva prefijo |
| AC-3 | APTO — persist `docs/fixes/` / `docs/refactors/` / `docs/features/` |
| AC-4 | APTO — alias tracker + `aut337_pbi_ref_path_not_used_as_slug` |
| AC-5 | APTO — Rama 1 intacta + regresión `core::defaults` |
| AC-6 | APTO — alcance `defaults.rs` + oráculos; KA-TOR-01 post-sellado verde |

## Veredicto

**ok** — forja D1–D8, vacunas `aut337_`, rebuild y sellado de cápsulas en host autorizado (`oracle-green.log`).
