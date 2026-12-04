---
feature_name: aut-168-fix-preexisting-main-tests
created: "2026-12-04"
process: bug-fix
branch_name: fix/aut-168-fix-preexisting-main-tests
persist_ref: docs/fixes/aut-168-fix-preexisting-main-tests
document_id: PBI-CORE-FIX-PREEXISTING-MAIN-TESTS
tracker_ref: AUT-168
execution_id: "fc150a90-bed3-4a74-8891-aa20299e3a22"
delivery_mode: branch_pr
base: main
base_sha: 3c6bb821
---

# Spec — AUT-168 tests rojos preexistentes en main

## Problema

En `main` @ `3c6bb821` fallan tres suites que contaminan baseline/oráculos:

1. **`linear_direct_cycle_e2e::tests::ac7_branch_pr_full_cycle_with_comments`** — panic en `expect("tracker_ref HU")` (`run_branch_pr_cycle` ≈L192). Al abortar, `cleanup` (≈L71-72) no corre → residuos en disco: `.SddIA/projects/linear-e2e-ac7.md`, `_linear_e2e_linear-e2e-ac7/`, y mutación/borrado de `.SddIA/lab-linear-store.json` (y rutas espejo bajo `SddIA/` si el lab las toca).
2. **`forges::common::tests::split_md_frontmatter_preserves_capability_taxonomy_catalog`** (≈L2192-2199) — aserta `body.contains("## Directriz Core")`, sección podada en `c0fa4fff` (AUT-133). `catalog:` y `eda:event-manager` siguen en el frontmatter vivo.
3. **`verify_capability_contracts::tests::repo_capability_contracts_pass_qa_gate`** (≈L319-330) — literales `Some(17)` vs **18** `*.schema.json` en disco/`index.md` tras `agent.runtime.schema.json` (`a9ad7d00` / AUT-122).

Impacto: `cargo test -p execute-process --lib` y `cargo test -p sddia-qa --lib` rojos; E2E ac7 viola **DA-2** (muta worktree real sin teardown RAII).

## Causa raíz

| Pieza | Hecho |
|-------|--------|
| Teardown frágil | `with_lab` (≈L22-35) limpia store solo en camino feliz; `cleanup` solo al final del test. Sin `Drop` → panic deja residuos. `SDDIA_REPO_ROOT` apunta al repo real (`find_repo_root`), no a `tempdir`. |
| Panic `tracker_ref HU` | `run_branch_pr_cycle` siembra HU local con `tracker_ref`, llama `refine::run_hu`, luego relee el fichero con `yaml_field(...).expect("tracker_ref HU")`. Con provider Linear remoto, `run_hu` prioriza `fetch_issue` → `description` del mock; si esa descripción carece de `tracker_ref` (p.ej. create_issue lab con body mínimo `---\n---\n# title`), el `raw` remoto **pisa** el local y el sello puede perder el campo aunque el patch intente reinyectarlo desde snapshot/local. Resultado: fichero post-refine sin `tracker_ref` legible → panic. |
| Ancla frágil taxonomy | Test de `split_md_frontmatter` acoplado al body normativo vivo; AUT-133 eliminó `## Directriz Core` sin actualizar el ancla. |
| Conteo rígido contratos | Gate QA aserta cardinalidad fija `17`; AUT-122 añadió el 18.º contrato. `verify()` ya comprueba paridad disco↔`index.md`; el literal sobra y rompe al crecer el catálogo. |

## Solución

Fix quirúrgico en tres frentes de test/helpers. **No** mutar `capability-taxonomy.md` (MAN-30 / entity-manager). Sin blueprint genómico.

### F1 — RAII + aislamiento lab (`linear_direct_cycle_e2e.rs`)

1. Introducir guarda RAII (struct + `Drop`) usada desde `with_lab` y/o envolviendo `cleanup` por slug que, **también en panic**:
   - restaure/elimine store lab (`.SddIA/lab-linear-store.json` y espejo `SddIA/lab-linear-store.json` si existe);
   - elimine `.SddIA/projects/{slug}.md` y `SddIA/projects/{slug}.md` si existieran;
   - elimine `_linear_e2e_{slug}/`.
2. **Preferible**: montar lab en `tempfile::tempdir` con `SDDIA_REPO_ROOT` = temp (mínimo layout que `find_repo_root` / bind / lab store necesiten) para **no tocar** el `lab-linear-store.json` versionado ni el índice de proyectos del Core. Si el aislamiento total no cabe en el corte, el RAII sobre el repo real es el mínimo aceptable siempre que AC-1 (porcelain limpio tras panic forzado) se cumpla.
3. Mantener `ParallelLabGuard` + mock EDA; no debilitar aserciones con `#[ignore]` (Filtro A).

### F2 — Causa funcional panic `tracker_ref HU`

Diagnosticar en implementación el camino exacto (mock `fetch_issue` description vs sello local) y corregir **una** de estas vías (elegir la mínima que deje ac7 verde sin mentir al contrato refine):

- **A (preferida en lab):** asegurar que `lab_create_hu_issue` / create_issue mock persiste en la descripción un frontmatter con `tracker_ref` coherente con `issue_ref`, **o** que el test re-lea `tracker_ref` del envelope de `refine::run_hu` / del seed cuando el fichero local lo conserva.
- **B (producto):** en `refine::run_hu`, al sellar con provider remoto, **merge fail-closed** del `tracker_ref` local/seed en el markdown escrito a disco si el remoto no lo trae (sin inventar issue; solo preservar el ya conocido).

No tocar el patrón gemelo en `linear_done_gate_both_e2e.rs` (AUT-148, fuera de alcance).

### F3 — Desacoplar `split_md_frontmatter` del body vivo (`forges/common.rs`)

Reescribir el test ≈L2192-2199 para **no** depender de `## Directriz Core` ni del fichero normativo versionado:

- Opción preferida: fixture MD en `tempdir` (o `&str` inline) con frontmatter largo (`catalog:` + entrada `eda:event-manager`) y body con ancla estable inventada; asertar que `split_md_frontmatter` conserva YAML completo + body.
- Alternativa aceptable: seguir leyendo el fichero vivo pero anclar solo `catalog:` / `eda:event-manager` / `## Propósito` (sección vigente), **sin** restaurar `## Directriz Core` en la norma.

Restaurar sección normativa **solo** vía `entity-manager` si algún día se reintroduce (MAN-30); **este fix no lo hace**.

### F4 — Paridad contratos (`verify_capability_contracts.rs`)

En `repo_capability_contracts_pass_qa_gate` (≈L319-330):

- Eliminar literales `Some(17)`.
- Asertar `ok == true` y **paridad** `checked_contracts == indexed_rows` (ambos `u64` del report), y/o `checked_contracts >= 1`.
- Añadir un contrato en disco sin fila en `index.md` debe seguir fallando vía `verify()` (no debilitar el gate).
- Objetivo: añadir el 19.º contrato con paridad index no rompe el test.

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | `cargo test -p execute-process --lib linear_direct_cycle_e2e` en verde; si se fuerza panic dentro del lab, `git status --porcelain` limpio respecto a residuos ac7 (sin `.SddIA/projects/linear-e2e-ac7.md` / `SddIA/projects/linear-e2e-ac7.md`, sin `_linear_e2e_linear-e2e-ac7/`, sin cambios en stores lab versionados). |
| AC-2 | `split_md_frontmatter_preserves_capability_taxonomy_catalog` en verde **sin** depender de `## Directriz Core`. |
| AC-3 | `cargo test -p sddia-qa --lib verify_capability_contracts` en verde; sin literal `17`; alta de contrato con paridad `index.md` no rompe el test. |
| AC-4 | `cargo test -p execute-process --lib` y `cargo test -p sddia-qa --lib` sin fallos en la rama del PR. |
| Normas | Filtro A: sin `#[ignore]` debilitante. DA-2: residuos solo en `tempdir` (o RAII que deje porcelain limpio). MAN-30: sin edición manual de `capability-taxonomy.md`. |

## Fuera de alcance

- Separar `SDDIA_LAB_*` / mismo patrón en `linear_done_gate_both_e2e.rs` (AUT-148).
- `tracker_markdown_apply::tests::ac14_*` (no localizable en `3c6bb821`).
- Fracturas `delivery-close-cycle` (AUT-155).
- Restaurar `## Directriz Core` en la taxonomía vía entity-manager.
- Reescribir `{persist}/_agent_handoff.md` entero.
- Semillas Kaizen en `docs/todos/` (solo `agent:cumulo` / evento).

## Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/linear_direct_cycle_e2e.rs` | RAII Drop / tempdir+`SDDIA_REPO_ROOT`; fix funcional camino `tracker_ref` en ciclo ac7; cleanup a prueba de panic. |
| `SddIA/engine/execute-process/src/engine/handlers/refine.rs` | Solo si se elige vía B (merge `tracker_ref` local al sellar remoto). |
| `SddIA/engine/execute-process/src/forges/common.rs` | Test `split_md_frontmatter_*`: fixture/ancla estable; quitar `## Directriz Core`. |
| `SddIA/tools/sddia-qa/src/verify_capability_contracts.rs` | Test gate: paridad disco↔index; sin `17`. |
| Documental bajo `docs/fixes/aut-168-fix-preexisting-main-tests/` | `implementation.md` / `execution.md` / `validacion.md` en fases posteriores. |

## Nota blueprint

No se emite `plan.md`: fix quirúrgico de tests/helpers sin blueprint genómico; este `spec.md` es el contrato suficiente para Tekton.
