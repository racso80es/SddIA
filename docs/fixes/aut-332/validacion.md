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
  DOC_SPEC: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED_FILE: APTO
  DOC_ORACLE_GREEN_FILE: APTO
  DOC_PLAN_PHASES: APTO
  CODE_TOUCHPOINT_PRESENT: APTO
  BRANCH_WORKTREE_ALIGN: APTO
  ORACLE_CUSTODY_CHAIN: APTO
  ORACLE_SDDIA_QA_LIB: APTO
git_changes:
- SddIA/engine/execute-process/src/engine/cli_inputs.rs
- SddIA/engine/execute-process/src/engine/mod.rs
- SddIA/engine/execute-process/src/main.rs
- docs/audits/AUT-332.md
- docs/fixes/aut-332/_agent_handoff.md
- docs/fixes/aut-332/execution.md
- docs/fixes/aut-332/implementation.md
- docs/fixes/aut-332/objectives.md
- docs/fixes/aut-332/oracle-green.log
- docs/fixes/aut-332/oracle-red.log
- docs/fixes/aut-332/plan.md
- docs/fixes/aut-332/spec.md
- docs/fixes/aut-332/validacion.md
branch: fix/aut-332
branch_name: fix/aut-332
feature_name: aut-332
created: 2026-12-22
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-332
tracker_ref: AUT-332
pbi_ref: AUT-332
execution_id: 809f4770-cf34-45c5-b624-fb3f226a2ee3
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: 22bf816c6fd13d1c531bf151e0470166
git_evidence_source: prosthesis_subprocess
git_manager_invoked: true
oracle_evidence_source: tekton_custody_plus_argos_sddia_qa_rerun
blocking_findings: []
non_blocking_findings:
- TREE_AND_DIGEST_NOT_MATERIALIZED
- DIFF_NAME_ONLY_CAPSULE_NOT_MATERIALIZED_IN_ARGOS_SESSION
- LINEAR_ISSUE_BODY_NOT_MATERIALIZED
- TEKTON_FIRST_PASS_BLOCKED_THEN_HOST_RESUME
- HANDOFF_TEKTON_BLOCKED_STALE
- EXECUTION_REPORT_VERIFICATION_SKIPPED_AFTER_TEKTON_BLOCK
- CLI_SMOKE_CERBERO_DENY_ARGOS
- EVOLUTION_RANGE_UNREGISTERED_PENDING_DCC
- DOCS_AUDITS_AUT332_OUTSIDE_DOCS_FIXES
- PARSE_ARGS_READER_NOT_REUSED
- SINGLE_COMMIT_FOR_T0_T4
validated_base_sha: bb557c1327ca27cd87cf2aacfd9f941f7b7cc036
validated_head_sha: 14a689d31220139ee796bb7bda1418f2ee64cb4f
validated_tree_sha: 3997d39c418c3bf85576a4870dd06c6e41490471
diff_digest: sha256:b1fa5a3908fe17cbb1fef7b506c4f07261684aca503c7b5753a7564cae96dff9
---

# Validación — AUT-332 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `809f4770-cf34-45c5-b624-fb3f226a2ee3` |
| branch_name | `fix/aut-332` |
| persist_ref | `docs/fixes/aut-332` (PersistKind::Fix) |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1` @ `2026-12-22T19:44:46Z`; `source: prosthesis_subprocess`; `git_manager_invoked: true`; `formal_execute_process: true`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `git_evidence_digest: 22bf816c6fd13d1c531bf151e0470166`; `formal_evidence_detail: verify-process-integrity: OK` |
| Evidencia runtime (session) | prompt: `source: prosthesis_subprocess`; R1/R2 **APTO**; `notes: (none)` |
| KM (`docs/todos/**`) | porcelain MCP/`repo-baseline-status` sin paths `docs/todos/**`; `docs/todos/pending/` vacío → **APTO** |
| Oráculos | Custodia Tekton `oracle-red.log` / `oracle-green.log`. Re-aduana Argos MCP `sddia-qa`: vacunas `aut332_` 8/8; regresión `aut186_` 5/5; `verify-compiled-capsules` 41/41 `stale_count: 0` |

**Síntesis:** El parche hace que `--seal-capsules` honre `--inputs-file` con el mismo algoritmo que `parse_args` (lectura, BOM, `from_str`), fail-closed de fichero, rechazo mutuo y fallback cápsula si no hay flags. Evidence Bridge R1/R2 y KM R3 en verde. AC-1…AC-5 reejecutados en verde. HEAD `d5347d1c…` frente a base `bb557c13…`. Dictamen de ciclo: **APTO** / **ok**.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | Bloque autoritativo `_agent_handoff.md` machine @ `2026-12-22T19:44:46Z` `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO. Argos reconfirmó live MCP `sddia-qa verify-process-integrity` → `verify-process-integrity: OK`. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque nativo (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; digest `22bf816c6fd13d1c531bf151e0470166`). Porcelain live: MCP `git_status` + `sddia-qa repo-baseline-status --json`. SHAs: `fs_read` `.git/refs/heads/*` y reflog `fix/aut-332`. Cápsula `diff_name_only` no invocada en esta sesión Argos (`git-manager` exige JSON stdin; no se inventa stdout). Paths materiales SddIA: `gate-evolution --range`. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo autoría `docs/todos/**`: porcelain sin `docs/todos/**`; `pending/` vacío. Cumulo / `Kaizen_Alert_Required` no usados. Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | `--seal-capsules --inputs-file <json>` aplica el payload del fichero con paridad respecto a `--inputs` del mismo JSON. | **APTO** | `fs_read` `cli_inputs.rs`: `read_inputs_file` (`read_to_string`, strip BOM `U+FEFF`, `serde_json::from_str`). Argos MCP `run-cargo-test -p execute-process --lib aut332_`: `aut332_seal_inputs_from_inputs_file` passed y afirma igualdad con `--inputs`. Ola 0: lookup exclusivo de `--inputs`. Custodia host `oracle-green.log`: `dry_run` del fichero propagado (`dry_run: true`, `status: dry-run`). |
| AC-2 | `--inputs` sigue parseando el JSON de argv y alimentando `run_cli`. | **APTO** | Vacuna `aut332_seal_inputs_from_inputs_flag` passed. `main.rs` rama `--seal-capsules` llama `cli_inputs::resolve_seal_capsule_inputs(&args)` y, en `Ok`, `capsule_seal::run_cli`. |
| AC-3 | Fichero ausente, ilegible, vacío o JSON inválido → fail-closed (`Err`); cero fallback stdin/`{}`. | **APTO** | Vacunas `aut332_seal_inputs_file_missing_fail_closed`, `aut332_seal_inputs_file_invalid_json_fail_closed`, `aut332_seal_inputs_file_unreadable_fail_closed` passed. Lectura de fichero no cae a cápsula. |
| AC-4 | `--inputs` y `--inputs-file` juntos → rechazo mutuo fail-closed, sin sellar. Flag sin valor → fail-closed. | **APTO** | Vacunas `aut332_seal_inputs_both_flags_rejected` y `aut332_seal_inputs_flag_requires_value` passed. Custodia `oracle-green.log`: `mutual_exit=1`, stderr `--inputs y --inputs-file son mutuamente excluyentes en --seal-capsules`. |
| AC-5 | Resolutor vive en la lib; `main.rs` lo invoca; `run_cli` intacto; vacunas `--lib aut332_`; rebuild `execute-process`; KA-TOR-01; cero `docs/todos/`. | **APTO** | `engine/mod.rs` `pub mod cli_inputs`. `fs_read` `capsule_seal.rs`: `run_cli` consume el `Value` y no relee argv. Argos `aut332_` 8 passed. KA-TOR-01 live: `success: true`, `binary_count: 41`, `crate_count: 41`, `stale_count: 0`, `missing_count: 0`. Porcelain sin `docs/todos/**`. Humo CLI Argos: `CERBERO_DENY` sobre `execute-process` (no se inventa stdout; las vacunas son el oráculo mecánico). |

### Documentación / alineación

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` | **APTO** | `spec.md` D1–D8 y AC-1…AC-5; `plan.md` presente como blueprint |
| `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes; `execution.md` cierra T0–T4 y AC técnicos. El handoff de la primera pasada Tekton (`blocked` por rebuild) queda desfasado respecto al HEAD actual (hallazgo no bloqueante). |
| `DOC_ORACLE_RED_FILE` | **APTO** | `oracle-red.log`: rama `--seal-capsules` solo localiza `--inputs`; `parse_args` sí lee `--inputs-file`. |
| `DOC_ORACLE_GREEN_FILE` | **APTO** | `oracle-green.log` con humo `--inputs-file` y rechazo mutuo. Argos reejecutó vacunas y KA-TOR-01. |
| `DOC_PLAN_PHASES` | **APTO** | Frontmatter `plan.md`: T0–T4 `status: done`. |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | `cli_inputs.rs` + `pub mod` + cableado `main.rs` + vacunas `aut332_`. |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-332` ≡ prompt / docs / `repo-baseline-status.branch` |
| `ORACLE_CUSTODY_CHAIN` | **APTO** | Tekton logs + re-run Argos `sddia-qa` |
| `ORACLE_SDDIA_QA_LIB` | **APTO** | Argos MCP `run_check` `SddIA/target/release/sddia-qa` → `aut332_` 8/8, `aut186_` 5/5 |

## git_changes

Fuente R2: bloque nativo (`GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `source: prosthesis_subprocess`; digest `22bf816c6fd13d1c531bf151e0470166`) **sin** inventar stdout de cápsula. Porcelain live: MCP `git_status` / `repo-baseline-status`. SHAs: `fs_read` `.git/refs/heads/fix/aut-332`, `.git/refs/heads/main`, `.git/refs/remotes/origin/main`; merge-base `verify-diff-digest`. Superficie productiva: `fs_read` de touchpoints + `gate-evolution --range` (paths materiales SddIA). `diff_name_only` base..HEAD **no materializado** en esta sesión Argos.

**Porcelain actual (pre-escritura de este dictamen):**

```
 M docs/fixes/aut-332/_agent_handoff.md
```

`repo-baseline-status`: `branch: fix/aut-332`, `head_full: d5347d1ced1383dbf5e07bfdad1ab758b1b67f34`, `porcelain_paths: [docs/fixes/aut-332/_agent_handoff.md]`.

**Reflog `fix/aut-332`:**

```
00000000… → bb557c13…  branch: Created from HEAD
bb557c13… → d5347d1c…  commit: fix(execute-process): AUT-332 --seal-capsules honors --inputs-file
```

**Paths materiales SddIA (`gate-evolution --range`):**

```
SddIA/engine/execute-process/src/engine/cli_inputs.rs
SddIA/engine/execute-process/src/engine/mod.rs
SddIA/engine/execute-process/src/main.rs
```

**0** paths `docs/todos/**`. **0** diffs live en `capsule_seal.rs`, `parse_args` de `--process`/`--tool`/`--action`.

**Superficie productiva auditada:**

- `SddIA/engine/execute-process/src/engine/cli_inputs.rs` — resolutor D1–D6 + vacunas `aut332_`
- `SddIA/engine/execute-process/src/engine/mod.rs` — `pub mod cli_inputs`
- `SddIA/engine/execute-process/src/main.rs` — rama `--seal-capsules` delega en el helper
- `docs/fixes/aut-332/` — PersistKind::Fix (`objectives.md`, `spec.md`, `plan.md`, `implementation.md`, `execution.md`, `oracle-red.log`, `oracle-green.log`, este `validacion.md`)
- `docs/audits/AUT-332.md` — audit LLM de proceso (no KM)

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-332` |
| Origen | prompt runtime / docs persist_ref / `.git/HEAD` / `repo-baseline-status` |
| Alineación | inject ≡ ref local ≡ docs |
| `validated_head_sha` | `d5347d1ced1383dbf5e07bfdad1ab758b1b67f34` (`fs_read` `.git/refs/heads/fix/aut-332`; `repo-baseline-status.head_full`) |
| `validated_base_sha` | `bb557c1327ca27cd87cf2aacfd9f941f7b7cc036` (`fs_read` `.git/refs/heads/main` y `origin/main`; `verify-diff-digest.merge_base`) |
| `head_eq_main_eq_origin` | `false` (`repo-baseline-status`) |
| subject del commit de producto | `fix(execute-process): AUT-332 --seal-capsules honors --inputs-file` (`.git/COMMIT_EDITMSG` + reflog) |
| `validated_tree_sha` / `diff_digest` | **no materializados** (`null`; sello DCC posterior; `verify-diff-digest --json`: `ok: true`, `checked: []`) |

## Hallazgos bloqueantes

Ninguno.

## Hallazgos no bloqueantes

1. `TREE_AND_DIGEST_NOT_MATERIALIZED` — sello de árbol/digest pendiente de DCC; Argos no inventa digest. `verify-diff-digest --json` live: `ok: true`, `checked: []` (alcance `validacion.md` aún no en merge-base..head en el momento de la consulta previa a este write; el archivo se materializa ahora).
2. `DIFF_NAME_ONLY_CAPSULE_NOT_MATERIALIZED_IN_ARGOS_SESSION` — R2 se copia del bloque prótesis. Paths materiales SddIA salen de `gate-evolution --range`; persistencia y porcelain cubren el alcance visible.
3. `LINEAR_ISSUE_BODY_NOT_MATERIALIZED` — ACs auditados contra semilla inyectada + `spec.md` + árbol.
4. `TEKTON_FIRST_PASS_BLOCKED_THEN_HOST_RESUME` — la primera Ejecución Tekton quedó `blocked` (Cerbero denegó `cargo`/`execute-process`). El HEAD actual contiene el commit de producto y KA-TOR-01 live está en verde.
5. `HANDOFF_TEKTON_BLOCKED_STALE` — `_agent_handoff.md` conserva el veredicto `blocked` de la primera pasada; Argos no reescribe ese artefacto.
6. `EXECUTION_REPORT_VERIFICATION_SKIPPED_AFTER_TEKTON_BLOCK` — `execution_report.json` de la corrida inicial marca Verificación `skipped` / `prior_agent_phase_not_executed`. Esta aduana Argos audita el árbol post-resume.
7. `CLI_SMOKE_CERBERO_DENY_ARGOS` — re-humo live de `execute-process --seal-capsules` denegado por Cerbero (`executable not in whitelist`). Custodia `oracle-green.log` + vacunas `--lib` reejecutadas.
8. `EVOLUTION_RANGE_UNREGISTERED_PENDING_DCC` — `gate-evolution --range`: `EVOL_MATERIAL_UNREGISTERED` sobre los tres paths de producto. `gate-evolution` sin `--range`: `EVOL_OK` / `L-SELF / sin material`. El correlato evolution corresponde al cierre DCC, no a esta Verificación.
9. `DOCS_AUDITS_AUT332_OUTSIDE_DOCS_FIXES` — audit LLM de proceso, higiene Git aparte.
10. `PARSE_ARGS_READER_NOT_REUSED` — `parse_args` conserva el lector inline de `--inputs-file` y la precedencia silenciosa de `--process`; D7 lo declaraba opcional.
11. `SINGLE_COMMIT_FOR_T0_T4` — un commit de entrega cubre T0–T4; el blueprint pedía un commit por tarea.

## Evidencia Bridge (JSON máquina)

```json
{
  "TECH_FORMAL_EXECUTE_PROCESS": "APTO",
  "GIT_EVIDENCE_VIA_GIT_MANAGER": "APTO",
  "RBAC_AUTHORING_KM_POLICY": "APTO",
  "DOC_PLAN_PHASES": "APTO",
  "global": "APTO",
  "verdict": "ok"
}
```

## Veredicto Argos

**ok** — `APTO`. AC-1…AC-5 en verde (vacunas reejecutadas 8/8; regresión `aut186_` 5/5; KA-TOR-01 41/41). Evidence Bridge y KM en verde. Sin writes KM ilegítimos.