---
feature_name: aut-266-verify-tools-index-prune
created: "2026-12-15"
process: bug-fix
phase: Ejecución
branch_name: fix/aut-266-verify-tools-index-prune
persist_ref: docs/fixes/aut-266-verify-tools-index-prune
tracker_ref: AUT-266
document_id: PBI-FIX-VERIFY-TOOLS-INDEX-PRUNE
execution_id: "55553109-cb4a-47aa-b365-341d2d35ad12"
agent: tekton
status: implemented
---

# Implementation — AUT-266 poda `audit_legacy_tools_dirs`

## Cambio

En `SddIA/tools/sddia-qa/src/verify_tools_index.rs`:

1. Constante `PRUNE_DIR_STEMS` = `target`, `.git`, `node_modules`.
2. Predicado `should_prune_walk_dir(path)`:
   - true si basename ∈ `PRUNE_DIR_STEMS`;
   - true si basename == `workspaces` **y** padre == `.SddIA`;
   - false en resto (p. ej. `workspaces` suelto, `.SddIA` completo).
3. En `walk`: tras auditar hijos `Tools` de `.SddIA`, `continue` si `should_prune_walk_dir` — no recursar.

Detección legítima de `.SddIA/Tools` (raíz y subárboles no podados) intacta: el finding se emite al visitar `.SddIA` leyendo hijos, antes de la poda de `workspaces`.

## Vacunas TempDir (`aut266_*`)

| Test | Expectativa |
|------|-------------|
| `aut266_should_prune_walk_dir_stems_and_workspaces` | predicado puro |
| `aut266_prunes_target_git_node_modules` | sin `fractal_legacy` bajo árboles podados |
| `aut266_prunes_sddia_workspaces` | sin finding bajo `.SddIA/workspaces` |
| `aut266_detects_legacy_tools_intact` | findings en raíz + `apps/foo`; `workspaces` fuera de `.SddIA` no se poda |

0 literales de store/ruta real del piloto en `#[cfg(test)]`. AUT-257 conservados.

## Fuera de alcance (sin laudo)

No se podaron `dist` / `.venv` / otros stems.
