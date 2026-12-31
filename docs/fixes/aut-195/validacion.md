---
global: NO_APTO
verdict: blocked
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
  DOC_EXECUTION: NO_APTO
  APTO_COHERENCE_EXECUTION_LITERALS: NO_APTO
  KA-TOR-01: NO_APTO
  F3_TECH_GATE: NO_APTO
  BRANCH_WORKTREE_ALIGN: APTO
  VERIFY_CONTRACTS_PARITY: APTO
git_changes:
  - SddIA/sddia-io/src/lib.rs
  - SddIA/skills/git-manager/src/envelope.rs
  - SddIA/skills/git-manager/src/main.rs
  - SddIA/skills/git-manager/tests/commit_summary.rs
  - SddIA/skills/git-manager/tests/envelope_failure.rs
  - docs/audits/AUT-195.md
  - docs/fixes/aut-195/
branch: fix/aut-195
branch_name: fix/aut-195
feature_name: aut-195
created: "2026-12-31"
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-195
tracker_ref: AUT-195
pbi_ref: AUT-195
execution_id: "54330caa-960b-4514-9485-dc0387ea5618"
agent: argos
formal_evidence_detail: "verify-process-integrity: OK"
git_evidence_digest: "955ea2b1fe13aa1a8afe0038c4f3682e"
git_evidence_source: prosthesis_subprocess
git_manager_invoked: true
blocking_findings:
  - KA_TOR_01_COMPILED_CAPSULES_STALE_40
  - DOC_EXECUTION_FORBIDDEN_LITERAL_NO_EJECUTADO
non_blocking_findings:
  - PBI_FILE_AUT195_NOT_IN_REPO
  - EXECUTION_MD_FRONTMATTER_MISSING_VERDICT_STATUS
  - PRODUCT_UNCOMMITTED_HEAD_EQ_MAIN
  - DOCS_AUDITS_AUT195_OUTSIDE_DOCS_FIXES
  - EXECUTE_PROCESS_LIB_FULL_SUITE_NOT_RUN
---

# Validación — AUT-195 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **blocked** (`NO_APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `54330caa-960b-4514-9485-dc0387ea5618` |
| branch_name | `fix/aut-195` |
| persist_ref | `docs/fixes/aut-195` (PersistKind::Fix) |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1` @ `2026-12-31T07:16:50Z`; `source: prosthesis_subprocess`; `git_manager_invoked: true`; `formal_execute_process: true`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `formal_evidence_detail: verify-process-integrity: OK`; `notes: handoff-git-apto` (digest git en bloque Tekton previo: `955ea2b1fe13aa1a8afe0038c4f3682e`) |
| Evidencia runtime (session) | `source: prosthesis_subprocess`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `notes: handoff-git-apto` |
| KM (`docs/todos/**`) | `git_status` sin paths bajo `docs/todos/**`; `docs/todos/pending/` vacío → **APTO** |
| Oráculos reejecutados por Argos | `sddia-io` 51/51; `git-manager` 17/17 (8 unit + 6 `commit_summary` + 3 `envelope_failure`); `execute-process` (`git_manager` 3/3, `capsules` 65/65, `workspace_init` 41/41); `sddia-aduana` 114/114; `sddia-workspace-server` 30/30; `verify-process-integrity: OK`; `verify-contracts-parity` 19/19; **`verify-compiled-capsules` FAIL (`stale_count: 40`, `success: false`)** |

**Síntesis:** La implementación del fix en `SddIA/sddia-io/src/lib.rs` y `SddIA/skills/git-manager/` cumple AC-1…AC-8 a nivel de código fuente y tests ejecutados en vivo. Sin embargo, el dictamen es **NO_APTO (`blocked`)** por dos bloqueantes deterministas que no pueden degradarse a `non_blocking_findings` (`KZ-PRM-06`):
1. **`KA-TOR-01` / `F3_TECH_GATE` (`NO_APTO`)**: `sddia-qa verify-compiled-capsules --json` devuelve `success: false` con `stale_count: 40` (`binary_count: 3`, `crate_count: 43`), incluyendo el propio binario objetivo `SddIA/target/release/git-manager` (`git-manager:source_drift`) y 39 cápsulas adicionales dependientes de `sddia-io`. El binario compilado en `SddIA/target/release/git-manager` sigue conteniendo el bug.
2. **`DOC_EXECUTION` / `APTO_COHERENCE_EXECUTION_LITERALS` (`NO_APTO`)**: `docs/fixes/aut-195/execution.md` contiene dos ocurrencias del literal prohibido `NO EJECUTADO` en su cuerpo, lo que dispara `apto_coherence_execution_literals (literal=no_ejecutado)` en `validate_doc_closure_coherence`.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` bloque `materialized_at: 2026-12-31T07:16:50Z`, `source: prosthesis_subprocess`, `formal_execute_process: true`, `formal_evidence_detail: verify-process-integrity: OK`. Sesión Argos: `APTO`. Reconfirmado en vivo: `sddia-qa verify-process-integrity` → `verify-process-integrity: OK`. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque `prosthesis_subprocess` (`git_manager_invoked: true`, `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`, `notes: handoff-git-apto`; digest previo `955ea2b1fe13aa1a8afe0038c4f3682e`). Porcelain en vivo confirmado vía MCP `git_status` y `sddia-qa repo-baseline-status --json`. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Auditoría exclusiva bajo `docs/todos/**`: 0 paths `docs/todos/**` en porcelain; `docs/todos/pending/` vacío; sin escrituras KM de Dedalo/Tekton/Argos. Cambios de forja Core (`SddIA/sddia-io`, `SddIA/skills/git-manager`) quedan fuera de este check. |

### Criterios de aceptación (código y tests)

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | Con `git_exit != 0`, sobre exterior tiene `success:false`, `exitCode: git_exit` y `error` string (`errorSummary` o fallback). | **APTO** | `SddIA/skills/git-manager/src/envelope.rs` (`envelope`, `outer_error_string`); `SddIA/sddia-io/src/lib.rs` (`emit_response`). Unit tests `envelope_failure_uses_error_summary_string` y `envelope_failure_null_error_summary_fallback` verdes. |
| AC-2 | `result` se preserva íntegro en fallo y éxito (`success`, `exitCode`, `data`, `error`). | **APTO** | `envelope.rs` construye `inner` idéntico y lo asigna a `result: Some(inner)` en ambas ramas. Verificado por unit tests e integración. |
| AC-3 | Código OS ≠ 0 cuando `git_exit != 0` (`git_exit` si `1..=255`, `1` en otro caso); `0` si `git_exit == 0`. | **APTO** | `os_exit_code` + `finish_ok` en `envelope.rs` (preserva `exitCode` JSON y ajusta salida OS si cae fuera de `1..=255`). Unit test `os_exit_code_maps_out_of_range_to_one` verde. |
| AC-4 | Con `git_exit == 0`, sobre idéntico al actual (`success:true`, `exitCode:0`, sin `error`). | **APTO** | `envelope_success_preserves_inner` y `status_success_exterior_zero` verdes. |
| AC-5 | Tests unitarios de `envelope`/`os_exit_code` en `git-manager`. | **APTO** | 4/4 tests unitarios en `envelope::tests` verdes dentro de `run-cargo-test -- -p git-manager` (8/8 unitarios totales). |
| AC-6 | Tests de integración con `CARGO_BIN_EXE_git-manager` (`get_last_commit` ref inválida, `commit` bloqueado por hook `pre-commit`, `status` éxito). | **APTO** | `SddIA/skills/git-manager/tests/envelope_failure.rs`: 3/3 verdes en vivo. |
| AC-7 | `commit_summary_root_commit_inner_failure` actualizado (`code != 0`, `/success == false`, `/result/success == false`). | **APTO** | `SddIA/skills/git-manager/tests/commit_summary.rs`: 6/6 verdes en vivo. |
| AC-8 | `cargo test -p git-manager`, `cargo test -p sddia-io` y regresiones `execute-process` verdes. | **APTO** | Reejecutado en vivo por Argos: `sddia-io` 51/51, `git-manager` 17/17 (sin filtro), `execute-process` (`git_manager` 3/3, `capsules` 65/65, `workspace_init` 41/41), `sddia-aduana` 114/114, `sddia-workspace-server` 30/30. Las 12 operaciones en `main.rs::handle` pasan por `ok(data, code)` → `envelope::finish_ok`. |

### Gates técnicos y de cierre documental

| Check | Veredicto | Evidencia |
|-------|-----------|-----------|
| `KA-TOR-01` | **NO_APTO** | `sddia-qa verify-compiled-capsules --json` → `success: false`, `crate_count: 43`, `binary_count: 3`, `missing_count: 0`, `stale_count: 40` (`git-manager:source_drift` y 39 cápsulas más por cambio en `SddIA/sddia-io/src/lib.rs`). |
| `F3_TECH_GATE` | **NO_APTO** | Bloqueado por `KA-TOR-01`: el binario release `SddIA/target/release/git-manager` (y 39 cápsulas del workspace) no ha sido recompilado tras mutar `sddia-io` y `git-manager`. |
| `DOC_EXECUTION` | **NO_APTO** | `docs/fixes/aut-195/execution.md` contiene `**NO EJECUTADO**` en dos filas de su tabla de oráculos y carece de claves `verdict`/`status` en frontmatter. |
| `APTO_COHERENCE_EXECUTION_LITERALS` | **NO_APTO** | `apto_coherence.rs::execution_body_literal_fault` rechaza `literal=no_ejecutado` en el cuerpo de `execution.md` dentro de `validate_doc_closure_coherence`. |
| `DOC_SPEC` | **APTO** | `docs/fixes/aut-195/spec.md` completo con causa raíz, diseño, consumidores y AC-1…AC-8. |
| `DOC_IMPLEMENTATION` | **APTO** | `docs/fixes/aut-195/implementation.md` consistente con los archivos modificados. |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-195` ≡ `repo-baseline-status.branch` ≡ `branch_name` del runtime. |
| `VERIFY_CONTRACTS_PARITY` | **APTO** | `sddia-qa verify-contracts-parity --json` → `ok: true`, `checked_schemas: 19`, `errors: []`. |

## git_changes

Porcelain en vivo vía MCP `git_status` y `sddia-qa repo-baseline-status --json` (previo a escribir este `validacion.md`):

```text
 M SddIA/sddia-io/src/lib.rs
 M SddIA/skills/git-manager/src/main.rs
 M SddIA/skills/git-manager/tests/commit_summary.rs
?? SddIA/skills/git-manager/src/envelope.rs
?? SddIA/skills/git-manager/tests/envelope_failure.rs
?? docs/audits/AUT-195.md
?? docs/fixes/aut-195/
```

0 paths bajo `docs/todos/**`.

## branch

| Campo | Valor |
|-------|-------|
| `branch` / `branch_name` | `fix/aut-195` |
| `head_full` | `5079abd864bd82b5e06b5556a13f570d39c2df85` (`.git/refs/heads/fix/aut-195` y `repo-baseline-status`) |
| `main` / `merge_base` | `5079abd864bd82b5e06b5556a13f570d39c2df85` (`head_eq_main_eq_origin: true`; `verify-diff-digest --json`: `ok: true`, `checked: []`) |
| `validated_tree_sha` / `diff_digest` | No materializados en fase Verificación (cambios sin commit en working tree; sello posterior en DCC). |

## Hallazgos bloqueantes

1. **`KA_TOR_01_COMPILED_CAPSULES_STALE_40`**: `sddia-qa verify-compiled-capsules --json` falla con `stale_count: 40` (`git-manager:source_drift` y otras 39 cápsulas que dependen de `sddia-io`). Requiere compilación del workspace (`release` y `debug` según `profiles_checked`) fuera del sandbox MCP donde Cerbero restringe `cargo` crudo, hasta obtener `stale_count: 0` y `success: true`.
2. **`DOC_EXECUTION_FORBIDDEN_LITERAL_NO_EJECUTADO`**: `docs/fixes/aut-195/execution.md` incluye el literal `NO EJECUTADO` en su cuerpo (bloqueado por `apto_coherence::validate_doc_closure_coherence` → `FRICTION_EXECUTION_LITERALS`). Tras recompilar cápsulas y ejecutar la suite completa de `git-manager` (`sddia-qa run-cargo-test -- -p git-manager`, que sí corre los 17 tests en un solo paso), debe actualizarse `execution.md` eliminando literales prohibidos y declarando `verdict: ok` y `status: complete` en frontmatter.

## Hallazgos no bloqueantes

1. **`PBI_FILE_AUT195_NOT_IN_REPO`**: no existe un fichero `AUT-195` en el repo piloto (solo `docs/audits/AUT-195.md`, que es registro de auditoría LLM). Auditoría contrastada contra la semilla inyectada y `spec.md`.
2. **`EXECUTION_MD_FRONTMATTER_MISSING_VERDICT_STATUS`**: `execution.md` omite `verdict` y `status` en su frontmatter YAML.
3. **`PRODUCT_UNCOMMITTED_HEAD_EQ_MAIN`**: los cambios siguen en working tree (`HEAD == main == 5079abd8`); el commit corresponde a fases posteriores.
4. **`DOCS_AUDITS_AUT195_OUTSIDE_DOCS_FIXES`**: `docs/audits/AUT-195.md` es artefacto de auditoría LLM de proceso (no KM).
5. **`EXECUTE_PROCESS_LIB_FULL_SUITE_NOT_RUN`**: se ejecutaron los subconjuntos relevantes (`git_manager`, `capsules`, `workspace_init`), no los 1427 tests completos de `execute-process --lib`.

## Blueprint de corrección (para reanudación)

1. **Recompilación de cápsulas del workspace (forja / entorno autorizado fuera de denegación Cerbero MCP):**
   - `cd SddIA && CARGO_TARGET_DIR=$PWD/target cargo build --workspace --release` (y `--workspace` en `debug` si aplica a `profiles_checked`).
   - Delegado de verificación: `tool:sddia-qa` (`verify-compiled-capsules --json` debe devolver `success: true`, `stale_count: 0`, `missing_count: 0`).
2. **Actualización de evidencia de ejecución (`agent:tekton`):**
   - Reejecutar `tool:sddia-qa` (`run-cargo-test -- -p git-manager`, `-p sddia-io`, `-p execute-process --lib git_manager`) y actualizar `docs/fixes/aut-195/execution.md` (frontmatter con `verdict: ok`, `status: complete`, y cuerpo libre de literales `NO EJECUTADO` / `PARCIAL` / `shell rejected`).
3. **Re-verificación (`agent:argos` vía `action:execute-process` `--resume-execution`):**
   - Reejecutar `verify-compiled-capsules --json` y emitir `validacion.md` actualizado tras confirmar `KA-TOR-01: APTO` y `DOC_EXECUTION: APTO`.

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
  "DOC_EXECUTION": "NO_APTO",
  "APTO_COHERENCE_EXECUTION_LITERALS": "NO_APTO",
  "KA-TOR-01": "NO_APTO",
  "F3_TECH_GATE": "NO_APTO",
  "global": "NO_APTO",
  "verdict": "blocked"
}
```
