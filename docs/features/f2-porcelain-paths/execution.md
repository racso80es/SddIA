---
feature_name: f2-porcelain-paths
created: "2026-12-22"
updated: "2026-12-22"
process: feature
items_applied:
  - id: T0
    status: done
  - id: T1
    status: done
  - id: T2
    status: done
  - id: T3
    status: done
branch_name: feat/f2-porcelain-paths
persist_ref: docs/features/f2-porcelain-paths
pbi_ref: AUT-329
document_id: AUT-329
tracker_ref: AUT-329
execution_id: "834d6cf4-dc65-4ae1-995f-8687adbcfd49"
norm_ref: features-documentation-pattern
agent: tekton
phase: Ejecución
verdict: ok
status: implemented
phases_closed:
  - ola0_red_oracles_porcelain_paths
  - parser_collect_baseline_json
  - tempdir_lib_vaccines
  - release_gates_doc_close
---

# Ejecución — AUT-329

| Fase | Estado |
|------|--------|
| ola0_red_oracles_porcelain_paths | done |
| parser_collect_baseline_json | done |
| tempdir_lib_vaccines | done |
| release_gates_doc_close | done |

## Baseline hermético (Ola 0)

Evidencia MCP `git_status` → `skill:git-manager` **antes** de genoma productivo (captura en `oracle-red.log`):

```text
?? docs/audits/AUT-329.md
?? docs/features/f2-porcelain-paths/
```

Porcelain real del árbol, sin maquillar.

Reanudación de esta fase, `git_status` vivo:

```text
 M SddIA/tools/sddia-qa/src/repo_baseline_status.rs
?? docs/audits/AUT-329.md
?? docs/features/f2-porcelain-paths/
```

La evidencia Git gobernada de esta sesión es MCP `git_status`. Los commits de proceso vía `skill:git-manager` quedan a cargo del handler nativo PPR; esta aduana MCP no expone mutación Git.

## Oráculos (reanudación Tekton)

| Oráculo | Resultado |
|---------|-----------|
| Ola 0 CLI release `repo-baseline-status --json` | `porcelain_count: 2`, sin `porcelain_paths` / `porcelain_truncated` (`oracle-red.log`) |
| Ola 0 `run-cargo-test --json -- -p sddia-qa --lib aut329_` | `running 0 tests`; 135 filtered out (`oracle-red.log`) |
| Post T2 `--lib aut329_` | 11 passed; 0 failed |
| Post T2 `--lib aut255_` | 7 passed; 0 failed (incluye `aut329_compat_*` por filtro de nombre) |
| `--lib` crate | 146 passed; 0 failed |
| AC-4 `run-cargo-test --json -- -p sddia-qa` | exit 0, `ok: true`; unittests `src/main.rs` 63 passed; 0 failed; doc-tests 0 |
| CLI canónico release `repo-baseline-status --json` | `porcelain_count: 3`; `porcelain_paths`: `SddIA/tools/sddia-qa/src/repo_baseline_status.rs`, `docs/audits/AUT-329.md`, `docs/features/f2-porcelain-paths/`; `porcelain_truncated: false`; `worktree_clean: false`; `stash_top` presente; 0 rutas absolutas de host |
| AC-5 `verify-compiled-capsules --json` | `binary_count: 41`, `crate_count: 41`, `stale_count: 0`, `missing_count: 0`, `success: true` |

En esta reanudación el binario release ya emite el contrato nuevo y las cápsulas están frescas; AC-5 se mide por invariante (`binary_count == crate_count`).

## AC

| AC | Estado |
|----|--------|
| AC-1 | done — `aut329_clean_emits_empty_porcelain_paths` y assert aditivo en `aut255_clean_worktree_reports_clean` |
| AC-2 | done — untracked/modified/quoted/DA-2 en `--lib`; CLI canónico lista las tres rutas relativas del árbol vivo |
| AC-3 | done — compat AUT-255, límite 64, truncado 65, `stash_top` |
| AC-4 | done — `run-cargo-test -p sddia-qa` verde |
| AC-5 | done — `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |

## Handoff Argos

Mapa AC-n arriba. Validación (`validacion.md`) corresponde a la fase siguiente.
