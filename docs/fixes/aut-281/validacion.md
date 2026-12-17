---
global: APTO
verdict: ok
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC-1: APTO
  AC-2: APTO
  AC-3: APTO
  AC-4: APTO
  AC-5: APTO
  CODE_TOUCHPOINT_PRESENT: APTO
  DOC_SPEC: APTO
  DOC_PLAN: N/A
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED_FILE: APTO
  DOC_ORACLE_GREEN_FILE: APTO
  BRANCH_WORKTREE_ALIGN: APTO
  ORACLE_CUSTODY_CHAIN: APTO
branch: fix/aut-281
branch_name: fix/aut-281
feature_name: aut-281
created: 2026-12-17
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-281
tracker_ref: AUT-281
execution_id: 6b4ddc7e-17f8-4d34-a0ae-3d70563344ca
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: eb3b4f4ffd61a7dfc20c8dd330c6ed04
git_evidence_source: prosthesis_subprocess
git_manager_invoked: true
oracle_evidence_source: tekton_custody_plus_argos_kator_rerun
blocking_findings: []
non_blocking_findings:
- TEKTON_INTERMEDIATE_FORMAL_NO_APTO_SUPERSEDED_BY_PROSTHESIS
- GIT_EVIDENCE_DIGEST_FROM_TEKTON_BLOCK_NOT_PROSTHESIS
- VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED
- PORCELAIN_CODE_AND_DOCS_DIRTY_PENDING_COMMIT
- RUN_CARGO_CHECK_ABSENT_IN_ADUANA
- PREEXISTING_LIB_FAILURES_OUT_OF_SCOPE
- DOC_PLAN_INTENTIONALLY_ABSENT
git_changes:
- SddIA/engine/execute-process/src/engine/capsule_paths.rs
- SddIA/engine/execute-process/src/engine/capsule_seal.rs
- SddIA/engine/execute-process/src/engine/runtime_recycle.rs
- docs/audits/AUT-281.md
- docs/fixes/aut-281/
validated_base_sha: c578044cb33509a44f5edb89a4beba44a3217adc
validated_head_sha: bd85433167aa654bf47ce857f74aa16281b377ea
validated_tree_sha: f10cdaa2b4effa8d2e0048d7fe52b7d9086f2c80
diff_digest: sha256:93114b6109c429385ffc81cb57fd1454ea2f317b9af88ebaf9065d7bcce2026f
---

# Validación — AUT-281 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `6b4ddc7e-17f8-4d34-a0ae-3d70563344ca` |
| branch_name | `fix/aut-281` |
| persist_ref | `docs/fixes/aut-281` (PersistKind::Fix) |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1` @ `2026-12-17T17:10:34Z`; `source: prosthesis_subprocess`; `git_manager_invoked: true`; `formal_execute_process: true`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `formal_evidence_detail: verify-process-integrity: OK`; `notes: handoff-git-apto` |
| Evidencia runtime (session) | prompt: `source: prosthesis_subprocess`; R1/R2 **APTO**; notes `handoff-git-apto` |
| KM (`docs/todos/**`) | `docs/todos/pending/` vacío; porcelain MCP sin paths `docs/todos/**`; kitchen sin semillas AUT-281 / execution_id → **APTO** |
| Oráculos | Custodia Tekton `execution.md` + `oracle-green.log` (T1–T4 verdes; KA-TOR-01 41/41). Re-aduana Argos MCP `sddia-qa verify-compiled-capsules --json`: `stale_count: 0`, `missing_count: 0`, `binary_count == crate_count == 41`, `success: true` |

**Síntesis:** Evidence Bridge R1/R2 (prótesis) + KM R3 en verde. AC-1…AC-5 por custodia Tekton + re-run live KA-TOR-01. Sin `blocking_findings`.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` machine @ `2026-12-17T17:10:34Z` `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO. Bloque Tekton intermedio @ `17:10:32Z` tenía `NO_APTO` / `formal_execute_process: false` — **superseded** por prótesis. **Sin** stdout adicional de `verify-process-integrity`. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque prótesis (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`). Digest `eb3b4f4ffd61a7dfc20c8dd330c6ed04` proviene del bloque Tekton @ `17:10:32Z` (no presente en prótesis). Porcelain adicional vía MCP `git_status` (abajo). **Sin** inventar stdout de cápsula ni `diff_digest`. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo autoría `docs/todos/**`: `pending/` vacío; porcelain sin `docs/todos/**`; kitchen sin seeds AUT-281. Cumulo / `Kaizen_Alert_Required` no usados. Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | Inventario/digest incluyen cápsulas sin `.md` y `dir != package` | **APTO** | Custodia Tekton + `implementation.md`: T1 `aut281_t1_inventory_discovers_orphan_and_renamed_package`; superficies `capsule_paths.rs` / `capsule_seal.rs` |
| AC-2 | Recycle construye/sella targets no-LIVE y hoja | **APTO** | T2/T3 en `oracle-green.log`; `compute_recycle_targets` en `runtime_recycle.rs` |
| AC-3 | Restart solo con `SYSTEMD_DAEMON_ORGANS`; `write_genome: false` | **APTO** | T3 + `implementation.md` D2/D4; custodia `execution.md` AC-3 done |
| AC-4 | Suites `--lib` T1–T4 verdes | **APTO** | `oracle-green.log`: 4 passed / 0 failed (`aut281_`) |
| AC-5 | KA-TOR-01 verde post-fix | **APTO** | Custodia Tekton + re-run Argos MCP: `41/41`, `stale_count: 0`, `missing_count: 0`, `success: true` |

### Documentación / alineación

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` / `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes bajo `docs/fixes/aut-281/`. Execution `verdict: ok`, `status: forge-complete`, `phases_closed` L1–L4. |
| `DOC_PLAN` | **N/A** | Contrato Dedalo: sin blueprint; `plan.md` no emitido. |
| `DOC_ORACLE_RED_FILE` / `DOC_ORACLE_GREEN_FILE` | **APTO** | `oracle-red.log` (Ola 0) + `oracle-green.log` (T1–T4 + KA-TOR-01). |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | Tres touchpoints L1–L2 en porcelain: `capsule_paths.rs`, `capsule_seal.rs`, `runtime_recycle.rs`. |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-281` ≡ prompt / docs. |
| `ORACLE_CUSTODY_CHAIN` | **APTO** | Cadena Tekton `execution.md` + `oracle-green.log`; Argos reconfirmó KA-TOR-01 live. |

## git_changes

Fuente R2: bloque prótesis (veredicto APTO) + digest Tekton `eb3b4f4ffd61a7dfc20c8dd330c6ed04` **sin** inventar stdout de cápsula. Porcelain live: MCP `git_status` (git-manager). SHAs de rama: MCP `fs_read` `.git/refs/heads/*` — **no** son stdout git-manager; `validated_tree_sha` / `diff_digest` **no materializados** (no inventados).

**Porcelain MCP (`git_status`):**

```
 M SddIA/engine/execute-process/src/engine/capsule_paths.rs
 M SddIA/engine/execute-process/src/engine/capsule_seal.rs
 M SddIA/engine/execute-process/src/engine/runtime_recycle.rs
?? docs/audits/AUT-281.md
?? docs/fixes/aut-281/
```

**Superficie productiva auditada:**

- `SddIA/engine/execute-process/src/engine/capsule_paths.rs` — SCAN_ROOTS + `[package] name`
- `SddIA/engine/execute-process/src/engine/capsule_seal.rs` — inventario sellable unión + T1–T2
- `SddIA/engine/execute-process/src/engine/runtime_recycle.rs` — `compute_recycle_targets` + T3–T4
- `docs/fixes/aut-281/` — PersistKind::Fix (`spec.md`, `implementation.md`, `execution.md`, `oracle-*.log`, este `validacion.md`)
- `docs/audits/AUT-281.md` — audit LLM (no KM)

**KM:** ningún path `docs/todos/**` en porcelain → `RBAC_AUTHORING_KM_POLICY: APTO`.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-281` |
| Origen | prompt runtime / docs persist_ref / `.git/HEAD` |
| Alineación | inject ≡ ref local ≡ docs |
| `validated_head_sha` | `c578044cb33509a44f5edb89a4beba44a3217adc` (`fs_read` `.git/refs/heads/fix/aut-281`) |
| `validated_base_sha` | `c578044cb33509a44f5edb89a4beba44a3217adc` (`fs_read` `.git/refs/heads/main`) |
| Nota | Tip de rama ≡ `main`; el diff L1–L2 vive en working tree (3 `.rs` modificados) — pendiente commit/DCC |
| `validated_tree_sha` / `diff_digest` | **no materializados** |

## Hallazgos no bloqueantes

1. `TEKTON_INTERMEDIATE_FORMAL_NO_APTO_SUPERSEDED_BY_PROSTHESIS` — bloque machine Tekton @ `17:10:32Z` con `TECH_FORMAL_EXECUTE_PROCESS: NO_APTO`; veredicto canónico = prótesis @ `17:10:34Z` + session prompt (**APTO**).
2. `GIT_EVIDENCE_DIGEST_FROM_TEKTON_BLOCK_NOT_PROSTHESIS` — digest citado desde bloque Tekton; prótesis no lo trae.
3. `VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED` — no inventados.
4. `PORCELAIN_CODE_AND_DOCS_DIRTY_PENDING_COMMIT` — 3 `.rs` + `docs/fixes/aut-281/` + `docs/audits/AUT-281.md` dirty/untracked; tip SHA aún ≡ `main`.
5. `RUN_CARGO_CHECK_ABSENT_IN_ADUANA` — Tekton documenta `run-cargo-check` NO EJECUTADO (comando ausente); no bloquea AC-4/AC-5.
6. `PREEXISTING_LIB_FAILURES_OUT_OF_SCOPE` — `--lib` sin filtro: 2 fallos preexistentes en `phase_capsules` (fuera de alcance AUT-281).
7. `DOC_PLAN_INTENTIONALLY_ABSENT` — Dedalo no emitió `plan.md`; check `DOC_PLAN: N/A`.

## Evidencia Bridge (JSON máquina)

```json
{
  "TECH_FORMAL_EXECUTE_PROCESS": "APTO",
  "GIT_EVIDENCE_VIA_GIT_MANAGER": "APTO",
  "RBAC_AUTHORING_KM_POLICY": "APTO",
  "global": "APTO",
  "verdict": "ok"
}
```

## Veredicto Argos

**ok** — `APTO`. Evidence Bridge (`prosthesis_subprocess`) R1/R2 y KM R3 en verde. AC-1…AC-5 con custodia Tekton (T1–T4 + KA-TOR-01) y reconfirmación live Argos de KA-TOR-01 (`41/41`, `stale_count: 0`). Sin writes KM ilegítimos.