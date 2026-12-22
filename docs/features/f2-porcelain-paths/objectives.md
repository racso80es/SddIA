---
feature_name: f2-porcelain-paths
created: "2026-12-22"
updated: "2026-12-22"
process: feature
branch_name: feat/f2-porcelain-paths
persist_ref: docs/features/f2-porcelain-paths
pbi_ref: AUT-329
document_id: AUT-329
execution_id: "834d6cf4-dc65-4ae1-995f-8687adbcfd49"
refinement_execution_id: "74848892-5cf9-474a-8ced-d7b77d6560ca"
norm_ref: features-documentation-pattern
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: f2-porcelain-paths-bounded-relative-array
phase: Estabilización de Requisitos
agents: mayeuta
depends_on: []
---

# Objetivos — f2-porcelain-paths

## Misión

Extender el contrato JSON de **`sddia-qa` `repo-baseline-status --json`** para que **`collect_baseline`** exponga **`porcelain_paths`**: array acotado de rutas relativas al repo, sanitizadas DA-2, extraídas del mismo `git status --porcelain` que alimenta `porcelain_count`.

**Por qué:** AUT-255 dejó el subcomando de solo lectura con `porcelain_count` / `worktree_clean` / `stash_top`, pero `collect_baseline` descarta la lista de rutas. Con `porcelain_count > 0` los agentes no pueden enumerar esas rutas desde el contrato y recurren a sondeos `git status`. El hueco sigue observable en `HEAD` `a95e95c0`: el CLI reporta `porcelain_count: 1` y omite `porcelain_paths`.

## Punto objetivo

> **O-F2-PORCELAIN:** `repo-baseline-status --json` emite `porcelain_paths` acotado (vacío si el árbol está limpio; rutas relativas exactas si hay cambios o untracked); el truncado es detectable; se conservan `porcelain_count`, `worktree_clean` y `stash_top`; 0 rutas absolutas de host; cápsulas saneadas sin conteo mágico de binarios.

## Alcance

| Dentro | Fuera |
|--------|-------|
| `porcelain_paths[]` en el contrato JSON de `repo-baseline-status --json` | Mutar Git, stash o disco desde el subcomando |
| Rutas relativas al repo, sanitizadas DA-2 | Reescribir consumidores F2 más allá de entregar el contrato |
| Límite determinista y truncado detectable (`porcelain_truncated` u observable equivalente) | Renombrar o retirar campos AUT-255 |
| Conservar `porcelain_count` (no acotado), `worktree_clean`, `stash_top` y el resto de campos previos | Semillas Kaizen bajo `docs/todos/` |
| JSON de éxito y de fallo de `run` parseables | Reabrir el contrato AUT-255 fuera de esta extensión |
| Tests `--lib` TempDir + `cargo test -p sddia-qa` + invariante de cápsulas | Hardcodes de SHAs, ramas o conteos de binarios en producción |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | Array vacío en árbol limpio | AC-1 |
| **O2** | Rutas relativas exactas y DA-2 en árbol sucio | AC-2 |
| **O3** | Compatibilidad y truncado observable | AC-3 |
| **O4** | Suite `sddia-qa` verde | AC-4 |
| **O5** | Cápsulas saneadas | AC-5 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | Tests unitarios en `sddia-qa` verifican que `collect_baseline` devuelve `porcelain_paths: []` en árbol limpio. |
| **AC-2** | Con cambios o untracked, cada entrada es una ruta relativa exacta y el payload serializado contiene 0 rutas absolutas de host (DA-2). |
| **AC-3** | Los mismos tests conservan `porcelain_count`, `worktree_clean` y `stash_top` del contrato previo; si el array se trunca por el límite determinista, el truncado queda observable. |
| **AC-4** | `cargo test -p sddia-qa` en verde. |
| **AC-5** | `sddia-qa verify-compiled-capsules --json` (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`). |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-329** (Linear; canal `.SddIA/state/tracker-outbound/AUT-329.jsonl`) |
| Semilla | Kaizen refinada (`refine-item` `74848892-…`, verdict `refined`) |
| Custodia | **AUT-255** / `aut-255-repo-baseline-status` — `validacion.md` global APTO |
| Hueco vivo | CLI `repo-baseline-status --json` en `HEAD` `a95e95c0`: `porcelain_count: 1`, `worktree_clean: false`, sin `porcelain_paths`; MCP `git_status` sí lista `?? docs/features/f2-porcelain-paths/` |
| Ancla locked | `baseline_sha` `ef177fb4`; `SddIA/tools/sddia-qa/src/repo_baseline_status.rs` L78 / L90 |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dedalo: `spec.md` / `plan.md` |
| `execution_id` | `834d6cf4-dc65-4ae1-995f-8687adbcfd49` |

## No objetivos

- Mutar Git/stash/disco desde `repo-baseline-status`.
- Reescribir consumidores F2 o el Guardrail de Densidad de Prompt en este corte.
- Alterar la semántica de `porcelain_count` / `worktree_clean` / `stash_top`.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

- `depends_on: []` (semilla).
- Custodia **AUT-255**: subcomando y contrato JSON previos.
- SSOT: `process/feature.md`, `SddIA/tools/sddia-qa/src/repo_baseline_status.rs`.
- Norma `features-documentation-pattern`.
- Clarificaciones canónicas: `clarify.md`.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
