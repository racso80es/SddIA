---
feature_name: aut-235-workspace-init-objectives-relative-persist
created: "2026-12-13"
process: bug-fix
phase: execution
branch_name: fix/aut-235-workspace-init-objectives-relative-persist
persist_ref: docs/fixes/aut-235-workspace-init-objectives-relative-persist
tracker_ref: AUT-235
execution_id: "19ee795b-a5d3-4add-a3ab-d396dd16d5be"
agent: tekton
status: implemented
---

# Implementation — AUT-235: `persist_ref` relativo tras `anchor_persist`

## Resumen

`workspace_init::run` separa el ancla FS (PathBuf absoluto bajo `project_root`, gate `PROJECT_SCOPE_ESCAPE` intacto) del literal documental `persist_ref` (siempre relativo a `project_root` con bind, o normalizado vía `diff_seal::normalize_persist_ref_relative` sin bind). Frontmatter de `objectives.md` y `out.persist_ref` dejan de serializar paths de host.

## Superficies tocadas

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/workspace_init.rs` | Relativización post-`anchor_persist`; materialización FS vía `persist_abs_opt` / residual absoluto; vacunas `aut235_*` |
| `project_binding.rs` / `diff_seal.rs` | Sin mutación de contrato; solo consumo de `anchor_persist` + `normalize_persist_ref_relative` |

## Decisiones de forja

- **D1:** `persist_logical` → bind: `(rel, Some(abs))`; sin bind: `(normalize(repo), None)`.
- **D2:** `persist_scope = persist_ref` (relativo); dirty-gate sin cambio semántico.
- **D3:** Escritura `objectives.md`: abs bajo `project_root` si hubo bind (cliente fuera de Core); brazo `PersistRef` + `RepoArtifactFs` cuando el lógico es relativo canónico sin abs.
- **D4:** Vacunas `aut235_persist_ref_relative_{with,without}_binding` + `aut235_persist_ref_absolute_input_relativized_with_binding`.

## Vacunas

| ID | Estímulo | Expectativa |
|----|----------|-------------|
| T-BOUND-1 | `project_slug` + layout cliente | `out.persist_ref` + frontmatter = relativo; sin prefijo host |
| T-UNBOUND-1 | sin bind | relativo; regresión |
| T-ABS-IN-1 | input absoluto bajo `project_root` + bind | salida documental relativa |
