---
feature_name: aut-255-repo-baseline-status
created: "2026-12-15"
process: feature
purpose: Estabilizar contrato JSON de solo lectura repo-baseline-status en sddia-qa (sustituye BYPASS_PROVISIONAL_IDE F2)
branch_name: feat/aut-255-repo-baseline-status
persist_ref: docs/features/aut-255-repo-baseline-status
document_id: PBI-CORE-REPO-BASELINE-STATUS
tracker_ref: AUT-255
execution_id: "ab86076d-4b32-47af-8a8c-b6d6ea0f7339"
agent: mayeuta
---

# Clarificación — AUT-255

## Fricción

- Familia F2 (`PEGAMENTO_COGNITIVO`) usa `[BYPASS_PROVISIONAL_IDE]` (~20–25 % de bypasses Ciclo 2026-12-G, Guardrail de Densidad de Prompt) para consultar línea base Git del repo.
- Falta un subcomando determinista de solo lectura en `sddia-qa` que unifique rama, `HEAD`, paridad `main`/`origin/main`, porcelain, `.vscode/` e `stash@{0}` en un contrato JSON `DOMAIN_BLIND`.

## Decisiones estabilizadas

| ID | Laudo |
|----|-------|
| L-CMD | Subcomando canónico: `repo-baseline-status --json` en `sddia-qa`. Invocación APTO: `SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> repo-baseline-status --json`. |
| L-MOD | Módulo nuevo `SddIA/tools/sddia-qa/src/repo_baseline_status.rs`; registro en `main.rs` (`usage()` L43–L81 y `match cmd` L213–L322). |
| L-JSON | Contrato JSON fijo: `branch`, `head_short`, `head_full`, `head_eq_main_eq_origin` (bool), `porcelain_count`, `worktree_clean` (bool), `vscode_present` (bool), `vscode_ignored` (bool), `stash_top` (`ref`/`short_sha`/`subject` o `null`), `success` (bool). |
| L-RO | Estrictamente solo lectura: 0 mutaciones Git/stash/disco. |
| L-DA2 | 0 rutas absolutas de host en la salida JSON (DA-2). |
| L-BLIND | Diseño `DOMAIN_BLIND`: agnóstico de cliente e IDE; no hardcodear recuentos de binarios ni ramas/SHAs concretos en producción. |
| L-PARITY | `head_eq_main_eq_origin == true` solo si `HEAD` == `main` == `origin/main` (refs resolubles); si falta alguna ref → `false`. |
| L-WT | `worktree_clean` ↔ `porcelain_count == 0` según `git status --porcelain`. |
| L-VS | `vscode_present` / `vscode_ignored` reflejan existencia e ignorado de `.vscode/` (sin acoplar a un IDE concreto). |
| L-STASH | `stash_top`: objeto con cabecera de `stash@{0}` si existe; si no hay stash → `null`. |
| L-TEST | Tests unitarios `--lib` en `TempDir` con repo Git sintético: limpio, untracked/modificado, `.vscode/` ignorado, presencia/ausencia de `stash@{0}`. |
| L-DEP | `depends_on: []`. |
| L-ANCHOR | Evidencia de anclaje locked: `SddIA/core/cumulo.paths.json`, SHA `48602be3`. |

## Fuera de alcance

- Mutaciones Git (checkout, commit, stash push/pop, clean).
- Sustitución completa del Guardrail de Densidad de Prompt fuera de la familia F2/`BYPASS_PROVISIONAL_IDE`.
- Hardcodes de SHAs/ramas/conteos en binario de producción.
- Semillas Kaizen bajo `docs/todos/` (jurisdicción Cumulo / `Kaizen_Alert_Required`).

## AC (resumen)

| ID | Criterio |
|----|----------|
| CA-1 | `SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> repo-baseline-status --json` → JSON determinista con todos los campos del contrato y 0 rutas absolutas (DA-2). |
| CA-2 | Detecta worktree limpio vs sucio, presencia/ignorado de `.vscode/`, paridad `HEAD` == main == origin/main y `stash@{0}` presente o ausente. |
| CA-3 | Tests `--lib` en `TempDir` (repo sintético) cubren limpio, untracked/modificado, `.vscode/` ignorado y stash presente/ausente. |
| CA-4 | Diseño `DOMAIN_BLIND` (agnóstico de cliente e IDE). |

## Evidencia locked (sin erosión)

`SddIA/core/cumulo.paths.json` · `SddIA/tools/sddia-qa/src/main.rs` · `SddIA/tools/sddia-qa/src/repo_baseline_status.rs` · L43 · L81 · L213 · L322 · `48602be3` · `DOMAIN_BLIND` · `HEAD` · `PEGAMENTO_COGNITIVO` · `TempDir` · campos del contrato JSON · `repo-baseline-status` · `sddia-qa`
