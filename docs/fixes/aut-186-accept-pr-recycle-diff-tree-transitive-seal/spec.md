---
feature_name: aut-186-accept-pr-recycle-diff-tree-transitive-seal
created: "2026-12-07"
process: bug-fix
phase: design
branch_name: fix/aut-186-accept-pr-recycle-diff-tree-transitive-seal
persist_ref: docs/fixes/aut-186-accept-pr-recycle-diff-tree-transitive-seal
document_id: PBI-CORE-ACCEPT-PR-RECYCLE-DIFF-TREE-TRANSITIVE-SEAL
tracker_ref: AUT-186
related:
  - MAN-52
  - AUT-178
  - AUT-183
execution_id: "3682a069-14cd-4da4-a0d1-60692fadea1c"
priority: high
effort_est: S
value_class: FRICCION
---

# Spec — AUT-186 accept-pr recycle: `diff-tree` merge + sellado transitivo path

## Misión

Tras `accept-pr` F2 (`merge --no-ff`), F4 `runtime_recycle` debe detectar las rutas del merge, reciclar y re-sellar `LIVE_ORGANS` cuando toquen órganos vivos. El sellado **sin** `names` explícitos debe expandir a dependientes path inversos (p. ej. `sddia-qa` si cambia `execute-process`), alineado con el digest bundle que ya incluye path deps.

## Diagnóstico (causa raíz)

### F1 — `changed_paths_in_merge` ciego en merge `--no-ff`

| Pieza | Hecho |
|-------|--------|
| Sitio | `SddIA/engine/execute-process/src/engine/runtime_recycle.rs` → `changed_paths_in_merge` |
| Invocación actual | `git diff-tree --no-commit-id --name-only -r <merge_commit>` (**sin** `-m` ni `--first-parent`) |
| Semántica git | En commit de merge, `diff-tree` sin `-m` no emite el diff combinado / first-parent; stdout vacío → `paths = []` |
| Efecto F4 | `merge_touches_live_organs(&[])` → false → `skipped: merge_sin_organos_vivos` → 0 build / 0 seal / 0 restart |
| Oráculo AC-1 | `git diff-tree --no-commit-id --name-only -r -m --first-parent <merge_commit>` lista rutas del lado first-parent |

Cadena causal:

```text
accept-pr F2 merge --no-ff
  → merge_commit (2 parents)
  → F4 maybe_recycle_after_merge
  → diff-tree sin -m/--first-parent → []
  → skip "merge_sin_organos_vivos"
  → LIVE_ORGANS no reciclados / no re-sellados
```

### F2 — sellado sin `names` omite dependientes path inversos

| Pieza | Hecho |
|-------|--------|
| Sitio | `capsule_seal::paths_to_capsule_names` + `resolve_seal_targets` |
| Mapeo directo | `SddIA/engine/execute-process/**` → solo `execute-process` |
| Digest real | `compute_bundle_source_digest` / `sddia_runtime_parity::collect_organ_source_files` incluyen cierre **forward** de path deps |
| Evidencia Cargo | `sddia-qa` declara `execute-process = { path = "../../engine/execute-process" }` → digest de `sddia-qa` cambia si cambia `execute-process` |
| Hueco | Sin `names`, el sellado no añade órganos cuyo cierre path **depende** de un crate tocado → testigos de dependientes quedan stale (KA-TOR / paridad) |
| Nota F4 recycle | Hoy pasa `names: LIVE_ORGANS` explícito (escapa F2 en ese camino); el fallo F2 aplica al peaje `--seal-capsules` / sellado por diff activo sin names |

## Directrices (D1–D5)

| ID | Decisión |
|----|----------|
| **D1** | `changed_paths_in_merge` usa exactamente: `git diff-tree --no-commit-id --name-only -r -m --first-parent <merge_commit>`. Sin inventar parsers de combine-diff ni `-c`. |
| **D2** | Vacuna AC-1: test con merge `--no-ff` temporal (repo bare/temp) que demuestre paths no vacíos tras el fix y vacíos/omitidos con la invocación antigua (o aserción directa sobre la lista canónica). |
| **D3** | Sellado sin `names`: tras `paths_to_capsule_names`, expandir con **dependientes path inversos** sobre el inventario indexado / `LIVE_ORGANS`: si el cierre forward de path deps de un órgano intersecta un crate/path tocado, incluir ese órgano. Ejemplo canónico: cambio en `execute-process` → incluir `sddia-qa`. |
| **D4** | Con `names` no vacío: **no** expandir (escape hatch / contrato actual de `resolve_seal_targets` con `only`). Recycle post-merge puede seguir pasando `LIVE_ORGANS` explícitos. |
| **D5** | Higiene: tests `--lib` vía `sddia-qa run-cargo-test`; KA-TOR-01 limpio; 0 DA-2. No sembrar `docs/todos/` desde Tekton/Argos. |

## Solución

### L1 — `diff-tree` first-parent en recycle (AC-1)

En `runtime_recycle.rs`, `changed_paths_in_merge`:

```text
git -C <repo> diff-tree --no-commit-id --name-only -r -m --first-parent <merge_commit>
```

- Conservar filtrado de líneas vacías / trim.
- Propagar stderr tipado si `diff-tree` falla.
- No cambiar la semántica de `merge_touches_live_organs` ni el build/seal/restart posteriores.

### L2 — Expansión transitiva inversa en sellado sin names (AC-2)

En `capsule_seal.rs` (y helpers de digest/path si hace falta reutilizar):

1. Mantener mapeo directo `paths_to_capsule_names`.
2. Nuevo paso (p. ej. `expand_seal_targets_with_inverse_path_deps(repo, derived, inventory)`):
   - Para cada entrada del inventario con crate localizable, obtener cierre path-dep (reutilizar lógica de `capsule_digest::collect_path_dep_dirs` / paridad; **preferir** API ya pública o extraer helper compartido mínimo — no duplicar regex ad hoc en tres sitios si se puede unificar en un solo SSOT).
   - Si algún path del diff (o el crate mapeado) cae bajo ese cierre → añadir el nombre del órgano/cápsula a targets.
3. Integrar en `resolve_seal_targets` **solo** cuando `only`/`names` está ausente o vacío.
4. Oráculo mínimo: paths `SddIA/engine/execute-process/src/lib.rs` → targets contienen `execute-process` **y** `sddia-qa`.

### L3 — Vacunas (AC-1 / AC-2)

| ID | Sitio | Caso | Expectativa |
|----|-------|------|-------------|
| T1 | `runtime_recycle` (o módulo test hermético git) | Repo temp: commit en rama + `merge --no-ff` a main; llamar `changed_paths_in_merge` | Paths no vacíos; incluyen el fichero tocado |
| T2 | Mismo fixture | Comparar/asegurar flags `-m --first-parent` en la invocación canónica | Regresión si se quitan flags |
| T3 | `capsule_seal` | `paths` con solo `SddIA/engine/execute-process/...` → `resolve_seal_targets` sin `names` | Incluye `sddia-qa` (+ `execute-process`) |
| T4 | `capsule_seal` | `names: ["execute-process"]` explícito | **No** fuerza expansión a `sddia-qa` (D4) |
| T5 | No-regresión | `ac4_paths_to_capsule_names_maps_crate_dirs` / escape hatch existentes | Siguen verdes |

### L4 — Higiene (AC-3)

- `sddia-qa run-cargo-test` (o equivalente tipado del peaje) sobre crates tocados / `--lib` acordado.
- KA-TOR-01: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`.
- 0 violaciones DA-2 en el diff de la rama.

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| AC-1 | `changed_paths_in_merge` usa `git diff-tree --no-commit-id --name-only -r -m --first-parent <merge_commit>`; vacuna con merge `--no-ff` temporal. | T1–T2 + lectura del código |
| AC-2 | Sellado sin `names` incluye dependientes path inversos (`sddia-qa` si `execute-process` cambia); vacuna sobre expansión. | T3–T5 |
| AC-3 | Tests `--lib` vía `sddia-qa run-cargo-test`; KA-TOR-01 limpio; 0 DA-2. | Evidencia en `validacion.md` (fase posterior; **no** inventar aquí) |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/runtime_recycle.rs` | Flags `-m --first-parent` en `diff-tree`; tests T1–T2. |
| `SddIA/engine/execute-process/src/engine/capsule_seal.rs` | Expansión inversa en `resolve_seal_targets` sin names; tests T3–T5. |
| `SddIA/engine/execute-process/src/engine/capsule_digest.rs` | (Opcional) exponer `collect_path_dep_dirs` / helper de intersección si hace falta SSOT. |
| `SddIA/sddia-runtime-parity/src/lib.rs` | Solo si se reutiliza API pública de cierre path; **no** cambiar `LIVE_ORGANS` ni `merge_touches_live_organs` salvo bug demostrado. |

## Fuera de alcance

- Forjar genoma / blueprint de proceso nuevo (`plan.md` blueprint **no** requerido).
- Cambiar F2 merge strategy (`--no-ff`) ni handlers accept-pr fuera del recycle/seal.
- Relajar KA-TOR / DA-2 / `SDDIA_ALLOW_STALE_RUNTIME`.
- Semillas Kaizen en `docs/todos/` (solo Cumulo / evento `Kaizen_Alert_Required`).
- Reescritura íntegra de `_agent_handoff.md`.
- Bypass git raw destructivo fuera de `skill:git-manager` en runtime de entrega (tests de lib pueden usar `Command` git local en temp, patrón ya usado en el crate).

## Riesgos / no-regresión

- `-m` puede emitir más de un bloque de diff; `--first-parent` acota al lado de integración — no mezclar con combine-diff completo.
- Expansión inversa no debe sellar el inventario entero en diffs docs-only; solo órganos cuyo cierre path intersecta paths tocados.
- Escape hatch `names` explícitos permanece no-expandido.
- No inventar éxito de T1–T5 / KA-TOR / DA-2 en fase Diseño.

## Dependencias

- MAN-52 — contrato `LIVE_ORGANS` / `runtime_recycle` / paridad; este fix cierra huecos operativos post-merge y de sellado por diff.
- Digest bundle (`capsule_digest` / `sddia-runtime-parity`) — fuente de verdad del cierre path forward; la expansión inversa debe ser coherente con él.

## Blueprint

**No aplica.** Corrección acotada en módulos existentes del orquestador; sin forja de entidad `process` ni genoma nuevo. Checklist Tekton vive en la implementación; no se materializa `plan.md` de blueprint.
