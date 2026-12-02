---
feature_name: man-61-sw-cycle-persist-ola-2a
created: "2026-12-02"
process: refactorization
branch_name: refactor/man-61-sw-cycle-persist-ola-2a
persist_ref: docs/refactors/man-61-sw-cycle-persist-ola-2a
tracker_ref: MAN-61
document_id: PBI-SW-PERSIST-CLIENTS-MIGRATION
execution_id: "6173c339-6fce-49a0-844d-12399f06037e"
agent: tekton
phase: ejecucion
norm_ref: features-documentation-pattern
---

# Implementation — man-61-sw-cycle-persist-ola-2a (MAN-61 / Ola 2A)

## Resumen de cambios

- **AC-1 (literales de prefijo):** Bloque A (21 paths) sin `docs/features|fixes|refactors|refactor` (Grep: 0 por fichero). Sustituidos por `PersistRef::canonical(PersistKind::…, slug).as_relative_path()`, `PersistKind::X.canonical_root()`, `cycle_persist::persist_kind_roots()` y `PersistRef::parse_existing`.
- **diff_seal.rs:** tests con helpers locales `feat/fix/art/val`; helpers productivos (`persist_ref_is_lab_fixture`, `list_persist_refs_with_validacion`, `persist_ref_from_docs_path`, `persist_refs_touched_in_range`) ya sobre `PersistRef`.
- **parental_close_gate.rs:** `looks_like_persist_path` → `PersistRef::parse_existing` (acepta alias singular); `scan_persist_for_issue` itera `persist_kind_roots()`.
- **pull_request_review.rs / route_domain_core.rs:** fallback `PersistKind::Feature.canonical_root()` en vez de literal.
- **reseal_diff_validacion.rs / verify_diff_digest.rs:** `--head` (o `rev-parse HEAD` resuelto) pasa por `GitSha40::parse`; `HEAD`, SHA corto o no-hex se rechazan con exit 1. `--branch` sigue siendo nombre de rama.
- **sddia-qa:** `gate_allowlist_ratchet` (raíces vía `PersistKind`), `gate_evolution`, `migrate_evolution_history` (`default_manifest_rel`), `iota_ci_smoke` (`fixture_rel`).
- **Hooks/scripts:** `hook_common.sh::resolve_persist_ref` invoca la cápsula `sw-cycle-persist` (op `resolve_persist_ref`), con fallback en disco que ahora cubre `refactors` y el alias singular derivado del kind (sin literal). `pre_push_gate.sh` ya delega (sin cambios). `test-linear-todos-intake-gate.sh` construye la ruta vía cápsula o `cumulo.paths.json`.
- **Fixture `d8310429-accept-pr-seal-hygiene.json`:** `error_trace` con `<persist_ref>` en lugar del prefijo; `fracture_family` histórico intacto (no consumido por código).

## Mapa de adapters

| Puerto (`sw-cycle-persist`) | Adapter | Ubicación |
|-----------------------------|---------|-----------|
| `ArtifactFsPort` | `RepoArtifactFs` | `engine/cycle_persist/repo_artifact_fs.rs` |
| `GitRevResolverPort` | `RepoGitRevResolver` | `engine/cycle_persist/git_rev_resolver.rs` |
| Store L3 | `SwCyclePersistStoreAdapter` | `engine/cycle_persist/store_adapter.rs` |
| Resolución / roots | `resolve_cycle_persist_ref`, `resolve_from_branch`, `persist_kind_roots` | `engine/cycle_persist/resolve.rs` |
| Cápsula L2 (bash) | `sw-cycle-persist` JSON stdin/stdout | `hook_common.sh`, `test-linear-todos-intake-gate.sh` |

## Veredicto parcial

**`blocked`** — Shell bloqueado: sin `cargo build/test`. Cambios no compilados; riesgos principales: inferencia de tipos (`&String`/`&str`) en tests de `diff_seal.rs`, lifetimes de temporales en `.args([...])`.

No logrado / diferido:
- `parental_close_gate::open_acs_from_objectives` conserva parser AC ad-hoc (equivalencia semántica con `check_open_acs` no verificable sin tests).
- `done_gate` no migrado a `SwCyclePersistStoreAdapter` (no cabe sin compilar).
- `_tekton_write_probe.txt` no borrado (Delete rechazado).
