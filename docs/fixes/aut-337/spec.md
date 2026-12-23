---
feature_name: aut-337
created: "2026-12-23"
process: bug-fix
phase: design
branch_name: fix/aut-337
persist_ref: docs/fixes/aut-337
pbi_ref: AUT-337
tracker_ref: AUT-337
execution_id: "5e568fb7-e86c-4a50-bf94-bd00a70b5ce8"
priority: high
effort_est: S
value_class: BLINDAJE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - MAN-59
  - AUT-147
  - AUT-235
  - AUT-288
impacts_doc: false
dedalo_verdict: ok
---

# Spec — AUT-337: defaults PPR Rama 2 conservan `pr_branch`, `pbi_ref` y `tracker_ref`

Entrada: `objectives.md` (misión inyectada) + semilla de runtime **AUT-337**. PersistKind::Fix → `docs/fixes/aut-337` (`sw_cycle_persist` `resolve_persist_ref` kind `bug-fix` slug `aut-337` → `canonical: docs/fixes/aut-337`, `legacy_alias: false`).
Este `spec.md` más `plan.md` son el contrato de Tekton. Hay blueprint porque el arreglo cubre la cascada de slug, la síntesis de rama, el `persist_ref` tipado, vacunas `--lib` y rebuild KA-TOR-01 de `execute-process`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — rama `fix/aut-337`, `persist_ref`, `execution_id`, misión completa. |
| Semilla runtime AUT-337 | OK — `defaults.rs` L59-77 (`process_label` fallback `feature`), L100-130 (`task_slug` sin `pr_branch`/`pbi_ref`), L170-190 (síntesis `feat/<slug>` y tests actuales); ref. `pull_request_review.rs:27-28` (`resolve_pr_branch` prefiere `pr_branch`). |
| Cuerpo Linear AUT-337 | Canal `.SddIA/state/tracker-outbound/AUT-337.jsonl` sólo registra refine/lifecycle. Texto del issue no materializado vía MCP. |
| `SddIA/engine/execute-process/src/core/defaults.rs` | OK — `task_slug` recorre `refactor_name`/`feature_name`/`fix_name` → `branch_name` → `tracker_ref` → `persist_ref`. Cero lectura de `pr_branch` ni `pbi_ref`. `process_label("pull-request-review")` cae a `feature`. Rama vacía: `format!("{}/{task}", default_branch_prefix(&label))` → `feat/<slug>`. `default_docs_root` usa ese label → `docs/features`. |
| `pull_request_review.rs` L27-28 | OK — genoma PPR: `pr_branch` con fallback `branch_name`. Prep/handoff ya honran esa precedencia. El hueco está **antes**, en defaults pre-validación. |
| `residual_runner.rs` `run_generic` L1215 | OK — PPR aplica `apply_deterministic_process_defaults` igual que el executor genérico. |
| `route_domain_core.rs` L1931-1975 | OK — **Rama 1 EDA**: `payload.branch` se copia a `pr_branch` **y** `branch_name`; `infer_persist_ref_from_branch` rellena `persist_ref` si el directorio existe. |
| Genoma `pull-request-review.md` | OK — inputs declarados: `pr_id_or_path`, `pr_branch`, `correlation_id`, `pr_url`, `code_diff`, `persist_ref`, `tasks_path`, `document_context`, `cumulo_topology`. `branch_name` no es input de genoma. `persist_ref` es DEFAULTABLE. |
| `resolver.rs` DEFAULTABLE | OK — `persist_ref`, `branch_name`, `pbi_ref`, `tracker_ref` no bloquean `INPUT_VALIDATION` si defaults no los rellenan. El proceso sigue con anclas vacías o mal tipadas. |
| `workspace_init.rs` | OK — `workspace_process_label` ya infiere `bug-fix` si `branch_name` empieza por `fix/`; PPR **no** ejecuta `workspace_init`. |
| `eda_bus_topology.rs` `infer_persist_ref_from_branch` | OK — `fix/` → `docs/fixes/<slug>`; `refactor/` → `docs/refactors` luego features; `feat/` → `docs/features`. Requiere directorio existente. |
| `cycle_persist/resolve.rs` `resolve_from_branch` | OK — prefijo de rama → PersistKind canónico sin exigir que el dir exista. |
| Tests vivos `core::defaults` | OK — `sddia-qa run-cargo-test --json -- -p execute-process --lib core::defaults` → 3 passed (`ac2_defaults_fill_refactorization_minimal_inputs`, `ac2_missing_irrecoverable_seed_still_input_validation`, `blank_string_treated_as_missing_for_defaults`). Cero vacuna PPR / `pr_branch` / `pbi_ref`. |
| Repro algoritmo actual (Diseño 2026-12-23) | OK — ver tabla Reproducción. |
| MCP `git_status` | `?? docs/fixes/aut-337/` |
| MCP `sw_cycle_persist` | `persist_ref: docs/fixes/aut-337`, `legacy_alias: false`. |
| `SddIA/core/cumulo.paths.json` | OK — `paths.featurePath=docs/features`, `fixPath=docs/fixes`, `refactorPath=docs/refactors`. |
| `cargo` / `rg` en PATH MCP | Cerbero deniega `cargo`/`rg`. `sddia-qa` vía ELF `SddIA/target/release/sddia-qa` sí corrió tests `--lib`. Oráculos de rebuild quedan a Tekton en host autorizado. |

Carga Dedalo: `cumulo.paths.json` leído (SSOT topológico); `features-documentation-pattern` v1.3.0 + proceso `bug-fix` como pack activo; RBAC Tekton (`ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations`) cubre `skill:filesystem-manager`, `skill:git-manager` y `skill:shell-executor`. Requisitos mecanizables: no escala a Mayeuta.

## Problema

`apply_deterministic_process_defaults` corre en PPR (`residual_runner::run_generic`) **antes** de `validate_process_inputs_ex`. En **Rama 2 PPR** el invocador aporta el genoma (`pr_branch`, y a menudo `pbi_ref` / `tracker_ref`) y deja `branch_name` vacío. Hoy:

1. `task_slug` ignora `pr_branch` y `pbi_ref`.
2. `process_label("pull-request-review")` cae a `feature`.
3. Si hay slug (p. ej. sólo por `tracker_ref`), se sintetiza `branch_name = feat/<slug>` y `persist_ref = docs/features/<slug>`.
4. Si sólo hay `pr_branch` + `pbi_ref`, el slug queda `None`: `branch_name` y `persist_ref` siguen vacíos. La validación pasa porque ambas claves son DEFAULTABLE.

`resolve_pr_branch` (prep/handoff) sigue usando `pr_branch` para el checkout. El daño es documental y de ciclo: triaje, sello y handoff leen `persist_ref` / `document_context`.

```text
Rama 2 PPR CLI/Kalma2
  inputs: pr_branch=fix/aut-337  pbi_ref=AUT-337  branch_name ausente
  → task_slug = None
  → branch_name sigue vacío; persist_ref sigue vacío
  → documental_triage cae a PersistKind::Feature.canonical_root()  (docs/features)

Rama 2 PPR con tracker_ref=AUT-337 (sin branch_name)
  → slug = aut-337
  → branch_name = feat/aut-337          ★ prefijo de pr_branch perdido
  → persist_ref = docs/features/aut-337  ★ PersistKind::Fix perdido

Rama 1 EDA (payload.branch → pr_branch + branch_name; persist inferido)
  → defaults no reescriben anclas ya pobladas  (camino sano cuando el dir existe)
```

Impacto: PPR de un fix/refactor invocado con genoma (`pr_branch`) audita `docs/features/<slug>` o el root `docs/features`; `pbi_ref` no hidrata `tracker_ref`; el handoff puede resolver un persist distinto al de `pr_branch`.

Hueco hermano (mismo `process_label` fallback): PPR con `branch_name=fix/aut-337` y `persist_ref` vacío (inferencia Rama 1 falló porque el directorio aún no existía) rellena `docs/features/aut-337`.

## Reproducción (locked)

Algoritmo vigente de `defaults.rs` aplicado a `process_name = pull-request-review` (Diseño 2026-12-23):

| Caso | Inputs | `task_slug` | `branch_name` resultante | `persist_ref` resultante |
|------|--------|-------------|--------------------------|--------------------------|
| Rama 2 `pr_branch` + `pbi_ref` | `pr_branch=fix/aut-337`, `pbi_ref=AUT-337` | `None` | vacío | vacío |
| Rama 2 `pr_branch` + `tracker_ref` | `pr_branch=fix/aut-337`, `tracker_ref=AUT-337` | `aut-337` | `feat/aut-337` | `docs/features/aut-337` |
| Rama 2 refactor + `pbi_ref` | `pr_branch=refactor/man-59`, `pbi_ref=MAN-59` | `None` | vacío | vacío |
| Rama 1 EDA completa | `pr_branch`=`branch_name`=`fix/aut-337`, `persist_ref=docs/fixes/aut-337` | `aut-337` | `fix/aut-337` | `docs/fixes/aut-337` |
| PPR rama fix, persist vacío | `branch_name=fix/aut-337` | `aut-337` | `fix/aut-337` | `docs/features/aut-337` |
| Control bug-fix | `tracker_ref=AUT-337` | `aut-337` | `fix/aut-337` | `docs/fixes/aut-337` |

Pasos de ancla de código:

1. `fs_read` `defaults.rs` `task_slug` — claves sin `pr_branch` ni `pbi_ref`.
2. `fs_read` `defaults.rs` `process_label` — PPR → `feature`.
3. `fs_read` `defaults.rs` bloque `is_blank(branch_name)` — síntesis `default_branch_prefix(label)/slug`.
4. `fs_read` `pull_request_review.rs` L27-28 — `pr_branch` es el SSOT de rama PPR.
5. `fs_read` genoma PPR — `branch_name` ausente de inputs declarados.
6. `sddia-qa run-cargo-test --json -- -p execute-process --lib core::defaults` — 3 tests verdes; ninguno cubre Rama 2.

Ola 0 captura este rojo **antes** de mutar producto.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| `task_slug` | Cascada ciega a `pr_branch` y `pbi_ref` |
| `process_label` | PPR no es `bug-fix` ni `refactorization`; fallback `feature` |
| Síntesis de rama | Prefijo = `default_branch_prefix(label)` → `feat` |
| `persist_ref` | `default_docs_root` sigue el mismo label → `docs/features` |
| Genoma PPR | Identidad de rama = `pr_branch`; `branch_name` es alias runtime |
| DEFAULTABLE | Validación no exige que defaults hayan rellenado persist/rama |
| Rama 1 EDA | Copia `branch` a ambos campos; enmascara el defecto cuando el dir existe |
| Tests | `ac2_*` cubren refactor + `tracker_ref`; cero PPR |

## Directrices (D1–D10)

| ID | Decisión |
|----|----------|
| **D1** | Cascada `task_slug` locked: (1) `refactor_name` / `feature_name` / `fix_name`; (2) slug de `branch_name` tras `/`; (3) slug de `pr_branch` tras `/`; (4) `tracker_ref` (`lowercase`, `_`→`-`); (5) `pbi_ref` opaco (sin `/` ni sufijo `.md`); (6) último segmento de `persist_ref`. `pbi_ref` con forma path (`docs/todos/…`) **no** entra al slug. |
| **D2** | Si `branch_name` está en blanco y `pr_branch` tiene valor: `branch_name := pr_branch` recortado. Se conserva el prefijo (`fix/`, `refactor/`, `feat/`, `feature/`, `docs/`, …). Prohibido reescribir `fix/x` a `feat/x`. |
| **D3** | Si `branch_name` y `pr_branch` están en blanco y hay slug: síntesis `{prefix}/{slug}` con prefijo derivado así: `process_label` de proceso `bug-fix`/`refactorization` se mantiene; si el proceso es PPR u otro con label `feature`, inferir prefijo desde `pr_branch` (D2 ya habría copiado) o, en su defecto, desde `branch_name` ya presente. Sin rama ni prefijo: fallback actual `feat`. |
| **D4** | `process_label` efectivo para `default_docs_root`: si el label de proceso es `feature` **y** la rama de trabajo (`branch_name` ya rellenada o `pr_branch`) empieza por `fix/` → tratar como `bug-fix`; `refactor/` → `refactorization`; `feat/` / `feature/` → `feature`. Label explícito `process_label` de inputs y procesos `bug-fix`/`refactorization` conservan precedencia actual. |
| **D5** | `persist_ref` en blanco: (a) si hay rama de trabajo, intentar `infer_persist_ref_from_branch` (dir existente); (b) si no hay dir, sintetizar `{canonical_root(kind)}/{slug}` con kind de D4 / `resolve_from_branch`. Rutas relativas Cúmulo. Cero path de host. |
| **D6** | Hidratar alias tracker: si `tracker_ref` en blanco y `pbi_ref` opaco → copiar a `tracker_ref`; si `pbi_ref` en blanco y `tracker_ref` opaco → copiar a `pbi_ref`. `set_if_blank`. No pisar valores presentes. Path `pbi_ref` se conserva y **no** se copia a `tracker_ref`. |
| **D7** | `resolve_pr_branch`, prep git PPR, mapeo Rama 1 EDA (`pr_branch`+`branch_name`+infer persist) y tests `ac2_*` se conservan. Defaults no pisan `branch_name`/`persist_ref` ya no vacíos (`set_if_blank` / rama `else` de canonicalización actual). |
| **D8** | Canonicalización de `branch_name` ya presente sin prefijo de trabajo: se mantiene; el `task_name` usa el slug D1. Prefijos `feat/` `feature/` `fix/` `refactor/` siguen intactos (`has_work_branch_prefix`). |
| **D9** | Vacunas `--lib` prefijo `aut337_`, repo real o TempDir con `SddIA/core/cumulo.paths.json` mínimo, 0 red. Nombres ≤ 128 B. Conservar `ac2_defaults_*` y `blank_string_treated_as_missing_for_defaults`. |
| **D10** | Rebuild KA-TOR-01 de `execute-process` (debug + release). Cero mutación de genoma PPR. Cero `docs/todos/`. `impacts_doc: false`. |

Mapa locked post-fix:

| Entrada PPR | `branch_name` | `persist_ref` | alias tracker |
|-------------|---------------|---------------|---------------|
| Rama 2 `pr_branch=fix/aut-337` + `pbi_ref=AUT-337` | `fix/aut-337` | `docs/fixes/aut-337` (síntesis o inferencia) | `tracker_ref=AUT-337` |
| Rama 2 `pr_branch=fix/aut-337` + `tracker_ref=AUT-337` | `fix/aut-337` | `docs/fixes/aut-337` | `pbi_ref=AUT-337` |
| Rama 2 `pr_branch=refactor/man-59` + `pbi_ref=MAN-59` | `refactor/man-59` | `docs/refactors/man-59` | `tracker_ref=MAN-59` |
| Rama 2 `pr_branch=feat/x` + `tracker_ref=AUT-100` | `feat/x` | `docs/features/x` | `pbi_ref=AUT-100` |
| Rama 1 EDA ya completa | sin cambio | sin cambio | sin cambio |
| PPR `branch_name=fix/…` persist vacío | sin cambio de rama | `docs/fixes/…` | según D6 |
| bug-fix / feature / refactor mínimos actuales | igual que hoy | igual que hoy | `tracker_ref` ya sembraba slug |

## Solución

### Ola 0 — oráculo en rojo (antes de mutar producto)

Tekton materializa `{persist_ref}/oracle-red.log` con evidencia **real**:

1. `fs_read` de `defaults.rs` (`process_label`, `task_slug`, bloque `branch_name` en blanco, tests actuales).
2. `fs_read` de `pull_request_review.rs` L27-28 y genoma PPR (inputs sin `branch_name`).
3. Tabla de Reproducción (Rama 2 `pbi_ref` → slug `None`; Rama 2 `tracker_ref` → `feat/` + `docs/features/`).
4. `sddia-qa run-cargo-test --json -- -p execute-process --lib core::defaults` → 3 passed; ausencia de `aut337_`.

Queda prohibido mutar `defaults.rs` hasta capturar ese rojo.

### L1 — Cascada de slug e hidratación de alias (AC-1, AC-4)

En `defaults.rs`:

1. Extender `task_slug` con D1 (`pr_branch` después de `branch_name`; `pbi_ref` opaco después de `tracker_ref`).
2. Helper `opaque_tracker_id`: trim no vacío, sin `/`, sin terminar en `.md`.
3. Al entrar en `apply_deterministic_process_defaults`, D6 sobre el objeto de inputs.

Vacuna: `apply_…("pull-request-review", {pr_branch, pbi_ref})` deja de producir slug `None`.

### L2 — Rama y persist tipados (AC-2, AC-3, AC-5)

1. Tras hidratar alias y calcular slug/label efectivo (D4).
2. D2: `branch_name` en blanco ← `pr_branch`.
3. Si sigue en blanco: síntesis D3.
4. Si `branch_name` ya venía: canonicalización D8.
5. `persist_ref` D5 usando la rama ya resuelta.

Reutilizar `has_work_branch_prefix` / `infer_persist_ref_from_branch` / `PersistKind` / `resolve_from_branch`. Prohibido hardcodear `docs/fixes` si Cúmulo/`PersistKind` ya exponen el root.

Vacunas: prefijos `fix/` `refactor/` `feat/` preservados; persist alineado al kind; Rama 1 con persist ya puesto no se reescribe.

### L3 — Vacunas y rebuild (AC-6)

| Vacuna | Oráculo |
|--------|---------|
| `aut337_ppr_rama2_pbi_ref_fills_slug_and_fix_branch` | PPR `{pr_branch:fix/aut-337, pbi_ref:AUT-337}` → `branch_name=fix/aut-337`, `persist_ref` bajo fixes, `tracker_ref=AUT-337` |
| `aut337_ppr_rama2_tracker_ref_does_not_synthesize_feat` | PPR `{pr_branch:fix/aut-337, tracker_ref:AUT-337}` → **no** `feat/aut-337`; persist ≠ `docs/features/aut-337` |
| `aut337_ppr_rama2_refactor_prefix_preserved` | `pr_branch=refactor/…` → rama `refactor/…` y persist refactors |
| `aut337_ppr_rama2_feat_prefix_preserved` | `pr_branch=feat/…` → rama `feat/…` y persist features |
| `aut337_ppr_blank_persist_follows_fix_branch` | `branch_name=fix/aut-337` persist vacío → persist fixes |
| `aut337_ppr_rama1_prefilled_anchors_unchanged` | persist y ramas ya puestos → idénticos tras defaults |
| `aut337_pbi_ref_path_not_used_as_slug` | `pbi_ref=docs/todos/pending/x.md` sin otras anclas → no inventa slug desde el path |
| regresión | `core::defaults` 3 tests actuales verdes |

Comandos (host autorizado; Cerbero MCP deniega `cargo` directo; `sddia-qa` ELF sí):

```text
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut337_
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib core::defaults
```

Rebuild KA-TOR-01:

```text
cargo build --manifest-path SddIA/Cargo.toml --workspace
cargo build --release --manifest-path SddIA/Cargo.toml --workspace
SddIA/target/release/sddia-qa verify-compiled-capsules --json
```

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | `task_slug` consume `pr_branch` y `pbi_ref` opaco. PPR Rama 2 `{pr_branch, pbi_ref}` produce slug no vacío. | Vacuna `aut337_ppr_rama2_pbi_ref_fills_slug_and_fix_branch`. Ola 0: slug `None`. |
| **AC-2** | `branch_name` vacío + `pr_branch=fix/…` → `branch_name` conserva `fix/` (igual `refactor/` y `feat/`). Cero síntesis `feat/<slug>` cuando `pr_branch` ya trae prefijo. | Vacunas `aut337_ppr_rama2_tracker_ref_does_not_synthesize_feat`, `aut337_ppr_rama2_refactor_prefix_preserved`, `aut337_ppr_rama2_feat_prefix_preserved`. Ola 0: `feat/aut-337`. |
| **AC-3** | `persist_ref` vacío en PPR de rama `fix/` resuelve bajo `docs/fixes/<slug>` (Cúmulo `fixPath`); `refactor/` → refactors; `feat/` → features. | Vacunas AC-2 + `aut337_ppr_blank_persist_follows_fix_branch`. Ola 0: `docs/features/aut-337`. |
| **AC-4** | `pbi_ref` opaco hidrata `tracker_ref` en blanco y viceversa. Path `pbi_ref` no se usa como slug ni se copia a `tracker_ref`. | Vacunas AC-1 y `aut337_pbi_ref_path_not_used_as_slug`. |
| **AC-5** | Anclas ya pobladas (Rama 1 EDA) no se reescriben. bug-fix/feature/refactor con `tracker_ref` mínimo siguen el comportamiento `ac2_*`. | Vacuna `aut337_ppr_rama1_prefilled_anchors_unchanged` + `core::defaults`. |
| **AC-6** | Vacunas `aut337_` verdes; rebuild `execute-process`; KA-TOR-01; cero `docs/todos/`; genoma PPR intacto. | `run-cargo-test` filtros D9; porcelain git-manager; `verify-compiled-capsules --json`. |

## Fuera de alcance

- Reescribir el mapeo Rama 1 EDA en `route_domain_core.rs` (ya copia `branch` a `pr_branch` y `branch_name`).
- Cambiar `resolve_pr_branch` ni handlers nativos PPR (`prep_branch`, handoff, triaje).
- Mutar genoma `pull-request-review.md` vía entity-manager.
- Canonicalizar prefijos ajenos al conjunto de trabajo (`docs/`, ramas libres) más allá de copiar `pr_branch` a `branch_name`.
- Backfill de workspaces PPR históricos.
- Hidratar `pbi_ref` desde markdown remoto (AUT-283 vive en `workspace_init`).
- Semillas Kaizen bajo `docs/todos/`.
- Reescribir `{persist}/_agent_handoff.md`.
- Bypass `SDDIA_SKIP_HOOKS` / `SDDIA_LAB_ALLOW_DIRTY` / `SDDIA_LAB_SKIP_DIFF_SEAL*`.

## Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/core/defaults.rs` | D1–D8 + vacunas `aut337_` |
| `docs/fixes/aut-337/` | `oracle-red.log` en Ola 0; resto en fases posteriores |

**Conservar:** `resolve_pr_branch`; mapeo EDA Rama 1; `infer_persist_ref_from_branch`; `ac2_defaults_*`; `set_if_blank`; DEFAULTABLE de `resolver.rs`; genoma PPR.

Sólo si la llamada a `infer_persist_ref_from_branch` exige visibilidad: reexport/`pub(crate)` ya existente en `eda_bus_topology` — no duplicar la tabla de prefijos.

## Impacto en Documentación

- `impacts_doc: false`. El contrato vivo es `defaults.rs` + genoma PPR (`pr_branch`) + esta spec.

## Remisiones

| Ítem | Destino |
|------|---------|
| Semilla | **AUT-337** |
| Defaults deterministas pre-validación | **MAN-59** / comentario `K-DEF` en `defaults.rs` |
| Persist refactor / inferencia por rama | **AUT-147** |
| `persist_ref` relativo | **AUT-235** |
| `tracker_ref` DEFAULTABLE | **AUT-288** |
| Prefijo → PersistKind | `cycle_persist::resolve_from_branch` |
| Tormenta binaria | `KA-TOR-01` |
| Oráculo primero | `KZ-PRM-01` / `features-documentation-pattern` |

## Nota canal Linear

Cuerpo del issue **AUT-337** no materializado vía adaptador Linear/MCP. Diseño anclado en semilla inyectada + `objectives.md` + evidencia de árbol + repro del algoritmo de defaults en Diseño.

## Veredicto Dedalo

`dedalo_verdict: ok` — blueprint mecanizable (talla S); handoff a Tekton vía `plan.md`.
