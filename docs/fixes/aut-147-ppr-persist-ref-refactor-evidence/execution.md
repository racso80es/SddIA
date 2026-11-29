---
feature_name: aut-147-ppr-persist-ref-refactor-evidence
created: "2026-11-29"
process: bug-fix
branch_name: fix/aut-147-ppr-persist-ref-refactor-evidence
persist_ref: docs/fixes/aut-147-ppr-persist-ref-refactor-evidence
pbi_ref: AUT-147
tracker_ref: AUT-147
execution_id: "0dc13d72-9da3-4570-a92d-77d14ae7c03b"
---

# Ejecución — AUT-147

1. Paso 0: `main` = `origin/main` = `35fe094183eac22a3484f153ce74861a7e107916`. `stash@{0}` = `402a4283df0689378ca4f24589cc73a5ff9d4e28`. Worktree limpio. Sin PPR/accept-pr en vuelo.
2. `cargo build -p execute-process --release` y `execute-process --seal-capsules` (`write_genome: false`, `write_witness: true`). Testigo `source_sha256` `sha256:e3b00e66329b4426382939bc246d021ac04881d564b7728731dbafbbb9e648b9`. ELF resellado. `sddia-qa verify-compiled-capsules`: sin `source_drift` ni `elf_drift` para `execute-process`.
3. `fetch_issue` AUT-147 (`Backlog`, padre AUT-131). Premisas contrastadas en `35fe0941`: los cinco defectos siguen en el código.
4. `SDDIA_ALLOW_STALE_RUNTIME=0 ./sddia-run.sh --process bug-fix` — primer intento `PROVIDER_UNAVAILABLE` (spawn headless sin binario en el sandbox). Reintento único `SDDIA_AGENT_RELAY_IDE=1`. `execution_id` `0dc13d72-9da3-4570-a92d-77d14ae7c03b`. Diseño `simulated`. Fases posteriores `skipped` (`prior_agent_phase_not_executed`).
5. Materialización IDE de AC1–AC5 y anexo `.SddIA`. `entity-manager` update de `git-manager.md` (`handoff_hash_signature_new` `sha256:896317fb9ca4d5479773a4928a6f58119bb31e9b60315be5064802c3c2ce8930`).
6. Tests `aut147_*` 5/5. `python3 -m unittest test_kalma2_runtime_timeout` 17/17. Suite `cargo test -p execute-process --lib`: 979 passed; 4 fallos de lock redb en paralelo (verdes en serie) y 2 rojos ya presentes en `35fe0941` (`ac18_linear_in_review_rejects`, `split_md_frontmatter_preserves_capability_taxonomy_catalog`). `run-dcc-pre-pr-validation-suite.sh` en verde (41 tests `delivery_close::`). `gate-evolution` `EVOL_OK`. `gate-entity-no-anemia` `violation_count: 0`.
