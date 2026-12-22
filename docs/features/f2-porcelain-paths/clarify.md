---
feature_name: f2-porcelain-paths
created: "2026-12-22"
updated: "2026-12-22"
process: feature
purpose: Estabilización Mayeuta — extender repo-baseline-status con porcelain_paths[] acotado y DA-2
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/f2-porcelain-paths
persist_ref: docs/features/f2-porcelain-paths
pbi_ref: AUT-329
document_id: AUT-329
execution_id: "834d6cf4-dc65-4ae1-995f-8687adbcfd49"
refinement_execution_id: "74848892-5cf9-474a-8ced-d7b77d6560ca"
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
laudo: f2-porcelain-paths-bounded-relative-array
open_decisions: 0
depends_on: []
---

# Clarificación — f2-porcelain-paths

Transcript Mayeuta (2026-12-22). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: **Kaizen** / tracker **AUT-329** (`refine-item` `74848892-5cf9-474a-8ced-d7b77d6560ca`, verdict `refined`, `open_questions: []`).
El prompt de esta fase inyectó `pbi_ref` vacío; el ancla canónica se resolvió desde `objectives.md` de workspace-init, `item.refined.md` y el canal Linear.
Custodia del contrato previo: **AUT-255** (`aut-255-repo-baseline-status`, `validacion.md` global APTO). `depends_on: []` según semilla.
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: `.SddIA/state/tracker-outbound/AUT-329.jsonl`.
Baseline DoR locked: `ef177fb4`. Reconfirmación viva: `HEAD` `a95e95c0` en rama `feat/f2-porcelain-paths` (workspace-init recreó la rama desde `main`).
Esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `f2-porcelain-paths` |
| Rama | `feat/f2-porcelain-paths` |
| `persist_ref` | `docs/features/f2-porcelain-paths` |
| `document_id` | `AUT-329` |
| Tracker | **AUT-329** (Linear) |
| `execution_id` | `834d6cf4-dc65-4ae1-995f-8687adbcfd49` |
| Refine previo | `74848892-5cf9-474a-8ced-d7b77d6560ca` — DoR kaizen cerrado |
| Dependencias | `depends_on: []`; custodia **AUT-255** (contrato `repo-baseline-status` ya APTO) |
| Stop planning | esta parada: estabilización; Dedalo produce `spec.md` / `plan.md` |

**Peaje:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| Proceso `feature` reparte fases: estabilización → `agent:mayeuta` (`clarify.md`/`objectives.md`); diseño → `agent:dedalo` (consume cuerpo de `objectives.md` como `refined_requirements`) | `SddIA/library/codexes/codex-software-engineering/process/feature.md` |
| `collect_baseline` ejecuta `git status --porcelain`, cuenta líneas no vacías, deriva `worktree_clean` y descarta la lista de rutas | `SddIA/tools/sddia-qa/src/repo_baseline_status.rs` — `git_stdout(..., ["status", "--porcelain"])`; `porcelain_count`; `worktree_clean = porcelain_count == 0`. Ancla locked L78/L90; bloque porcelain reconfirmado en árbol vivo |
| El JSON de éxito de `collect_baseline` emite `branch`, `head_short`, `head_full`, `head_eq_main_eq_origin`, `porcelain_count`, `worktree_clean`, `vscode_present`, `vscode_ignored`, `stash_top`, `success`. Ausentes: `porcelain_paths`, `porcelain_truncated` | mismo módulo, objeto `Ok(json!(...))` |
| El JSON de fallo de `run` replica el mismo conjunto de campos previos, también sin lista de rutas | `run` — rama `Err(_)` de `collect_baseline` |
| CLI vivo: `SddIA/target/release/sddia-qa repo-baseline-status --json` → `success: true`, `branch: feat/f2-porcelain-paths`, `head_short: a95e95c0`, `porcelain_count: 1`, `worktree_clean: false`, sin `porcelain_paths` | stdout de `run_check` de esta sesión |
| MCP `git_status` de la misma sesión enumera el dirty: `?? docs/features/f2-porcelain-paths/` — esa ruta no viaja en el contrato JSON | `git_status` MCP |
| Tests `--lib` actuales (`aut255_*`) cubren limpio/sucio/stash/DA-2/`stash_top` y **no** asertan `porcelain_paths` | módulo `tests` de `repo_baseline_status.rs`; lista de claves en `aut255_json_has_no_absolute_host_paths` |
| Helpers DA-2 ya existen (`sanitize_da2_subject`, `json_has_absolute_host_paths`); `git_stdout` aplica `.trim()` al stdout completo | mismo módulo |
| Subcomando registrado en CLI; módulo público en lib | `main.rs` (`usage` + `match cmd`); `lib.rs` `pub mod repo_baseline_status` |
| Semilla canónica | `.SddIA/workspaces/refine-item/74848892-5cf9-474a-8ced-d7b77d6560ca/item.refined.md` |

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Emitir la línea porcelain cruda (`XY path`) como entrada del array | *Contrato ambiguo* | **L-PATH** — cada entrada es una ruta relativa al repo extraída de esa misma captura porcelain. |
| L-02 | Acotar también `porcelain_count` al límite del array | *Contrato DoR roto* | **L-COUNT** — `porcelain_count` sigue siendo el recuento no acotado de líneas porcelain no vacías; `worktree_clean` sigue siendo `porcelain_count == 0`. |
| L-03 | Array ilimitado “porque el worktree suele ser pequeño” | *Payload no determinista* | **L-BOUND** — límite determinista; si el recuento real lo supera, el array se trunca y el truncado queda detectable (`porcelain_truncated` o equivalente observable). |
| L-04 | Dejar rutas absolutas de host o paths con prefijo de máquina | *DA-2* | **L-DA2** — 0 rutas absolutas de host en el JSON serializado; sanitización alineada a los helpers DA-2 ya presentes. |
| L-05 | Renombrar o retirar campos AUT-255 | *Compatibilidad rota* | **L-COMPAT** — se conservan todos los campos existentes; JSON de éxito y de fallo de `run` siguen parseables. |
| L-06 | Mutar Git/stash/disco para “limpiar y listar” | *Jurisdicción* | **L-RO** — el subcomando permanece de solo lectura (0 mutaciones Git/stash/disco). |
| L-07 | Reescribir consumidores F2 / Guardrail en este corte | *Acreción* | **L-SCOPE** — este corte entrega el contrato; los consumidores F2 quedan fuera. |
| L-08 | Materializar PBI en `docs/todos/` | *Provider Linear* | **L-TRACKER** — `pbi_ref: AUT-329`; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| L-09 | Fijar conteo mágico de binarios en ACs | *Oráculo frágil* | **L-CAPSULE** — `binary_count == crate_count`, `stale/missing: 0`, `success: true`. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | Extender el contrato JSON de `sddia-qa` `repo-baseline-status --json` para que `collect_baseline` incluya `porcelain_paths`: array acotado de rutas relativas al repo, sanitizadas DA-2, extraídas del mismo `git status --porcelain` que alimenta `porcelain_count`. |
| **L-EMPTY** | En árbol limpio, `porcelain_paths` es `[]`. |
| **L-PATH** | Con cambios o untracked, cada entrada es una ruta relativa exacta al repo; el payload serializado contiene 0 rutas absolutas de host. |
| **L-BOUND** | El array es acotado por un límite determinista. Si el recuento real supera ese límite, el array queda truncado y el truncado es detectable (`porcelain_truncated: true`, o emisión/omisión del flag siempre que el truncado sea observable). |
| **L-COUNT** | `porcelain_count` permanece no acotado; `worktree_clean` permanece `porcelain_count == 0`. |
| **L-COMPAT** | Se conservan `branch`, `head_short`, `head_full`, `head_eq_main_eq_origin`, `porcelain_count`, `worktree_clean`, `vscode_present`, `vscode_ignored`, `stash_top`, `success`. Los campos nuevos no eliminan ni renombran campos previos. |
| **L-FAILJSON** | El JSON de éxito y el JSON de fallo de `run` siguen parseables. |
| **L-RO** | 0 mutaciones Git/stash/disco desde el subcomando. |
| **L-DA2** | 0 rutas absolutas de host en stdout JSON. |
| **L-CAPSULE** | Post-forja: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; prohibido conteo numérico mágico de binarios. |
| **L-SCOPE** | Fuera: mutar Git/stash/disco; reescribir consumidores F2 más allá de entregar el contrato; semillas Kaizen bajo `docs/todos/`; reabrir el resto del contrato AUT-255. |
| **L-TRACKER** | Canal **AUT-329**; sin fichero nuevo en `docs/todos/`. |
| **L-GIT** | Mutaciones de proceso/ecosistema solo vía `skill:git-manager`. Las sondas RO del binario QA siguen el precedente AUT-255 (`git` CLI local de lectura). |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo (`spec` / `plan`). |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | Tests unitarios de `sddia-qa` verifican que `collect_baseline` devuelve `porcelain_paths: []` en árbol limpio. |
| **AC-2** | Con cambios o untracked, `porcelain_paths` contiene las rutas relativas exactas y el JSON serializado tiene 0 rutas absolutas de host. |
| **AC-3** | Los mismos tests conservan `porcelain_count`, `worktree_clean` y `stash_top`; si el array se trunca por el límite determinista, el truncado queda observable. |
| **AC-4** | `cargo test -p sddia-qa` en verde. |
| **AC-5** | `sddia-qa verify-compiled-capsules --json` con `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. |

Oráculos mecánicos (para Dedalo/plan, no implementación aquí): vacunas `--lib` TempDir (limpio, untracked, modificado, truncado); CLI `repo-baseline-status --json` con vacuna DA-2; `run-cargo-test -p sddia-qa`; `verify-compiled-capsules`; suite DCC cuando aplique.

---

## D5 — Preguntas abiertas

Ninguna. DoR feature ya cerrado en refine-item (`open_questions: []`); Filtro A confirma el hueco vivo (CLI con `porcelain_count: 1` y sin lista de rutas). El valor concreto del límite determinista, el parser de líneas porcelain (renames, quoting, códigos XY), la forma exacta de detectar truncado y si el JSON de fallo incluye `porcelain_paths: []` los fija Dedalo respetando **L-PATH** / **L-BOUND** / **L-COUNT** / **L-COMPAT** / **L-FAILJSON** / **L-DA2** / **L-RO**.

---

## D6 — Handoff a Dedalo

Entradas: semilla `item.refined.md` (AUT-329), este `clarify.md`, `objectives.md`, `process/feature.md`, `SddIA/tools/sddia-qa/src/repo_baseline_status.rs` (`collect_baseline`, `run`, helpers DA-2, tests `aut255_*`), `main.rs` / `lib.rs`, custodia AUT-255 (`clarify.md` / `spec.md` / `validacion.md` APTO).

Restricciones no relajables: array de rutas relativas acotado; `porcelain_count` no acotado; truncado detectable; compatibilidad de campos AUT-255; JSON éxito/fallo parseable; DA-2; solo lectura; cápsulas sin número mágico; sin reescribir consumidores F2; sin KM desde Mayeuta/Tekton/Argos; sin materializar `docs/todos/`.

Continúa en `spec.md` / `plan.md`.

## Evidencia locked (sin erosión)

`SddIA/tools/sddia-qa/src/repo_baseline_status.rs` · `L78` · `L90` · `ef177fb4` · `SddIA/tools/sddia-qa/src/repo_baseline_status.rs:78-90` · `baseline_sha` · `collect_baseline` · `porcelain_count` · `porcelain_paths` · `porcelain_truncated` · `sddia-qa` · `stash_top` · `worktree_clean`

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
