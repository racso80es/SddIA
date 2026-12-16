---
feature_name: aut-277
created: "2026-12-16"
process: bug-fix
phase: execution
branch_name: fix/aut-277
persist_ref: docs/fixes/aut-277
tracker_ref: AUT-277
execution_id: "66413468-237b-48ba-8399-65018a7e1e15"
agent: tekton
status: implemented
norm_ref: features-documentation-pattern
related:
  - AUT-244
---

# Implementation — AUT-277: aislar worktree AUT-244 de evolution en la rama activa

## Resumen

En `t_aut244_consecutive_evolution_write_single_commit` el worktree efímero se crea desde `origin/main`. El tip inicial no arrastra fichas `SddIA/evolution/<uuid>.md` ya commiteadas en la rama activa. El resto del test conserva la semántica AUT-244: probe, `wrote: true`, reintento `wrote: false` y una ficha nueva en `origin/main...HEAD`.

## Superficies

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/phase_capsules.rs` | `git worktree add -q <path> origin/main` y comentario AUT-277 |
| `docs/fixes/aut-277/` | `spec.md`, este doc, `execution.md` |

## Decisiones

- **D1:** base del worktree = `origin/main`. Si el ref falta, el `assert` existente falla cerrado. Sin fallback a `HEAD`.
- **D2:** el estímulo del test sigue creando la divergencia mínima dentro del worktree.
- **D3:** sin cambio en `capsule_evolution_write_before_digest` ni en otros `worktree add`.

## Reentrada

La fase Ejecución del runtime headless quedó bloqueada: el MCP de workspace apuntaba al caché 1×N y no al repo git. El diff L1 se aplicó en el piloto desde esta sesión.
