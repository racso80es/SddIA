---
feature_name: aut-192
created: "2026-12-21"
process: bug-fix
branch_name: fix/aut-192
persist_ref: docs/fixes/aut-192
pbi_ref: AUT-192
tracker_ref: AUT-192
execution_id: "eb1874e6-531d-4044-8410-6f8edd9e1bd4"
effort_est: S
priority: high
---

# Spec — AUT-192: renames Git alineados en sddia-qa

## Problema

En `sddia-qa`, el material genómico se deriva con dos lecturas de `git diff` incompatibles ante renames (`Rxxx`) / copies (`Cxxx`):

| Call site | Archivo | Flags actuales | Path capturado ante rename |
|-----------|---------|----------------|----------------------------|
| `derive_relacionado` | `evolution_write.rs` | `--name-only --diff-filter=ACMRD` | solo `<new_path>` |
| `material_paths_in_range` | `evolution_write.rs` | idem | solo `<new_path>` |
| `diff_paths` | `gate_evolution.rs` | `--name-status --diff-filter=ACMRD` | solo `<old_path>` (1ª columna tras status) |
| `diff_path_pairs_from_spec` | `gate_evolution.rs` | idem | solo `<old_path>` |

Con detección de renames activa (config local o heurística Git), `evolution-write` registra `relacionado` con el path nuevo mientras `gate-evolution` coteja el path viejo → falso `EVOL_MATERIAL_UNREGISTERED` o cobertura asimétrica. El defecto es determinismo de superficie Git, no del veredicto WASI.

Precedente de invariancia: AUT-191 (`-c diff.renames=false` en digest); este fix aplica la misma idea **dentro de `-p sddia-qa`**.

## Cambio (política compartida)

Alcance exclusivo: crate **`sddia-qa`** (`SddIA/tools/sddia-qa`).

### P1 — Flag determinista sin tocar git config

Todos los `git diff` ACMRD de los cuatro call sites anteriores deben invocar **`--no-renames`** en la línea de comando (equivalente operativo a forzar no-detección de rename/copy). **Prohibido** mutar o depender de `git config` / `diff.renames` del entorno.

Efecto: un rename se materializa como `D` + `A` (dos filas / dos paths), alineando `--name-only` y `--name-status`.

### P2 — Parser compartido (vacuna 3 columnas)

Extraer un helper `pub(crate)` (módulo nuevo preferido, p.ej. `git_diff_paths.rs`, o función compartida reutilizada por ambos archivos) que:

1. Ejecute `git diff --name-status --no-renames --diff-filter=ACMRD` (+ `--cached` o `spec` según el call site).
2. Parsee cada línea:
   - **2 columnas** (`X\tpath`): emitir `(path, status)` con `status` = primer carácter del código (`A`/`C`/`M`/`R`/`D`).
   - **3 columnas** (`Rxxx\told\tnew` o `Cxxx\told\tnew`): emitir **ambos** paths `(old, status)` y `(new, status)` (status = `R` o `C`). Defensa si algún call site omite `--no-renames` o aparece copia residual.
3. Normalice separadores `\\` → `/`.
4. Exponga también una proyección **solo paths** (orden estable, dedupe) para `derive_relacionado` / `material_paths_in_range`, de modo que dejen de usar `--name-only` ad hoc.

`evolution_write` y `gate_evolution` consumen el mismo helper; no duplicar parsers.

### P3 — Fuera de alcance

- Otros crates (`execute-process`, `sddia-evolution-register`, digests AUT-191).
- Cambiar semántica L-EXCL / L-SELF / `path_is_material` (más allá de alimentarse del set de paths unificado).
- Mutar git config global/local.
- Blueprint de proceso (`plan.md` no requerido).

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | Los cuatro call sites usan `--no-renames` (o el helper único que lo incluye). Cero dependencia de `diff.renames` en config. | Grep / lectura de invocaciones; test unitario del helper con env `diff.renames=true` vía `-c` **solo en el test** sin persistir config. |
| **AC-2** | Parser compartido: línea `R100\told\tnew` → ambos paths; línea `M\tpath` → un path. | Test `--lib` puro sobre el parser (sin repo). |
| **AC-3** | Ante rename real bajo `SddIA/` (p.ej. move de fichero material en worktree de prueba), el set de paths material de write y de gate coincide; registro + verdict → `EVOL_OK` y **0** `EVOL_MATERIAL_UNREGISTERED`. | Test(s) `--lib` en `sddia-qa` (repo/worktree efímero al estilo AUT-244 si hace falta Git real). |
| **AC-4** | Compilación y tests del crate: `cargo test -p sddia-qa --lib` verde en el alcance del fix. | CI / shell-executor whitelisted. |

## Archivos objetivo (Tekton)

- `SddIA/tools/sddia-qa/src/git_diff_paths.rs` (nuevo, o nombre equivalente)
- `SddIA/tools/sddia-qa/src/evolution_write.rs` — `derive_relacionado`, `material_paths_in_range`
- `SddIA/tools/sddia-qa/src/gate_evolution.rs` — `diff_paths`, `diff_path_pairs_from_spec`
- `SddIA/tools/sddia-qa/src/lib.rs` o `main`/módulos internos: registrar el módulo `pub(crate)`
- Tests co-localizados en el helper y/o `#[cfg(test)]` de los módulos tocados

## Notas de diseño

- Preferir **un** camino de invocación Git para listar paths de evolution (status + proyección name-only), no dos flags distintos.
- Mantener `--diff-filter=ACMRD`.
- No ampliar el fix a documentación normativa de evolution salvo que un AC lo exija; el contrato de reason codes ya define `EVOL_OK` / `EVOL_MATERIAL_UNREGISTERED`.
