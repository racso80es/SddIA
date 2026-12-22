---
feature_name: f2-porcelain-paths
created: "2026-12-22"
updated: "2026-12-22"
process: feature
purpose: Materialización Tekton — porcelain_paths[] acotado y DA-2 en repo-baseline-status --json (AUT-329)
items:
  - id: T0
    title: Ola 0 oráculos en rojo
    status: done
  - id: T1
    title: Parser porcelain + collect_baseline + JSON fallo
    status: done
  - id: T2
    title: Vacunas TempDir --lib
    status: done
  - id: T3
    title: Release, cápsulas y CLI canónico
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
status: implemented
---

# Implementation — f2-porcelain-paths (`AUT-329`)

## Resumen

Extensión aditiva de `collect_baseline` y del JSON de éxito/fallo de `run` en `repo_baseline_status.rs`: captura porcelain sin `.trim()` de extremos, parser porcelain v1, `PORCELAIN_PATHS_LIMIT = 64`, claves `porcelain_paths` y `porcelain_truncated`, sanitización DA-2. Vacunas `aut329_*` TempDir `--lib`. `lib.rs` y `main.rs` sin cambio de invocación.

## Cambios

| Path | Cambio |
|------|--------|
| `SddIA/tools/sddia-qa/src/repo_baseline_status.rs` | `git_stdout_preserve`; `parse_porcelain_v1_path(s)`; `bound_porcelain_paths`; `sanitize_relative_da2`; `baseline_failure_value`; claves nuevas en éxito y fallo; vacunas `aut329_*`; asserts aditivos `aut255_*` |
| `docs/features/f2-porcelain-paths/oracle-red.log` | Ola 0: CLI sin `porcelain_paths`, filtro `aut329_` con 0 tests, baseline `git_status` |
| `SddIA/tools/sddia-qa/src/lib.rs` | Sin cambio |
| `SddIA/tools/sddia-qa/src/main.rs` | Sin cambio |

## Contrato materializado

- `porcelain_count` permanece recuento no acotado de líneas porcelain no vacías.
- `worktree_clean` sigue siendo `porcelain_count == 0`.
- `porcelain_paths`: rutas relativas, máximo 64, `[]` en árbol limpio.
- `porcelain_truncated`: `true` ssi el parseo previo al recorte supera 64.
- Rename/copy: se emite `dest`. Paths C-quoted se desescapan. Directorio untracked conserva `/` final.
- JSON de fallo: `porcelain_paths: []`, `porcelain_truncated: false`, `success: false`.
- DA-2: backslash → `/`; path absoluto de host o con prefijo `/` se reduce al basename.

## CLI canónico observado (T3)

`SddIA/target/release/sddia-qa repo-baseline-status --json` emite `porcelain_paths` y `porcelain_truncated`. En esta reanudación: `porcelain_count: 3`, tres rutas relativas coincidentes con `git_status` (`repo_baseline_status.rs`, `docs/audits/AUT-329.md`, `docs/features/f2-porcelain-paths/`), `porcelain_truncated: false`, `worktree_clean: false`, `stash_top` presente, 0 rutas absolutas de host.

## Fuera de alcance (respetado)

Mutaciones Git/stash/disco desde el subcomando; reescritura de consumidores F2; porcelain `-z`; semillas `docs/todos/`; hardcodes de SHA/rama/conteos de binarios.
