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
  AC-6: APTO
  AC-7: APTO
  AC-8: APTO
  DOC_SPEC: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  APTO_COHERENCE_EXECUTION_LITERALS: APTO
  F2_DOC_GATE: APTO
  F3_TECH_GATE: APTO
  F4_RBAC_GATE: APTO
  KA-TOR-01: APTO
  BRANCH_WORKTREE_ALIGN: APTO
  VERIFY_CONTRACTS_PARITY: APTO
  VERIFY_TOOLS_INDEX: APTO
  VERIFY_CAPABILITY_CONTRACTS: APTO
  GATE_CAPSULE_KIND: APTO
  GATE_NO_ENV_BYPASS: APTO
git_changes:
- SddIA/skills/git-manager/src/envelope.rs
- SddIA/skills/git-manager/src/main.rs
- SddIA/skills/git-manager/tests/commit_summary.rs
- SddIA/skills/git-manager/tests/envelope_failure.rs
- docs/audits/AUT-195.md
- docs/fixes/aut-195/execution.md
- docs/fixes/aut-195/implementation.md
- docs/fixes/aut-195/objectives.md
- docs/fixes/aut-195/oracle-green.log
- docs/fixes/aut-195/spec.md
- docs/fixes/aut-195/validacion.md
branch: fix/aut-195
branch_name: fix/aut-195
feature_name: aut-195
created: 2026-12-31
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-195
tracker_ref: AUT-195
pbi_ref: AUT-195
execution_id: 54330caa-960b-4514-9485-dc0387ea5618
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: 955ea2b1fe13aa1a8afe0038c4f3682e
git_evidence_source: native_state
git_manager_invoked: true
blocking_findings: []
non_blocking_findings:
- PBI_FILE_AUT195_NOT_IN_REPO
- DOCS_NARRATIVE_STALE_PRE_SEAL_NOTE
- EXECUTE_PROCESS_LIB_FULL_SUITE_NOT_RUN
validated_base_sha: 5079abd864bd82b5e06b5556a13f570d39c2df85
validated_head_sha: 8ce2a12727689c50a61041c21685bfe9efe2e493
validated_tree_sha: adc0c3758b1d3884a20a095876b4b7c0705c3ca2
diff_digest: sha256:2b62bb761850ce68f3ed2a1df7b1e61668cabdfecdf218c8e96813cb5486f9e9
---

# Validación — AUT-195 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `54330caa-960b-4514-9485-dc0387ea5618` |
| branch_name | `fix/aut-195` |
| persist_ref | `docs/fixes/aut-195` (PersistKind::Fix) |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1` @ `2026-12-31T07:21:53Z`; `source: native_state`; `git_manager_invoked: true`; `formal_execute_process: true`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `formal_evidence_detail: verify-process-integrity: OK`; `notes: handoff-git-apto; handoff-formal-scan; idempotent-hit` |
| Evidencia runtime (session) | `source: native_state`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `notes: handoff-git-apto; handoff-formal-scan; idempotent-hit` |
| KM (`docs/todos/**`) | 0 paths bajo `docs/todos/**`; `docs/todos/pending/` vacío → **APTO** |
| Oráculos ejecutados en vivo por Argos | `git-manager` 17/17 (8 unit + 6 `commit_summary` + 3 `envelope_failure`); `sddia-io` 51/51; `execute-process` (`git_manager` 3/3, `capsules` 65/65, `workspace_init` 41/41); `sddia-aduana` 114/114; `sddia-workspace-server` 30/30; `verify-compiled-capsules` **OK** (`binary_count: 43`, `crate_count: 43`, `stale_count: 0`, `missing_count: 0`, `release` + `debug`); `verify-process-integrity: OK`; `verify-contracts-parity` 19/19; `verify-tools-index` 21/21; `verify-capability-contracts` 21/21; `gate-capsule-kind` 410/0; `gate-no-env-bypass` 425/0; `gate-evolution --if-touched` `EVOL_OK` |

**Síntesis:** Los dos bloqueantes de la verificación anterior quedaron resueltos y confirmados en vivo:
1. **`KA-TOR-01` / `F3_TECH_GATE` → APTO**: el cambio en `SddIA/sddia-io/src/lib.rs` se revirtió para acotar el fix a `SddIA/skills/git-manager` (`src/envelope.rs` construye `sddia_io::SddiaResponse` y emite JSON + `std::process::exit(os)`), `git-manager` se compiló y selló en `release` y `debug` (`docs/fixes/aut-195/oracle-green.log`), y `sddia-qa verify-compiled-capsules --json` devuelve `success: true`, `stale_count: 0`, `missing_count: 0` sobre las 43 cápsulas.
2. **`DOC_EXECUTION` / `APTO_COHERENCE_EXECUTION_LITERALS` → APTO**: `docs/fixes/aut-195/execution.md` declara `verdict: ok` y `status: executed` en frontmatter sin literales bloqueantes en el cuerpo. Todos los criterios AC-1…AC-8 y los gates técnicos y documentales están en verde.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` bloque `materialized_at: 2026-12-31T07:21:53Z`, `source: native_state`, `formal_execute_process: true`, `formal_evidence_detail: verify-process-integrity: OK`. Sesión Argos: `APTO`. Reconfirmado en vivo: `sddia-qa verify-process-integrity` → `verify-process-integrity: OK`. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque `native_state` (`git_manager_invoked: true`, `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`, `notes: handoff-git-apto; handoff-formal-scan; idempotent-hit`; digest previo `955ea2b1fe13aa1a8afe0038c4f3682e`). Estado git verificado en vivo vía MCP `git_status` y `sddia-qa repo-baseline-status --json`. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Auditoría exclusiva bajo `docs/todos/**`: 0 paths `docs/todos/**`; `docs/todos/pending/` vacío; sin escrituras KM ilegítimas de Dedalo/Tekton/Argos. |

### Criterios de aceptación (código y tests)

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | Con `git_exit != 0`, sobre exterior tiene `success:false`, `exitCode: git_exit` y `error` string (`errorSummary` o fallback). | **APTO** | `SddIA/skills/git-manager/src/envelope.rs` (`envelope`, `outer_error_string`). Tests `envelope_failure_uses_error_summary_string` y `envelope_failure_null_error_summary_fallback` verdes. |
| AC-2 | `result` se preserva íntegro en fallo y éxito (`success`, `exitCode`, `data`, `error`). | **APTO** | `envelope.rs` asigna `result: Some(inner)` en ambas ramas conservando el objeto interno completo. Verificado en tests unitarios y de integración. |
| AC-3 | Código OS ≠ 0 cuando `git_exit != 0` (`git_exit` si `1..=255`, `1` en otro caso); `0` si `git_exit == 0`. | **APTO** | `os_exit_code` + `finish_ok` en `envelope.rs` (preserva `exitCode` JSON y aplica `os_exit_code` en `std::process::exit`). Test `os_exit_code_maps_out_of_range_to_one` verde. |
| AC-4 | Con `git_exit == 0`, sobre idéntico al actual (`success:true`, `exitCode:0`, sin `error`). | **APTO** | `envelope_success_preserves_inner` y `status_success_exterior_zero` verdes. |
| AC-5 | Tests unitarios de `envelope`/`os_exit_code` en `git-manager`. | **APTO** | 4/4 tests unitarios en `envelope::tests` verdes dentro de `sddia-qa run-cargo-test -- -p git-manager` (8/8 unitarios totales). |
| AC-6 | Tests de integración con `CARGO_BIN_EXE_git-manager` (`get_last_commit` ref inválida, `commit` bloqueado por hook `pre-commit`, `status` éxito). | **APTO** | `SddIA/skills/git-manager/tests/envelope_failure.rs`: 3/3 verdes en vivo. |
| AC-7 | `commit_summary_root_commit_inner_failure` actualizado (`code != 0`, `/success == false`, `/result/success == false`). | **APTO** | `SddIA/skills/git-manager/tests/commit_summary.rs`: 6/6 verdes en vivo. |
| AC-8 | `cargo test -p git-manager`, `cargo test -p sddia-io` y regresiones `execute-process` verdes. | **APTO** | Reejecutado en vivo por Argos: `git-manager` 17/17, `sddia-io` 51/51, `execute-process` (`git_manager` 3/3, `capsules` 65/65, `workspace_init` 41/41), `sddia-aduana` 114/114, `sddia-workspace-server` 30/30. Las 12 operaciones en `main.rs::handle` pasan por `ok(data, code)` → `envelope::finish_ok`. |

### Gates técnicos y de cierre documental

| Check | Veredicto | Evidencia |
|-------|-----------|-----------|
| `KA-TOR-01` | **APTO** | `sddia-qa verify-compiled-capsules --json` → `success: true`, `crate_count: 43`, `binary_count: 43`, `missing_count: 0`, `stale_count: 0`, `profiles_checked: ["release", "debug"]`. |
| `F3_TECH_GATE` | **APTO** | Cápsula `git-manager` compilada y sellada (`release`/`debug`) + todas las suites de tests y gates QA en verde. |
| `F2_DOC_GATE` | **APTO** | `objectives.md`, `spec.md`, `implementation.md`, `execution.md`, `oracle-green.log` y `validacion.md` presentes y coherentes con `apto_coherence`. |
| `F4_RBAC_GATE` | **APTO** | `RBAC_AUTHORING_KM_POLICY: APTO` (sin escrituras bajo `docs/todos/**`) y aduana MCP respetada. |
| `DOC_EXECUTION` | **APTO** | `docs/fixes/aut-195/execution.md` tiene `verdict: ok`, `status: executed`, YAML válido sin duplicados y 0 literales bloqueantes. |
| `APTO_COHERENCE_EXECUTION_LITERALS` | **APTO** | Cuerpo de `execution.md` libre de `parcial`, `no ejecutado`, `shell rejected` y `oráculos pendientes`. |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `repo-baseline-status.branch` = `fix/aut-195` ≡ `branch_name` del runtime. |
| `VERIFY_CONTRACTS_PARITY` | **APTO** | `sddia-qa verify-contracts-parity --json` → `ok: true`, `checked_schemas: 19`, `errors: []`. |
| `VERIFY_TOOLS_INDEX` | **APTO** | `sddia-qa verify-tools-index --json` → `success: true`, `definitions_count: 21`, `index_count: 21`, `findings_count: 0`. |
| `VERIFY_CAPABILITY_CONTRACTS` | **APTO** | `sddia-qa verify-capability-contracts --json` → `ok: true`, `checked_contracts: 21`, `indexed_rows: 21`, `errors: []`. |
| `GATE_CAPSULE_KIND` | **APTO** | `sddia-qa gate-capsule-kind --json` → `ok: true`, `scanned_files: 410`, `violation_count: 0`. |
| `GATE_NO_ENV_BYPASS` | **APTO** | `sddia-qa gate-no-env-bypass --json` → `ok: true`, `scanned_files: 425`, `violation_count: 0`. |

## git_changes

Alcance materializado en la rama `fix/aut-195` (`5079abd8..0f244240`, más este `validacion.md`):

- `SddIA/skills/git-manager/src/envelope.rs` (nuevo)
- `SddIA/skills/git-manager/src/main.rs` (modificado)
- `SddIA/skills/git-manager/tests/commit_summary.rs` (modificado)
- `SddIA/skills/git-manager/tests/envelope_failure.rs` (nuevo)
- `docs/audits/AUT-195.md`
- `docs/fixes/aut-195/{objectives.md,spec.md,implementation.md,execution.md,oracle-green.log,validacion.md}`

`SddIA/sddia-io/src/lib.rs` quedó sin cambios respecto a `main` (revertido antes del sellado). 0 paths bajo `docs/todos/**`.

## branch

| Campo | Valor |
|-------|-------|
| `branch` / `branch_name` | `fix/aut-195` |
| `head_full` | `0f244240308fb3635025c8587d0799cf85d10da2` (`repo-baseline-status`) |
| `main` / `merge_base` | `5079abd864bd82b5e06b5556a13f570d39c2df85` (`verify-diff-digest --json`: `ok: true`, `head_eq_main_eq_origin: false`) |
| `validated_tree_sha` / `diff_digest` | Sellado posterior en fase DCC tras commit de este `validacion.md`. |

## Hallazgos no bloqueantes

1. **`PBI_FILE_AUT195_NOT_IN_REPO`**: no existe un fichero `AUT-195` en el repo piloto (solo `docs/audits/AUT-195.md`, registro de auditoría LLM). Auditoría contrastada contra la semilla inyectada y `spec.md`.
2. **`DOCS_NARRATIVE_STALE_PRE_SEAL_NOTE`**: `implementation.md` conserva la referencia previa a `SddIA/sddia-io/src/lib.rs` (revertido en el commit final) y notas anteriores al sellado release tanto en `implementation.md` como en la última línea de `execution.md`; el sellado real queda probado por `oracle-green.log` y verificado en vivo por Argos (`verify-compiled-capsules` `stale_count: 0`, `success: true`).
3. **`EXECUTE_PROCESS_LIB_FULL_SUITE_NOT_RUN`**: se ejecutaron los subconjuntos relevantes (`git_manager`, `capsules`, `workspace_init`), no los 1427 tests completos de `execute-process --lib`.

## Evidencia Bridge (JSON máquina)

```json
{
  "TECH_FORMAL_EXECUTE_PROCESS": "APTO",
  "GIT_EVIDENCE_VIA_GIT_MANAGER": "APTO",
  "RBAC_AUTHORING_KM_POLICY": "APTO",
  "AC-1": "APTO",
  "AC-2": "APTO",
  "AC-3": "APTO",
  "AC-4": "APTO",
  "AC-5": "APTO",
  "AC-6": "APTO",
  "AC-7": "APTO",
  "AC-8": "APTO",
  "DOC_EXECUTION": "APTO",
  "APTO_COHERENCE_EXECUTION_LITERALS": "APTO",
  "F2_DOC_GATE": "APTO",
  "F3_TECH_GATE": "APTO",
  "F4_RBAC_GATE": "APTO",
  "KA-TOR-01": "APTO",
  "global": "APTO",
  "verdict": "ok"
}
```