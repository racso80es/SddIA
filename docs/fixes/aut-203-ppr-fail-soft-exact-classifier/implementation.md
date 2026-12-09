---
feature_name: aut-203-ppr-fail-soft-exact-classifier
created: "2026-12-08"
process: bug-fix
phase: execution
branch_name: fix/aut-203-ppr-fail-soft-exact-classifier
persist_ref: docs/fixes/aut-203-ppr-fail-soft-exact-classifier
document_id: PBI-CORE-PPR-FAIL-SOFT-EXACT-CLASSIFIER
tracker_ref: AUT-203
execution_id: "922c2d07-1d25-4168-8f1a-522b11732493"
agent: tekton
---

# Implementation — AUT-203

## Resumen

Clasificador `is_ppr_fail_soft_friction` reescrito deny-first: drift causal de `runtime_binary_parity` (`source_drift` / `elf_drift` / `live_drift`, incl. `systemd_live_drift`) nunca es fail-soft. Extirpado `e.contains("bridge")`; bridge solo con anclas acotadas. Vacunas `--lib` T1–T3 sustituyen `ppr_fail_soft_friction_patterns`.

## Cambios por superficie

### L1 — Deny causal parity (AC-1)

Al inicio de `is_ppr_fail_soft_friction`: si el error normalizado contiene `runtime_binary_parity` **o** `source_drift` **o** `elf_drift` **o** `live_drift` → `false` inmediato.

### L2 — Bridge acotado (AC-2)

Eliminado `|| e.contains("bridge")`. Lista cerrada (tras L1):

| Patrón | Rol |
|--------|-----|
| `soft bridge` | evidencia soft + bridge |
| `bridge evidence` | lectura evidencia bridge |
| `bridge timeout` / `bridge timed out` | timeout bridge |
| `bridge network` | red hacia bridge |

Tokens L-FAILSOFT-OLA1 restantes (`timeout`, `timed out`, `rate limit`, `api`, `soft`, `lectura`, `evidence`, `network`, `temporarily`) conservados. Compuesto opcional `github bridge`+fricción **no** añadido (mínimo T2 cubierto).

### L3 — Vacunas T1–T3 (AC-3)

| ID | Test | Expectativa |
|----|------|-------------|
| T1 | `ppr_fail_soft_friction_t1_parity_drift_never_soft` | `false` ante `kalma2-bridge:*_drift` / `systemd_live_drift` |
| T2 | `ppr_fail_soft_friction_t2_transient_bridge_network` | `true` ante API timeout / soft bridge / bridge network|timeout |
| T3 | `ppr_fail_soft_friction_t3_integrity_and_bare_organ` | `false` integrity formal + organ `kalma2-bridge` sin ancla |

Oráculo prescrito: `sddia-qa run-cargo-test -- -p execute-process --lib is_ppr_fail_soft`.

## Paths

- `SddIA/engine/execute-process/src/engine/pull_request_review.rs`
- `docs/fixes/aut-203-ppr-fail-soft-exact-classifier/{implementation,execution}.md`

## Fuera de alcance (sin tocar)

- `residual_runner.rs` / `sddia-runtime-parity`
- Semántica `ppr_prior_phases_clear` / promote / `qa-attestation`
- Genoma / `docs/todos/`
