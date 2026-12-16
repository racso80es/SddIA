---
feature_name: aut-277
created: "2026-12-16"
process: bug-fix
phase: design
branch_name: fix/aut-277
persist_ref: docs/fixes/aut-277
tracker_ref: AUT-277
execution_id: "66413468-237b-48ba-8399-65018a7e1e15"
priority: high
effort_est: S
value_class: HIGIENE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-244
  - AUT-213
---

# Spec — AUT-277: aislar `t_aut244_consecutive_evolution_write_single_commit` de fichas evolution en la rama activa

Entrada: `objectives.md` (misión truncada en frontmatter/cuerpo) + semilla orquestador (criterio de cierre completo).
Fix quirúrgico en harness de test. **No** se emite `plan.md`: sin blueprint genómico ni mutación de proceso; este `spec.md` es contrato suficiente para Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — `persist_ref` / `execution_id` / `branch_name` / proceso alineados; misión cortada en «Si la r» (completar con semilla) |
| Semilla orquestador | OK — fallo, anclas L3486 / L3538–L3542 / L3556–L3560, criterio: worktree desde `origin/main` |
| Código vivo | OK — `phase_capsules.rs` test `t_aut244_consecutive_evolution_write_single_commit` (~L3472–L3618); `capsule_evolution_write_before_digest` (~L763–886) |
| Precedente AUT-244 | OK — el test valida idempotencia DCC (`wrote:true` → reintento `wrote:false` + 1 ficha en `origin/main...HEAD`) |
| `plan.md` | **No emitido** — un touchpoint de harness; sin L-olas de producto |

Nota MCP 1×N: `fs_*` del `sddia-workspace-server` materializa bajo el `project_root` del piloto (cwd Core / cache workspace). `objectives.md` vive en instance-root `docs/fixes/aut-277/`; este `spec.md` se escribe vía MCP en el mismo `persist_ref` relativo. Runtime/PPR proyecta PersistKind::Fix — no editar `_agent_handoff.md`.

## Problema

`t_aut244_consecutive_evolution_write_single_commit` falla al correr `cargo test --lib` (paquete `execute-process`) en **cualquier rama de trabajo** que ya tenga una ficha `SddIA/evolution/<uuid>.md` commiteada en el rango `origin/main...HEAD`.

Secuencia actual:

1. `git worktree add -q <path> HEAD` (L3486) — el worktree efímero **hereda** el tip de la rama activa, incluidas fichas evolution ya en el historial respecto a `origin/main`.
2. El test mide `git diff --name-only origin/main...HEAD -- SddIA/evolution/` (L3538–L3542).
3. `capsule_evolution_write_before_digest` ve el material ya cubierto → `evolution_write_is_noop` → `wrote: false` (mensaje idempotent/skipped).
4. Falla `assert_eq!(entry1["wrote"], Some(true))` (L3556–L3560).

En `main` limpio (sin fichas evolution en el rango) el test pasa; el rojo es **contaminación del harness**, no regresión del producto AUT-244.

## Reproducción (locked)

```text
# En rama con ≥1 SddIA/evolution/<uuid>.md en origin/main...HEAD:
sddia-qa run-cargo-test -- -p execute-process --lib \
  t_aut244_consecutive_evolution_write_single_commit
# Esperado (rojo): assert wrote==true falla; entry1 wrote:false idempotent
```

Contraste:

```text
# En main (sin ficha evolution en el rango) — verde preexistente del mismo test
sddia-qa run-cargo-test -- -p execute-process --lib \
  t_aut244_consecutive_evolution_write_single_commit
```

Ola 0: capturar salida del rojo en rama contaminada → `{persist_ref}/oracle-red.log` **antes** del parche (KZ-PRM-01).

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Base del worktree | L3486 ancla en `HEAD` de la rama del desarrollador/CI, no en un tip limpio respecto a evolution. |
| Oráculo del test | L3538–L3542 y asserts asumen que `records_before` no incluye fichas ajenas al estímulo del test; con `HEAD` contaminado, `records_before` ya tiene material y la 1ª pasada es no-op. |
| Producto | `capsule_evolution_write_before_digest` + idempotencia AUT-244 son correctos: no-op cuando el rango ya cubre el material. El defecto es del **aislamiento del test**. |

```text
rama activa: origin/main...HEAD ⊇ SddIA/evolution/<uuid>.md
  → worktree add … HEAD
  → evo_records(before) ≠ []
  → evolution-write idempotent → wrote:false
  → assert wrote==true ✗
```

## Directrices (D1–D3)

| ID | Decisión |
|----|----------|
| **D1** | Crear el worktree del test AUT-244 desde **`origin/main`** (no `HEAD`), para que el tip inicial no arrastre fichas evolution de la rama activa. |
| **D2** | Tras el `worktree add`, el test sigue commiteando el probe y ejercitando evolution-write sobre ese worktree; `origin/main...HEAD` dentro del wt solo refleja commits del estímulo. |
| **D3** | Alcance = este test (y comentario AUT-277). No rediseñar `capsule_evolution_write_before_digest`. Otros harnesses con `worktree add … HEAD` (T-AUTO-1 / CA12) quedan **fuera** salvo rojo demostrado en Ola 0/1 — señal Kaizen vía Cúmulo si aplica. |

## Solución

### L1 — Base del worktree (AC-1, AC-2)

En `t_aut244_consecutive_evolution_write_single_commit` (~L3486):

```text
# Antes
git worktree add -q <path> HEAD

# Después
git worktree add -q <path> origin/main
```

Requisitos:

- `origin/main` debe resolverse en el repo bajo test (mismo supuesto que el diff L3538 ya usa).
- Si el ref no existiera, fail-closed del `assert!(…success())` existente es aceptable; no inventar fallback a `HEAD` (reintroduciría el bug).
- Comentario breve en el test: aislamiento AUT-277 (no heredar evolution de la rama activa).

Resto del test **sin cambio de semántica**: probe + commit, `entry1.wrote == true`, reintento `wrote == false`, un solo commit «materializar evolution», exactamente una ficha nueva en el rango.

### L2 — Verificación dual (AC-3)

Oráculo de cierre (manual o script de ejecución Tekton; no exige segundo test salvo que Tekton prefiera vacuna `aut277_*`):

1. En tip equivalente a `main` (sin evolution en rango): test verde.
2. En rama con ficha `SddIA/evolution/<uuid>.md` ya commiteada respecto a `origin/main`: **mismo** test verde tras L1.

Vacuna opcional (no bloquea diseño): helper/test `aut277_*` que monte un tip con evolution previa en el repo host y demuestre que el worktree desde `origin/main` aún obtiene `wrote:true` — solo si el coste de fixture es bajo; preferir verificación dual en execution.md.

### L3 — Ola 0 / higiene

| Gate | Criterio |
|------|----------|
| Ola 0 | `oracle-red.log` con fallo pre-fix en rama contaminada |
| Tests | `t_aut244_consecutive_evolution_write_single_commit` verde en ambos escenarios (AC-3) |
| Genoma | **0** mutación Forja / procesos / agents |
| Producto | **0** cambio en `capsule_evolution_write_before_digest` salvo que un rojo demuestre necesidad (entonces fracture / nuevo fix) |

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | El worktree efímero del test se crea desde `origin/main`, no desde `HEAD`. | Diff del test L3486; inspección código |
| **AC-2** | Primera pasada materializa (`wrote: true`); reintento idempotente (`wrote: false`); una ficha nueva en `origin/main...HEAD -- SddIA/evolution/`. | `sddia-qa run-cargo-test -- -p execute-process --lib t_aut244_consecutive_evolution_write_single_commit` |
| **AC-3** | El test pasa en `main` **y** en una rama que ya contiene `SddIA/evolution/<uuid>.md` commiteada en el rango. | Misma invocación QA en ambos tips; log en `execution.md` / validacion |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/phase_capsules.rs` | En `t_aut244_consecutive_evolution_write_single_commit`: `worktree add … origin/main` + comentario AUT-277 |
| `docs/fixes/aut-277/` | `implementation.md` / `execution.md` / `validacion.md` en fases posteriores; `oracle-red.log` en Ola 0 |

## Fuera de alcance

- Cambiar semántica de idempotencia / auto-seal evolution (AUT-244 / AUT-213).
- Migrar masivamente otros `worktree add … HEAD` sin evidencia de rojo.
- Genoma / Forja / seeds `docs/todos/` (solo Cúmulo / `Kaizen_Alert_Required`).
- Editar `{persist}/_agent_handoff.md` (runtime).

## Riesgos / no-regresión

- `origin/main` ausente o desactualizado en el clone → el `worktree add` falla; el test ya exige ese ref para el diff. No silenciar con fallback a `HEAD`.
- Worktree desde `origin/main` mientras la rama activa tiene commits no en main: correcto para aislamiento; el probe commit local del wt sigue creando divergencia mínima para el estímulo.
- Symlink `SddIA/target` → host: sin cambio; sigue siendo requisito del harness.

## Dependencias

| Ítem | Relación |
|------|----------|
| AUT-244 | Test bajo reparación; contrato de idempotencia intacto |
| `sddia-qa` debug bin | Skip/guard existente si no está compilado |
| skill:git-manager | Solo en producto; el test sigue usando `Command::new("git")` en harness (patrón preexistente) |

## Entrega Dedalo

| Artefacto | Acción |
|-----------|--------|
| `docs/fixes/aut-277/spec.md` | **Materializado** (este documento) |
| `docs/fixes/aut-277/plan.md` | **No emitido** (sin blueprint) |
| Veredicto diseño | **ok** — listo para Tekton (Implementación) |
