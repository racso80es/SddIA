---
feature_name: aut-281
created: "2026-12-17"
process: bug-fix
phase: execution
branch_name: fix/aut-281
persist_ref: docs/fixes/aut-281
tracker_ref: AUT-281
execution_id: "6b4ddc7e-17f8-4d34-a0ae-3d70563344ca"
agent: tekton
status: implemented
norm_ref: features-documentation-pattern
related:
  - AUT-186
  - AUT-273
  - AUT-187
  - AUT-261
  - AUT-264
---

# Implementation — AUT-281: recycle post-merge sella cápsulas fuera de LIVE_ORGANS

## Resumen

El recycle post-`accept-pr` deja el gate exclusivo `merge_touches_live_organs` y calcula targets con impacto directo + cierre path inverso + fan-out de manifiesto. El inventario sellable une `.md` ∪ `LIVE_ORGANS` ∪ bins descubiertos por `[package] name` bajo `SCAN_ROOTS`, de modo que KA-TOR-01 deja de exigir seal manual tras merges en crates compartidos.

## Superficies

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/capsule_paths.rs` | `SCAN_ROOTS`; `discover_binary_crates` por `[package] name`; `locate_capsule_crate_dir` / digest consultan el mapa antes del fallback clase/nombre. |
| `SddIA/engine/execute-process/src/engine/capsule_seal.rs` | `inventory_sealable_capsules` (unión deduplicada; `crate_dir` del scan gana); vacunas T1–T2. |
| `SddIA/engine/execute-process/src/engine/runtime_recycle.rs` | `compute_recycle_targets` + build/seal selectivo; `target_count` / `targets_sample`; restart solo con intersección `SYSTEMD_DAEMON_ORGANS`; vacunas T3–T4. |
| `docs/fixes/aut-281/` | `spec.md`, `oracle-red.log`, `oracle-green.log`, este doc, `execution.md`. |

## Decisiones

- **D1:** SSOT de nombres = `[package] name`; inventario ampliado es prerequisito de recycle.
- **D2:** `run_batch` con `names: targets`, `write_genome: false`, `write_witness: true`; sin `--workspace`.
- **D3:** `SddIA/Cargo.toml` / `Cargo.lock` → fan-out a ELF `release` presentes; inventario completo si falta testigo.
- **D4:** sin ampliar `LIVE_ORGANS` ni unidades systemd.
- **D5–D6:** alcance limitado a las tres superficies; semántica AUT-186 D4 (`names` explícitos sin expansión) intacta.

## Vacunas

| ID | Ubicación |
|----|-----------|
| T1 | `capsule_seal::tests::aut281_t1_inventory_discovers_orphan_and_renamed_package` |
| T2 | `capsule_seal::tests::aut281_t2_inverse_deps_add_non_live_consumers` |
| T3 | `runtime_recycle::tests::aut281_t3_leaf_and_transitive_without_live_organs` |
| T4 | `runtime_recycle::tests::aut281_t4_manifest_fanout_release_elf` |
