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
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED_FILE: APTO
  DOC_ORACLE_GREEN_FILE: APTO
  P7_SCOPE: APTO
  KA-TOR-01: APTO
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
created: 2026-12-31
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-367
tracker_ref: AUT-367
pbi_ref: AUT-367
execution_id: 167054cd-255e-45f7-8616-1685f1b130e3
agent: argos
runtime_evidence_source: native_state
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: b668349cc29df8b0415314d1793cc821
git_manager_invoked: true
blocking_findings: []
non_blocking_findings:
- 'PBI_FILE_NOT_MATERIALIZED: cuerpo del PBI AUT-367 no materializado en piloto (.SddIA/state/tracker-outbound/AUT-367.jsonl solo contiene eventos); alcance anclado en semilla y objectives.md'
- 'TEST_CONSOLIDATION_FOR_P7_LINE_BUDGET: las 12 funciones de test inicialmente proyectadas en plan.md se consolidaron en 6 tests aut367_* manteniendo 100% de las aserciones de AC-1..AC-6 para respetar el presupuesto Ola 0 de aut354_ac3_p7_line_budget (<= 109000 LOC)'
- 'DA2_TEST_HOST_PREFIX_LITERAL: en relative_anchor.rs (aut367_anchor_ok_bad_idempotent), el caso negativo de ruta POSIX de usuario se expresa como literal directo mientras el caso Windows usa concatenacion por char; eda_event_token_hygiene pasa sin incidencias'
- 'EVOL_AUTO_SEAL_PENDING_DCC: gate-evolution --range reporta EVOL_MATERIAL_UNREGISTERED en los 4 ficheros de producto de execute-process; el sello de evolucion corresponde al cierre DCC'
- 'IMPLEMENTATION_MD_STALE_PENDING_NOTE: implementation.md conserva una seccion final ''Pendiente fuera de este diff'' previa a la remediacion en host (AC-7 y AC-8 ya cerrados y verificados en vivo)'
- 'DOCS_AUDITS_AUT367_PRESENT: docs/audits/AUT-367.md corresponde al artefacto automatico llm-interaction-audit'
- 'OOS_IS_MEMORY_QUERY_PHASE_FEATURE_ONLY: is_memory_query_phase sigue limitado a process=feature (hallazgo fuera de alcance registrado en spec.md para agent:cumulo / Kaizen_Alert_Required; 0 escrituras en docs/todos/)'
validated_base_sha: 02fe1e0f95ef7b6f163af7468bb5054746388ccd
validated_head_sha: efbc5f71ae4cbd9b729e32819d41b8f600365f77
validated_tree_sha: fa11a4a82b41292cc189bdf9738e49b01ae23b56
diff_digest: sha256:71c3a7dbf4b7d0eb3cd1d0df439825af90da186df11c0c1c644111d601e516ad
---

# Validación — AUT-367 (Argos / Verificación)

## Dictamen

**global: APTO** / **verdict: ok** — Auditoría independiente sobre `fix/aut-367` (`02fe1e0f..d0fa65b7`) tras la remediación en host Tekton de AC-7 (presupuesto LOC) y AC-8 (KA-TOR-01, cierre documental y commits), sin mutación de código de producto. La corrección del doble defecto C3 en `execute-process` es correcta y completa: `relative_anchor::normalize_relative_file_anchor` (D1/D2) actúa como fuente única de normalización para anclas relativas cruzables (`docs/`, `SddIA/`, `.SddIA/` excluyendo prefijos efímeros DA-2), `memory_query_seed_from_inputs` amplía la cadena con `description → pbi_body → compuesta` (D3), `resolve_source_uri` antepone `identity` normalizada a `store_key` manteniendo la prioridad de `source_uri` explícito y la abstención ante rutas absolutas (D4), y `memory_atom_project` proyecta átomos `kind == "file"` limpios con `"source_uri": identity` descartando tokens no rescatables (D5/D6).

La re-verificación independiente en vivo vía MCP `run_check` (`sddia-qa`) confirma **6/6 vacunas `aut367_`** (incluido el E2E de cruce `useful_hit_rate > 0.0`), **1436/1436** en `execute-process --lib` (incluyendo `aut354_ac3_p7_line_budget`), **88/88** en `sddia-telemetry-rollup --lib`, **187/187** en `sddia-qa --lib`, paridad de contratos **19/19**, y **KA-TOR-01 verde en 43/43 cápsulas** (`profiles_checked: ["release", "debug"]`, `stale_count: 0`, `missing_count: 0`).

## Aduana Argos — Evidence Bridge y KM (R1/R2/R3)

| Check | Veredicto | Evidencia |
|-------|-----------|-----------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | Copiado del bloque más reciente `### Runtime evidence (machine)` (`materialized_at: 2026-12-31T14:14:32Z`, `schema: kalma2-agent-runtime-evidence/v1`, `source: native_state`, `formal_execute_process: true`, `formal_evidence_detail: "verify-process-integrity: OK"`, `notes: "handoff-git-apto; handoff-formal-scan; idempotent-hit"`). Reconfirmado en vivo vía MCP `run_check`: `sddia-qa verify-process-integrity` → `verify-process-integrity: OK`. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Copiado del bloque `### Runtime evidence (machine)` (`git_manager_invoked: true`, `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`, `git_evidence_digest: "b668349cc29df8b0415314d1793cc821"`). Reconfirmado en vivo vía MCP `git_status` y `sddia-qa repo-baseline-status --json`. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | 0 escrituras bajo `docs/todos/**` según `git_status`, `repo-baseline-status`, `gate-evolution --range` y `fs_list` de `docs/todos/pending` (`[]`). |

## Matriz de Criterios de Aceptación

| AC | Estado | Evidencia auditada |
|----|--------|--------------------|
| **AC-1** | **APTO** | `SddIA/engine/execute-process/src/engine/relative_anchor.rs` implementa `normalize_relative_file_anchor` cumpliendo D2(a)–(f) e idempotencia (`n(n(x)) == n(x)`), sin I/O y registrado como `pub mod relative_anchor;` en `engine/mod.rs`. Verificado por `aut367_anchor_ok_bad_idempotent` (filas `Some`, filas `None`, rutas absolutas de host y prefijos DA-2). |
| **AC-2** | **APTO** | `resolve_source_uri` en `bounded_agent_memory.rs` aplica `source_uri` explícito (con abstención si es absoluta de host) → `identity` vía `normalize_relative_file_anchor` → `store_key` / `source_hint` → `memory://`. Verificado por `aut367_source_uri_prefers_identity_over_store_key` y las vacunas existentes `ac2_provenance_fail_abstains` y `ac3_fragment_has_provenance_fields`. |
| **AC-3** | **APTO** | `memory_query_seed_from_inputs` evalúa `refined_requirements → bug_summary → refactor_goal → description → pbi_body` y fallback compuesto `[pbi_ref ∨ tracker_ref, feature_name, persist_ref]` con `truncate_chars(.., 512)` por frontera de `char`. Verificado por `aut367_seed_fallback_chain` (tabla locked completa + multibyte > 512 chars). |
| **AC-4** | **APTO** | `project_passive_coactivation` en `memory_atom_project.rs` normaliza `identity` para `kind == "file"`, emite `"source_uri": p` conservando `"store_key"` e id lógico `capability:file:{p}`, salta tokens no rescatables (`skipped += 1`) y mantiene otros `kind` sin `"source_uri"`. Verificado por `aut367_coactivation_file_emits_source_uri` y `coactivation_omits_empty_identity`. |
| **AC-5** | **APTO** | `collect_relative_files_from_value` y la extracción de `persist_ref`/`feature_persist_ref` en `build_passive_coactivation_snapshot` delegan en `normalize_relative_file_anchor` (eliminado `path_token_is_relative`). Verificado por `aut367_snapshot_filters_dirty_phase_strings` y `coactivation_snapshot_from_receipts`. |
| **AC-6** | **APTO** | `aut367_e2e_projected_file_atom_crosses_evidence` verifica el circuito completo proyección (mock) → `query_bounded_atoms` (`source_uri == "docs/features/demo"`) → `InjectedAtomAnchorDto::from_bounded_provenance` → `anchor_crosses == true` con evidencia `"docs/features/demo/spec.md"` → `aggregate_memory_samples_with_evidence` con `useful_hit_rate > 0.0`. |
| **AC-7** | **APTO** | `sddia-qa run-cargo-test --json -- -p execute-process --lib` → `exit_code: 0`, **1436 passed; 0 failed; 1 ignored** (incluyendo `engine::aut354_oracles::aut354_ac3_p7_line_budget`, `eda_event_token_hygiene` y todas las vacunas de regresión de `bounded_agent_memory` y `memory_atom_project`). Confirmado también `sddia-telemetry-rollup --lib` (88/88) y `sddia-qa --lib` (187/187). |
| **AC-8** | **APTO** | KA-TOR-01 verificado vía `sddia-qa verify-compiled-capsules --json` → `success: true`, `binary_count: 43`, `crate_count: 43`, `profiles_checked: ["release", "debug"]`, `stale_count: 0`, `missing_count: 0`. Alcance del diff verificado por `gate-evolution --range`, `verify-diff-digest` y `repo-baseline-status`: exactamente los 4 ficheros de `execute-process` + `docs/fixes/aut-367/` (+ `docs/audits/AUT-367.md` automático); 0 cambios bajo `.SddIA/telemetry/`, `.SddIA/vector_store/`, `docs/todos/` ni `sddia-telemetry-rollup`. |

## Re-verificación independiente (Argos vía MCP `run_check`)

- `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut367_` → `exit_code: 0`, **6 passed; 0 failed**.
- `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut354_ac3_p7_line_budget` → `exit_code: 0`, **1 passed; 0 failed**.
- `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib` → `exit_code: 0`, **1436 passed; 0 failed; 1 ignored**.
- `SddIA/target/release/sddia-qa run-cargo-test --json -- -p sddia-telemetry-rollup --lib` → `exit_code: 0`, **88 passed; 0 failed**.
- `SddIA/target/release/sddia-qa run-cargo-test --json -- -p sddia-qa --lib` → `exit_code: 0`, **187 passed; 0 failed**.
- `SddIA/target/release/sddia-qa verify-compiled-capsules --json` → `exit_code: 0`, `success: true`, `binary_count: 43`, `crate_count: 43`, `profiles_checked: ["release", "debug"]`, `stale_count: 0`, `missing_count: 0`.
- `SddIA/target/release/sddia-qa verify-process-integrity` → `verify-process-integrity: OK`.
- `SddIA/target/release/sddia-qa verify-contracts-parity --json` → `ok: true`, `checked_schemas: 19`, `errors: []`.
- `SddIA/target/release/sddia-qa gate-entity-no-anemia --json --if-touched` → `ok: true`, `violation_count: 0`.
- `SddIA/target/release/sddia-qa gate-allowlist-ratchet --json` → `ok: true`, `violations: []`.
- `SddIA/target/release/sddia-qa verify-diff-digest --json` → `ok: true`, `merge_base: "02fe1e0f95ef7b6f163af7468bb5054746388ccd"`, `head_sha: "d0fa65b7ccfe6ad81d5d1d4ffbd1468662342fd7"`.
- `SddIA/target/release/sddia-qa repo-baseline-status --json` → `branch: "fix/aut-367"`, `head_short: "d0fa65b7"`, `head_eq_main_eq_origin: false`.

## git_changes y branch

- **branch**: `fix/aut-367` (`merge_base: 02fe1e0f`, `HEAD: d0fa65b7`).
- **Superficie productiva (4 ficheros)**:
  - `SddIA/engine/execute-process/src/engine/relative_anchor.rs` (nuevo)
  - `SddIA/engine/execute-process/src/engine/mod.rs` (modificado)
  - `SddIA/engine/execute-process/src/engine/bounded_agent_memory.rs` (modificado)
  - `SddIA/engine/execute-process/src/engine/memory_atom_project.rs` (modificado)
- **Artefactos de persistencia**: `docs/fixes/aut-367/` (`objectives.md`, `spec.md`, `plan.md`, `implementation.md`, `execution.md`, `oracle-red.log`, `oracle-green.log`, `validacion.md`) y `docs/audits/AUT-367.md`.
- **Sello diff (`validated_tree_sha` / `diff_digest`)**: pendiente de la fase posterior `Sello diff validacion` en DCC (`verify-diff-digest`: `ok: true`, `checked: []`).

## Auditoría documental bajo `docs/fixes/aut-367/`

- `spec.md`: D1–D8 y AC-1..AC-8 completos (`dedalo_verdict: ok`).
- `plan.md`: fases `T0..T5` todas en `status: done` (0 fases abiertas).
- `execution.md`: cerrado, coherente y libre de literales bloqueantes de `doc_closure`.
- `implementation.md`: presente y coherente con los 4 ficheros de producto (conserva una nota previa sobre pendientes de rebuild/LOC ya resueltos).
- `oracle-red.log` y `oracle-green.log`: presentes, veraces y libres de rutas absolutas de host.

## Hallazgos bloqueantes

Ninguno.

## Hallazgos no bloqueantes

1. `PBI_FILE_NOT_MATERIALIZED` — el cuerpo del PBI `AUT-367` no está materializado en el piloto (`.SddIA/state/tracker-outbound/AUT-367.jsonl` solo contiene eventos); el alcance quedó anclado en la semilla y `objectives.md`.
2. `TEST_CONSOLIDATION_FOR_P7_LINE_BUDGET` — las 12 vacunas propuestas en `plan.md` se consolidaron en 6 tests `aut367_*` cubriendo el 100% de los casos de las tablas locked y E2E para cumplir `aut354_ac3_p7_line_budget`.
3. `DA2_TEST_HOST_PREFIX_LITERAL` — en `relative_anchor.rs`, el caso negativo POSIX usa literal directo mientras el caso Windows usa concatenación por `char`; `eda_event_token_hygiene` pasa sin error.
4. `EVOL_AUTO_SEAL_PENDING_DCC` — `gate-evolution --range` señala `EVOL_MATERIAL_UNREGISTERED` en los 4 ficheros de producto; el correlato de evolución se materializa en DCC.
5. `IMPLEMENTATION_MD_STALE_PENDING_NOTE` — `implementation.md` conserva la nota previa de pendientes de rebuild y presupuesto LOC ya cerrados en host Tekton.
6. `DOCS_AUDITS_AUT367_PRESENT` — `docs/audits/AUT-367.md` corresponde al artefacto automático `llm-interaction-audit`.
7. `OOS_IS_MEMORY_QUERY_PHASE_FEATURE_ONLY` — `is_memory_query_phase` sigue restringido a `process=feature` (fuera de alcance, registrado en `spec.md` para `agent:cumulo` / `Kaizen_Alert_Required`; 0 escrituras en `docs/todos/`).