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
  AC-7: NO_APTO
  AC-8: NO_APTO
  DOC_SPEC: APTO
  DOC_PLAN: NO_APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: NO_APTO
  DOC_ORACLE_RED_FILE: APTO
  DOC_ORACLE_GREEN_FILE: APTO
  P7_SCOPE: APTO
  KA-TOR-01: NO_APTO
git_changes:
- SddIA/engine/execute-process/src/engine/bounded_agent_memory.rs
- SddIA/engine/execute-process/src/engine/memory_atom_project.rs
- SddIA/engine/execute-process/src/engine/mod.rs
- SddIA/engine/execute-process/src/engine/relative_anchor.rs
- docs/audits/AUT-367.md
- docs/fixes/aut-367/
branch: fix/aut-367
branch_name: fix/aut-367
feature_name: aut-367
created: "2026-12-31"
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-367
tracker_ref: AUT-367
pbi_ref: AUT-367
execution_id: "167054cd-255e-45f7-8616-1685f1b130e3"
agent: argos
runtime_evidence_source: prosthesis_subprocess
formal_evidence_detail: "verify-process-integrity: OK"
git_evidence_digest: "b668349cc29df8b0415314d1793cc821"
git_manager_invoked: true
blocking_findings:
- "AC7_EXECUTE_PROCESS_LIB_P7_LINE_BUDGET: sddia-qa run-cargo-test -p execute-process --lib falla (exit_code=101, 1441 passed / 1 failed) en engine::aut354_oracles::aut354_ac3_p7_line_budget (109206 lineas > presupuesto Ola 0 109000)"
- "AC8_KA_TOR_01_STALE_CAPSULES: sddia-qa verify-compiled-capsules --json reporta success=false, stale_count=2 (execute-process:source_drift, sddia-qa:source_drift); rebuild debug+release no ejecutado"
- "DOC_CLOSURE_AND_UNCOMMITTED_WORKTREE: plan.md mantiene T0..T5 en status=pending, execution.md declara T4 blocked y T5 NO EJECUTADO (literal bloqueante de doc_closure), y los cambios siguen sin commit en fix/aut-367 (head_eq_main_eq_origin=true)"
non_blocking_findings:
- "PBI_FILE_NOT_MATERIALIZED: cuerpo del PBI AUT-367 no materializado en piloto (.SddIA/state/tracker-outbound/AUT-367.jsonl solo contiene eventos); alcance anclado en semilla y objectives.md"
- "DA2_TEST_HOST_PREFIX_LITERAL: en relative_anchor.rs (aut367_anchor_rejects_host_abs_and_da2), el prefijo de ruta raiz de usuario se declara como literal directo en lugar de concatenacion por char (D8); sin fallo en eda_event_token_hygiene"
- "DOCS_AUDITS_AUT367_PRESENT: docs/audits/AUT-367.md corresponde al artefacto automatico llm-interaction-audit"
- "OOS_IS_MEMORY_QUERY_PHASE_FEATURE_ONLY: is_memory_query_phase sigue limitado a process=feature (hallazgo fuera de alcance registrado en spec.md para agent:cumulo / Kaizen_Alert_Required; 0 escrituras en docs/todos/)"
---

# Validación — AUT-367 (Argos / Verificación)

## Dictamen

**global: NO_APTO** / **verdict: blocked** — Auditoría independiente sobre `fix/aut-367` sin mutación de código de producto. La corrección funcional del doble defecto C3 en `execute-process` es **correcta y está verificada**: el nuevo normalizador `relative_anchor::normalize_relative_file_anchor` (D1/D2), la cadena de semilla con fallback `description → pbi_body → compuesta` (D3), la prioridad `source_uri → identity normalizada → store_key` en `resolve_source_uri` (D4) y la proyección limpia con `source_uri = identity` para átomos `kind == "file"` (D5/D6) pasan **12/12 vacunas `aut367_`** (incluido el E2E de cruce `useful_hit_rate > 0.0`), junto con 88/88 tests `--lib` en `sddia-telemetry-rollup` y 19/19 esquemas en `verify-contracts-parity`.

No obstante, la entrega queda **bloqueada (`NO_APTO`)** por tres bloqueos verificados en vivo:

1. **AC-7 (`NO_APTO`)**: la regresión completa `sddia-qa run-cargo-test --json -- -p execute-process --lib` devuelve `exit_code: 101` (`1441 passed; 1 failed; 1 ignored`) por fallo de `engine::aut354_oracles::aut354_ac3_p7_line_budget` (`109206 líneas > presupuesto Ola 0 109000`), introducido por el incremento neto de líneas del fix.
2. **AC-8 / KA-TOR-01 (`NO_APTO`)**: `sddia-qa verify-compiled-capsules --json` falla (`success: false`, `stale_count: 2`, `binary_count: 41/43`) por deriva de fuentes en `execute-process` y `sddia-qa`; el rebuild debug + release no se ejecutó.
3. **Cierre documental y git (`DOC_PLAN` / `DOC_EXECUTION` `NO_APTO`)**: `plan.md` mantiene `T0..T5` en `status: pending`, `execution.md` contiene los literales bloqueantes de `doc_closure` (`blocked`, `NO EJECUTADO`) y los cambios permanecen sin commit sobre `fix/aut-367` (`head_eq_main_eq_origin: true`, `worktree_clean: false`).

## Aduana Argos — Evidence Bridge y KM (R1/R2/R3)

| Check | Veredicto | Evidencia |
|-------|-----------|-----------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | Copiado del bloque más reciente `### Runtime evidence (machine)` (`materialized_at: 2026-12-31T14:03:21Z`, `schema: kalma2-agent-runtime-evidence/v1`, `source: prosthesis_subprocess`, `formal_execute_process: true`, `formal_evidence_detail: "verify-process-integrity: OK"`, `notes: "handoff-git-apto"`). Reconfirmado en vivo vía MCP `run_check`: `sddia-qa verify-process-integrity` → `verify-process-integrity: OK`. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Copiado del bloque `### Runtime evidence (machine)` (`git_manager_invoked: true`, `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`, `git_evidence_digest: "b668349cc29df8b0415314d1793cc821"`). Reconfirmado en vivo vía MCP `git_status` y `sddia-qa repo-baseline-status --json`. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | 0 escrituras bajo `docs/todos/**` según `git_status`, `repo-baseline-status` y `fs_list` de `docs/todos/pending` (`[]`). |

## Matriz de Criterios de Aceptación

| AC | Estado | Evidencia auditada |
|----|--------|--------------------|
| **AC-1** | **APTO** | `relative_anchor.rs` implementa `normalize_relative_file_anchor` cumpliendo D2(a)–(f) e idempotencia (`n(n(x)) == n(x)`), sin I/O y registrado como `pub mod relative_anchor;` en `engine/mod.rs`. 4/4 vacunas `aut367_anchor_*` en verde. |
| **AC-2** | **APTO** | `resolve_source_uri` en `bounded_agent_memory.rs` aplica el orden `source_uri` (con abstención si es absoluta de host) → `identity` vía `normalize_relative_file_anchor` → `store_key` / `source_hint` → `memory://`. Vacunas `aut367_source_uri_prefers_identity_over_store_key` y `aut367_source_uri_explicit_and_abs_unchanged` en verde. |
| **AC-3** | **APTO** | `memory_query_seed_from_inputs` evalúa `refined_requirements → bug_summary → refactor_goal → description → pbi_body` y fallback compuesto `[pbi_ref ∨ tracker_ref, feature_name, persist_ref]` con `truncate_chars(.., 512)`. Vacunas `aut367_seed_fallback_chain` y `aut367_seed_truncates_on_char_boundary` en verde. |
| **AC-4** | **APTO** | `project_passive_coactivation` en `memory_atom_project.rs` normaliza `identity` para `kind == "file"`, emite `"source_uri": p` conservando `"store_key"` e id lógico `capability:file:{p}`, salta tokens no rescatables (`skipped += 1`) y mantiene otros `kind` sin `source_uri`. Vacunas `aut367_coactivation_file_emits_source_uri`, `aut367_coactivation_dirty_file_skipped_capsule_unchanged` y `coactivation_omits_empty_identity` en verde. |
| **AC-5** | **APTO** | `collect_relative_files_from_value` y la extracción de `persist_ref`/`feature_persist_ref` en `build_passive_coactivation_snapshot` delegan en `normalize_relative_file_anchor` (eliminado `path_token_is_relative`). Vacunas `aut367_snapshot_filters_dirty_phase_strings` y `coactivation_snapshot_from_receipts` en verde. |
| **AC-6** | **APTO** | `aut367_e2e_projected_file_atom_crosses_evidence` verifica el circuito completo proyección (mock) → `query_bounded_atoms` (`source_uri == "docs/features/demo"`) → `InjectedAtomAnchorDto::from_bounded_provenance` (`path_hint == Some("docs/features/demo")`) → `anchor_crosses == true` → `aggregate_memory_samples_with_evidence` con `useful_hit_rate > 0.0`. |
| **AC-7** | **NO_APTO** | `sddia-qa run-cargo-test --json -- -p execute-process --lib` falla (`exit_code: 101`, `1441 passed; 1 failed; 1 ignored`): falla `engine::aut354_oracles::aut354_ac3_p7_line_budget` (`109206 líneas > presupuesto Ola 0 109000`). Las vacunas funcionales de `bounded_agent_memory` y `memory_atom_project` pasan dentro de los 1441 tests verdes. |
| **AC-8** | **NO_APTO** | `P7_SCOPE` cumplido (solo los 4 ficheros de `execute-process` + `docs/fixes/aut-367/` + `docs/audits/AUT-367.md`; 0 cambios en `.SddIA/telemetry/`, `.SddIA/vector_store/`, `docs/todos/` ni `sddia-telemetry-rollup`), pero `verify-compiled-capsules --json` falla con `stale_count: 2` (`execute-process`, `sddia-qa`) al no haberse ejecutado el rebuild KA-TOR-01 debug+release, y el árbol de trabajo permanece sin commit. |

## Re-verificación independiente (Argos vía MCP `run_check`)

- `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut367_` → `exit_code: 0`, **12 passed; 0 failed**.
- `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib` → `exit_code: 101`, **1441 passed; 1 failed; 1 ignored** (`engine::aut354_oracles::aut354_ac3_p7_line_budget`: `109206 líneas > presupuesto Ola 0 109000`).
- `SddIA/target/release/sddia-qa run-cargo-test --json -- -p sddia-telemetry-rollup --lib` → `exit_code: 0`, **88 passed; 0 failed**.
- `SddIA/target/release/sddia-qa verify-compiled-capsules --json` → `exit_code: 1`, `success: false`, `binary_count: 41`, `crate_count: 43`, `profiles_checked: ["release", "debug"]`, `stale_count: 2` (`execute-process:source_drift`, `sddia-qa:source_drift`).
- `SddIA/target/release/sddia-qa verify-process-integrity` → `verify-process-integrity: OK`.
- `SddIA/target/release/sddia-qa verify-contracts-parity --json` → `ok: true`, `checked_schemas: 19`, `errors: []`.
- `SddIA/target/release/sddia-qa gate-entity-no-anemia --json --if-touched` → `ok: true`, `violation_count: 0`.
- `SddIA/target/release/sddia-qa gate-allowlist-ratchet --json` → `ok: true`, `violations: []`.
- `SddIA/target/release/sddia-qa repo-baseline-status --json` → `branch: "fix/aut-367"`, `head_short: "02fe1e0f"`, `head_eq_main_eq_origin: true`, `worktree_clean: false`, `porcelain_count: 6`.

## git_changes y branch

- **branch**: `fix/aut-367` (`head_short: 02fe1e0f`, `head_eq_main_eq_origin: true`, cambios aún sin commit en working tree).
- **Superficie productiva (4 ficheros)**:
  - `SddIA/engine/execute-process/src/engine/relative_anchor.rs` (nuevo)
  - `SddIA/engine/execute-process/src/engine/mod.rs` (modificado)
  - `SddIA/engine/execute-process/src/engine/bounded_agent_memory.rs` (modificado)
  - `SddIA/engine/execute-process/src/engine/memory_atom_project.rs` (modificado)
- **Artefactos de persistencia**: `docs/fixes/aut-367/` (`objectives.md`, `spec.md`, `plan.md`, `implementation.md`, `execution.md`, `oracle-red.log`, `oracle-green.log`, `validacion.md`) y `docs/audits/AUT-367.md`.

## Auditoría documental bajo `docs/fixes/aut-367/`

- `spec.md`: D1–D8 y AC-1..AC-8 completos (`dedalo_verdict: ok`).
- `plan.md`: **NO_APTO** para cierre — `phases` `T0..T5` permanecen en `status: pending`.
- `implementation.md`: presente y coherente; documenta pendientes de rebuild y presupuesto LOC.
- `execution.md`: **NO_APTO** para cierre — registra `T4 regresión --lib: blocked`, `T5 rebuild KA-TOR-01: NO EJECUTADO` y `verify-compiled-capsules: fail` (`stale_count: 2`).
- `oracle-red.log` y `oracle-green.log`: presentes, veraces y sin rutas absolutas de host.

## Acciones de remediación requeridas para re-validación APTO

1. **Resolver `aut354_ac3_p7_line_budget` (AC-7)**: compactar/podar >= 206 líneas en `SddIA/engine/execute-process` (o mover/refactorizar tests bajo un directorio `tests/` excluido por `walkdir_rs`, o ajustar el presupuesto si está autorizado por gobierno) hasta que `sddia-qa run-cargo-test --json -- -p execute-process --lib` cierre en `exit_code: 0`.
2. **Cerrar KA-TOR-01 (AC-8)**: recompilar en host autorizado `execute-process` y `sddia-qa` en perfiles `debug` y `release` hasta obtener `verify-compiled-capsules --json` con `success: true` y `stale_count: 0`.
3. **Cerrar documentación y commits**: actualizar `plan.md` (`T0..T5: done`), actualizar `execution.md` y `oracle-green.log` sin literales bloqueantes de `doc_closure`, y registrar los commits en `fix/aut-367` vía `skill:git-manager`.
