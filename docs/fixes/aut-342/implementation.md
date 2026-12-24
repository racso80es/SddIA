---
feature_name: aut-342
created: "2026-12-24"
process: bug-fix
phase: execution
branch_name: fix/aut-342
persist_ref: docs/fixes/aut-342
tracker_ref: AUT-342
pbi_ref: AUT-342
execution_id: "807066a3-3245-4fd4-9851-7918415d2f36"
agent: tekton
---

# Implementation — AUT-342

Higiene tests-only en `execute-process` (`#[cfg(test)]`). Cero deps nuevas. Cero mutación de `sddia-io` / `lancedb-memory-adapter` / `capability_di_resolver` / git-manager.

## T1 — DI thought-graph en TempDir (AC-1, AC-2)

Archivo: `SddIA/engine/execute-process/src/engine/handlers/aiua_stimulus.rs` (`mod tests`).

- Helper `seed_capability_bindings(repo)` copia `CARGO_MANIFEST_DIR/../../../SddIA/core/capability-bindings.md` → `repo/SddIA/core/capability-bindings.md` (mismo ancla relativa que los overlays de clase de evento).
- Los cuatro tests que invocan thought-graph (`lab_mock_empty_memories_yields_duration_and_thought_id`, `lab_mock_overlay_intent_dispatches_domain_without_tqm`, `lab_mock_overlay_delegar_habito_does_not_join_ingest`, `lab_rate_limited_primary_falls_back_to_gemini`) declaran `"capability_di": {"bindings": "SddIA/core/capability-bindings.md"}` y llaman al helper tras `create_dir_all(.../SddIA/core)`.
- Conservados: early-return si falta ELF debug; asserts de latido/overlay/fallback; Cúmulo mínimo en `invoke_aiua_core_*`.
- Sin `SDDIA_MEMORY_PROVIDER`, skip DI, `#[ignore]` ni literal productivo de adapter.

Al iniciar Tekton este T1 ya estaba en el working tree; se verificó contra spec D1–D5 y el oráculo `--lib aiua_stimulus::tests`.

## T2 — identidad git sin mutar config compartida (AC-3, AC-4)

Archivo: `SddIA/engine/execute-process/src/engine/phase_capsules.rs` (`evolution_write_before_digest_auto_seal_tests`).

- Retirados los bloques `git config user.name` / `git config user.email` de `t_auto_1` y del gemelo `t_aut244`.
- Commits probe conservan `git -c user.email=… -c user.name=…` (patrón CA12).
- Guard RAII `LabGitIdentityGuard`: inyecta `GIT_AUTHOR_NAME`, `GIT_AUTHOR_EMAIL`, `GIT_COMMITTER_NAME`, `GIT_COMMITTER_EMAIL` y restaura en `Drop`. Vive bajo `env_lock` en ambos tests, cubriendo el commit `skill:git-manager` (`commit -m` sin `-c`).

Al iniciar Tekton, D6/D7 estaban parciales (t_auto_1 ya sin `git config`; t_aut244 aún fugaba). D8 no existía: la suite auto-seal fallaba con `Author identity unknown` al desaparecer `[user]` del repo. Tekton materializó D8.

## P7

Diff de producto limitado a tests de los dos `.rs` citados. `Cargo.toml` de execute-process sin delta. Cero `docs/todos/`.
