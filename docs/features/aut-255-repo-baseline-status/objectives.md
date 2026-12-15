---
feature_name: aut-255-repo-baseline-status
created: "2026-12-15"
process: feature
branch_name: feat/aut-255-repo-baseline-status
persist_ref: docs/features/aut-255-repo-baseline-status
document_id: PBI-CORE-REPO-BASELINE-STATUS
tracker_ref: AUT-255
execution_id: "ab86076d-4b32-47af-8a8c-b6d6ea0f7339"
---

# Objetivos — aut-255-repo-baseline-status

## Misión

Incorporar el subcomando determinista de solo lectura `repo-baseline-status` `--json` en `sddia-qa` para consultar la línea base Git del repositorio (rama activa, `HEAD`, paridad `HEAD` == main == origin/main, conteo y estado `git status --porcelain`, estado ignorado de `.vscode/` y cabecera de `stash@{0}`) en un único contrato JSON `DOMAIN_BLIND`. Sustituye los `[BYPASS_PROVISIONAL_IDE]` de la familia F2 (`PEGAMENTO_COGNITIVO`).

## Alcance

- Añadir `SddIA/tools/sddia-qa/src/repo_baseline_status.rs` y registrarlo en `SddIA/tools/sddia-qa/src/main.rs` (`usage()` L43–L81 y `match cmd` L213–L322).
- Contrato JSON: `branch`, `head_short`, `head_full`, `head_eq_main_eq_origin`, `porcelain_count`, `worktree_clean`, `vscode_present`, `vscode_ignored`, `stash_top` (`ref`/`short_sha`/`subject` o `null`), `success`.
- Solo lectura (0 mutaciones Git/stash/disco); 0 rutas absolutas de host en JSON (DA-2); sin hardcodes de conteos/SHAs/ramas en producción.
- Tests `--lib` con `TempDir` y repo Git sintético (limpio, dirty, `.vscode/` ignorado, stash presente/ausente).
- Ancla locked: `SddIA/core/cumulo.paths.json` SHA `48602be3`. `depends_on: []`.

## Criterios de aceptación

1. `SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> repo-baseline-status --json` devuelve JSON determinista con todos los campos y 0 rutas absolutas (DA-2).
2. Detecta worktree limpio vs sucio, `.vscode/` presente/ignorado, paridad `HEAD` == main == origin/main y `stash@{0}` presente o ausente.
3. Tests unitarios `--lib` en `TempDir` verifican los escenarios anteriores.
4. Diseño `DOMAIN_BLIND` (agnóstico de cliente e IDE).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager` (operaciones de proceso/ecosistema).
- Documentación bajo `features-documentation-pattern` (`clarify.md` / `objectives.md`).
- Jerarquía: Acción → Agente → Skill → Tools.
- Persistencia piloto solo vía MCP `sddia-workspace-server` (aduana 1×N).
