---
feature_name: aut-235-workspace-init-objectives-relative-persist
created: "2026-12-13"
process: bug-fix
phase: design
branch_name: fix/aut-235-workspace-init-objectives-relative-persist
persist_ref: docs/fixes/aut-235-workspace-init-objectives-relative-persist
tracker_ref: AUT-235
execution_id: "19ee795b-a5d3-4add-a3ab-d396dd16d5be"
priority: high
effort_est: S
value_class: FRICCION
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
---

# Spec — AUT-235: `persist_ref` relativo tras `anchor_persist` en `workspace_init`

Entrada: `objectives.md` + semilla orquestador (fuga path de host en frontmatter / salidas documentales).
Fix quirúrgico en handler nativo `workspace_init`. **No** se emite `plan.md`: sin blueprint genómico ni mutación de proceso; este `spec.md` es contrato suficiente para Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión / `persist_ref` / `execution_id` / rama alineados |
| Semilla orquestador (síntoma DA-2 path host + oráculo `--lib`) | OK |
| Código vivo | OK — `workspace_init.rs` L473–722, `project_binding::anchor_persist` L411–424, `diff_seal::normalize_persist_ref_relative` L251–261 |
| `plan.md` | **No emitido** — fix de handler existente; sin blueprint de proceso nuevo |

## Problema

Tras `project_binding::bind` exitoso (`project_slug` presente), `workspace_init::run` ancla `persist_ref` con `anchor_persist(project_root, persist_ref)` y **reescribe** la variable `persist_ref` con el `PathBuf` absoluto del host (`to_string_lossy`). Ese valor absoluto se:

1. Inyecta en el frontmatter de `objectives.md` (`persist_ref: /home/…/docs/fixes/…`).
2. Devuelve en el JSON de salida del handler (`out.persist_ref`).
3. Propaga a consumidores que tratan `state.workspace.persist_ref` / inputs como literal documental.

`persist_scope` (dirty-worktree) ya se deriva con `strip_prefix(project_root)` → relativo; la inconsistencia es que el **nombre documental** `persist_ref` queda absoluto mientras el scope implícito es relativo. Fuga de path de host en artefacto versionado (higiene aduanal Argos / semilla «fuga DA-2»).

Sin `project_slug` → `bind` = `None` → `persist_ref` permanece relativo (rama no afectada). El defecto se manifiesta en Core-self con slug auto-inyectado o en clientes con `project_slug` explícito.

## Reproducción (locked)

1. Repo con índice `.SddIA/projects/<slug>.md` y `project_root` resoluble (Core `project_root: .` o cliente absoluto).
2. `workspace_init::run` con `project_slug`, `persist_ref: docs/fixes/<slug-task>`, `SDDIA_LAB_SKIP_GIT=1` (lab).
3. Leer `{persist}/objectives.md` frontmatter → `persist_ref` empieza por `/` (host).
4. `out["persist_ref"]` del JSON del handler → misma ruta absoluta.

Ancla de código (árbol actual):

```text
persist_ref (relativo inputs)
  → bind(Some) → anchor_persist(project_root, persist_ref) → PathBuf absoluto
  → persist_ref = path.to_string_lossy()          // L488–490  ★ FUGA
  → persist_scope = strip_prefix → relativo       // L507–515  (correcto)
  → objectives_body: "persist_ref: {persist_ref}" // L661–662  ★ DOC HOST
  → Ok(json!({ "persist_ref": persist_ref, … }))  // L712       ★ OUT HOST
```

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Ancla FS | `anchor_persist` **debe** devolver path absoluto bajo `project_root` (gate `PROJECT_SCOPE_ESCAPE`). Correcto para I/O. |
| Reasignación | L488–490 sustituye el literal lógico relativo por el absoluto anclado. |
| Documental | Frontmatter y JSON reutilizan esa misma variable sin re-relativizar a `project_root` / repo. |
| Contraste | `diff_seal::normalize_persist_ref_relative` ya normaliza absolutos→relativos para PPR/DCC; `workspace_init` **no** lo aplica a su salida documental. |
| Rama absoluta FS | L665–677 escribe por path absoluto y solo relativiza `objectives_path` vía `strip_prefix(repo)`; el **cuerpo** ya lleva el absoluto. |

## Directrices (D1–D4)

| ID | Decisión |
|----|----------|
| **D1** | Tras `anchor_persist` exitoso: conservar path absoluto solo como **efímero de FS** (si hace falta). El `persist_ref` lógico / documental / JSON = ruta **relativa a `project_root`** (`strip_prefix`), con separadores `/`. Sin `bound`: si el input ya es absoluto bajo `repo`, normalizar con la misma doctrina que `normalize_persist_ref_relative(repo, …)`; si ya es relativo, conservar (trim `./`). |
| **D2** | Frontmatter `objectives.md` y `out.persist_ref` **nunca** contienen prefijo de host absoluto. `out.project_root` puede seguir absoluto (metadato runtime, no artefacto de ciclo). `persist_scope` / dirty-gate operan sobre el relativo lógico. |
| **D3** | Preferir siempre el brazo `PersistRef::parse_existing` + `RepoArtifactFs` / `cycle_persist` para materializar `objectives.md` cuando el lógico es relativo canónico. No ampliar semántica de `anchor_persist` (sigue devolviendo absoluto). |
| **D4** | Vacunas `#[cfg(test)]` en `workspace_init` (prefijo `aut235_`). Oráculo: `sddia-qa run-cargo-test -- -p execute-process --lib aut235`. Ola 0: `oracle-red.log` bajo `persist_ref` antes del cambio productivo. |

## Solución

### L1 — Separar ancla FS vs literal documental (AC-1, AC-2)

En `workspace_init::run`, reemplazar el bloque L488–515 por patrón equivalente:

```text
let persist_logical = /* relativo canónico desde inputs o PersistRef::canonical */;

let (persist_ref, persist_abs_opt) = if let Some(project) = &bound {
  let abs = anchor_persist(&project.project_root, &persist_logical)?;
  let rel = abs.strip_prefix(&project.project_root)
    .map(|p| p.to_string_lossy().replace('\\', "/"))
    .unwrap_or_else(|_| persist_logical.clone());
  (rel, Some(abs))
} else {
  let rel = diff_seal::normalize_persist_ref_relative(repo, &persist_logical);
  (rel, None)
};

let persist_scope = persist_ref.clone();
```

- Materializar `objectives.md` con `persist_ref` **relativo** en el body.
- JSON `persist_ref`: relativo.
- Si se necesita create_dir por abs: usar `persist_abs_opt` / `project_root.join(&persist_ref)`; no reintroducir abs en strings documentales.

Reutilizar `crate::engine::diff_seal::normalize_persist_ref_relative` en la rama sin bind (evitar helper duplicado). En rama con bind, `strip_prefix(project_root)` es la fuente de verdad (cliente fuera del árbol Core).

### L2 — Vacunas (AC-3 + Ola 0)

| ID | Estímulo | Expectativa |
|----|----------|-------------|
| **T-BOUND-1** | Temp repo + índice `project_slug` (layout tipo `project_binding::tests::layout`) + `run(..., bug-fix)` con `SDDIA_LAB_SKIP_GIT=1` | `out["persist_ref"]` relativo; **no** `starts_with('/')` ni contiene el absolutizado de `project_root` como prefijo string del valor; `objectives.md` frontmatter `persist_ref:` = mismo relativo |
| **T-UNBOUND-1** | Sin `project_slug` (tests actuales) | `persist_ref` relativo; regresión verde |
| **T-ABS-IN-1** (opc.) | Input `persist_ref` absoluto bajo `project_root` con bind | salida documental relativa vía strip |

Nombres sugeridos: `aut235_persist_ref_relative_with_project_binding`, `aut235_persist_ref_relative_without_binding`.

**Ola 0 (KZ-PRM-01):** capturar rojo del filtro `aut235` **antes** del parche productivo:

```text
sddia-qa run-cargo-test -- -p execute-process --lib aut235
```

Log → `docs/fixes/aut-235-workspace-init-objectives-relative-persist/oracle-red.log`.

### L3 — Higiene de entrega

| Gate | Criterio |
|------|----------|
| Tests | `0` fallos filtro `aut235` + suite `workspace_init` no rota |
| DA-2 path host | Diff de `objectives.md` generados en tests / entrega: **0** rutas `/home/…` u otras absolutas en `persist_ref:` |
| Genoma | **0** mutación Forja (`process/`, `agents/`, `norms/`, …) |
| Alcance | Solo `workspace_init.rs` (+ tests); **no** cambiar firma de `anchor_persist` |

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | Con `project_binding` activo, `objectives.md` materializado por `workspace_init` declara `persist_ref` **relativo** al `project_root` (sin path absoluto de host). | T-BOUND-1 (parse frontmatter) |
| **AC-2** | `out.persist_ref` del handler es el mismo literal relativo; `persist_scope` / dirty-gate siguen acotando al scope lógico. | T-BOUND-1 assert JSON + no regresión dirty tests existentes |
| **AC-3** | Vacunas `aut235_*` verdes vía `sddia-qa run-cargo-test -- -p execute-process --lib aut235`; `0` fugas absolutas en superficies documentales del fix. | comando QA + asserts path |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/workspace_init.rs` | Tras `anchor_persist`, re-relativizar `persist_ref` documental; tests `aut235_*` |
| `SddIA/engine/execute-process/src/engine/project_binding.rs` | **Sin cambio** de `anchor_persist` (contrato FS intacto); reutilizar helpers de test layout si hace falta vía API pública / duplicar mínimo en `workspace_init` tests |
| `SddIA/engine/execute-process/src/engine/diff_seal.rs` | **Sin cambio** obligatorio — solo **usar** `normalize_persist_ref_relative` desde `workspace_init` |
| `SddIA/engine/execute-process/src/engine/agent_runtime.rs` | **Fuera de alcance** — `resolve_persist_dir_for_guard` ya re-ancla relativos; se beneficia si el state deja de guardar absolutos |
| `docs/fixes/aut-235-workspace-init-objectives-relative-persist/` | `implementation.md` / `execution.md` / `validacion.md` en fases posteriores; `oracle-red.log` en Ola 0 |

## Fuera de alcance

- Mutar `anchor_persist` para devolver relativo (rompería callers que esperan abs FS).
- Reescribir `agent_runtime` / PPR / DCC (ya tienen normalizers).
- Remediar en masa `objectives.md` históricos con absolutos (solo garantizar escrituras nuevas; upsert de `execution_id` no está obligado a reescribir `persist_ref` salvo que Tekton lo añada como mejora fail-soft documentada).
- Semillas bajo `docs/todos/` (tracker Linear; solo Cúmulo / Kaizen_Alert).
- Forja genómica / `entity-manager`.

## Riesgos / no-regresión

- Cliente con `project_root` ≠ repo Core: relativo debe ser a **project_root**, no a Core `repo` (si no, `strip_prefix(repo)` falla y reintroduce abs).
- `PersistRef::parse_existing` exige forma canónica `docs/{features\|fixes\|…}/…`; el relativo post-strip debe seguir siendo parseable.
- Tests lab con `SDDIA_LAB_SKIP_GIT=1` suficientes para AC path; no exigir git-manager en vacunas AUT-235.
- No castrar dirty-worktree: `persist_scope` debe seguir siendo el relativo bajo el git_root del proyecto.

## Dependencias

| Ítem | Relación |
|------|----------|
| `diff_seal::normalize_persist_ref_relative` | reutilizar (PPR/DCC) |
| `project_binding::anchor_persist` | gate FS inalterado |
| AUT-97 / project_binding | contexto bind / Core `project_root: .` |

## Remisiones

| Ítem | Destino |
|------|---------|
| Semilla | AUT-235 / fuga path host en `objectives.md` |
| Fuga | `workspace_init.rs` L488–490, L661–662, L712 |
| Ancla | `project_binding.rs` L411–424 |
| Normalizer existente | `diff_seal.rs` L251–261 |
| Oráculo | `sddia-qa run-cargo-test -- -p execute-process --lib aut235` |

## Nota blueprint

No se emite `plan.md`: cambio acotado a relativización post-ancla + vacunas en `workspace_init.rs`. Contrato completo (Ola 0/1, L1–L3, AC-1..3) en este `spec.md`.
