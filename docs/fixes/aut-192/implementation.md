---

feature_name: aut-192
created: "2026-12-21"
process: bug-fix
branch_name: fix/aut-192
persist_ref: docs/fixes/aut-192
pbi_ref: AUT-192
agent: tekton
execution_id: "6740978f-c39f-409c-a3b2-7d8336a21130"
---
# Implementation — AUT-192

## Resumen

Política compartida de renames Git en `sddia-qa`: un único helper invoca
`git diff --name-status --no-renames --diff-filter=ACMRD` y parsea 2/3 columnas
de forma determinista. `evolution_write` y `gate_evolution` dejan de divergir
ante `Rxxx`/`Cxxx` (new vs old path).

## Archivos tocados

| Path | Cambio |
|------|--------|
| `SddIA/tools/sddia-qa/src/git_diff_paths.rs` | **Nuevo** — `DiffMode`, `parse_name_status*`, `diff_name_status`, `diff_paths_only`, `paths_only`; tests AC-1/2/3 |
| `SddIA/tools/sddia-qa/src/lib.rs` | Registra `pub mod git_diff_paths` (vacunas `--lib`) |
| `SddIA/tools/sddia-qa/src/evolution_write.rs` | `derive_relacionado` + `material_paths_in_range` → helper (sin `--name-only` ad hoc) |
| `SddIA/tools/sddia-qa/src/gate_evolution.rs` | `diff_paths` + `diff_path_pairs_from_spec` → mismo helper |

## Diseño aplicado

### P1 — `--no-renames` sin tocar git config

Todas las lecturas ACMRD de evolution pasan por `diff_name_status`, que fija
`--no-renames` en la línea de comando. No se lee ni escribe `diff.renames`.
Efecto: rename → filas `D` + `A` (ambos paths).

### P2 — Parser compartido (vacuna 3 columnas)

- 2 cols `X\tpath` → un par `(path, status)`
- 3 cols `Rxxx\told\tnew` / `Cxxx\told\tnew` → ambos paths
- Normalización `\\` → `/`
- Proyección `paths_only` / `diff_paths_only` para write

### P3 — Fuera de alcance (respetado)

Sin cambios en otros crates, L-EXCL/L-SELF, ni git config del entorno piloto.

## Criterios

| ID | Estado |
|----|--------|
| AC-1 | Cubierto: flag en helper + test con `-c diff.renames=true` efímero |
| AC-2 | Cubierto: tests parser 2/3 columnas sin repo |
| AC-3 | Cubierto: rename bajo `SddIA/` → sets write/gate iguales; alta+verdict `EVOL_OK`, 0 `EVOL_MATERIAL_UNREGISTERED` |
| AC-4 | Cubierto: `run_check` → `cargo test -p sddia-qa --lib` 126 ok |
