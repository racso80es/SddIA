---
feature_name: aut-213-dcc-evol-auto-seal
created: "2026-12-09"
process: bug-fix
phase: execution
branch_name: fix/aut-213-dcc-evol-auto-seal
persist_ref: docs/fixes/aut-213-dcc-evol-auto-seal
document_id: PBI-CORE-DCC-EVOL-AUTO-SEAL
tracker_ref: AUT-213
execution_id: "dbc4baff-481d-4974-a719-b1e7e8a3bcf3"
agent: tekton
---

# Implementation — AUT-213 DCC evolution auto-seal

## Cambios

### L1 — Escape YAML (`AC-1`)

- `SddIA/skills/sddia-evolution-register/src/lib.rs`
  - `yaml_escape_double_quoted` (`\\`, `\"`, `\n`, `\r`, `\t`, controls → `\uXXXX`)
  - `render_detail` usa `esc` en `descripcion_breve` y H1 humano (`h1_from_desc`, primera línea)
  - `relacionado` también pasa por el mismo escape
- Vacunas `t_yaml_1..4` + `serde_yaml` en `[dev-dependencies]`

### L2 — Auto-materializar (`AC-2`)

- `SddIA/engine/execute-process/src/engine/phase_capsules.rs`
  - `capsule_evolution_write_before_digest`:
    - intent explícito (`evolution_intent_file` / state) → `--request-file`
    - sin intent + `source_process` ∈ {feature, bug-fix, refactorization} → intent sintético stdin
    - éxito no-noop → `invoke_git_manager(commit)` solo `SddIA/evolution/{id}.md` + `Evolution_log.md`
    - skipped/idempotent → `wrote: false` (no-op); residual `EVOL_MATERIAL_UNREGISTERED` sigue fail-closed
  - Helpers: `synthesize_dcc_evolution_intent`, `evolution_write_is_noop`, `evolution_paths_from_write`
- Vacunas `t_auto_1..4` (helpers + lab skip + explicit + worktree auto-seal)

### L3 — Aduana intacta (`AC-3`)

- `capsule_evolution_audit_gate` / `evolution_gate_args()` sin cambios semánticos
- Assert de args en módulo de tests auto-seal

### L4 — Nota proceso

- `delivery-close-cycle.md` § Materializar: documenta síntesis de intent si ausente (sin mutar `phases` YAML / hash_signature)

## Fuera de alcance tocado

- `evolution_write.rs` / `derive_descripcion`: sin cambio (escape en register)
- `delivery_close.rs`: sin cambio de cableado
