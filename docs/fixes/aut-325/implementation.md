---
feature_name: aut-325
created: "2026-12-22"
process: bug-fix
branch_name: fix/aut-325
persist_ref: docs/fixes/aut-325
tracker_ref: AUT-325
pbi_ref: AUT-325
execution_id: "f893bfe5-33ca-4245-be23-f584763fc945"
agent: tekton
---

# Implementation — AUT-325

## Cambios

| Área | Detalle |
|------|---------|
| Digest L1 | `RepoGitRevResolver` gana `persist_ref: Option<String>` y `for_persist(root, persist_ref)`. `new(root)` queda para grafo. `diff_digest` sin persist → `GitRevError::Graph` fail-closed. Con persist, delega en `diff_seal::recompute_digest_excluding_validacion` (mismo crate; el `use` cruzado `cycle_persist` ↔ `diff_seal` compiló). |
| Cableado | Inventario Ola 0: cero callers productivos de `RepoGitRevResolver::new`. Cápsula usa `RequestGit` / `FakeGitRevResolver` (D7 intacto). Vacunas construyen `for_persist`. |
| Reseal L1 | `reseal_validacion` lee raw, parte frontmatter/cuerpo con la frontera `---` / `\n---`, reinyecta claves fuera del conjunto tipado, actualiza sellos y emite `checks` en secuencia. Cuerpo Markdown original se conserva. Si el fichero falta: frontmatter canónico + cuerpo vacío (D6). |
| Vacunas | `aut325_repo_digest_*` en `execute-process`; `aut325_reseal_*` en `sw-cycle-persist`. Test legado `reseal_writes_canonical_sequence_and_seal` exige ausencia del cuerpo plantilla. |

## Inventario constructores (T2)

- `git_rev_resolver.rs`: definición + vacunas.
- `cycle_persist/mod.rs`: `pub use` únicamente.
- `resolve.rs`: helpers reciben `&dyn GitRevResolverPort`; no instancian el adaptador.
- Cápsula `sw-cycle-persist`: `RequestGit` / fake; no `RepoGitRevResolver`.
- `RepoGitRevResolver::new` productivo para digest: ninguno en HEAD.

## Fuera de alcance (respetado)

Firma de `GitRevResolverPort`, `diff_seal.rs` SSOT, `sddia-core`, `sddia-io`, `lancedb-memory-adapter`, `docs/todos/`, `_agent_handoff.md`.

## Oráculos

Ver `oracle-red.log` (Ola 0) y `oracle-green.log` (tests verdes; rebuild release `NO EJECUTADO` / `Shell Rejected`).
