---
feature_name: aut-354
created: 2026-12-29
updated: 2026-12-29T21:45:00Z
process: refactorization
phase: Verificación
agent: argos
agents: argos
branch: refactor/aut-354
branch_name: refactor/aut-354
persist_ref: docs/refactors/aut-354
tracker_provider: linear
tracker_ref: AUT-354
pbi_ref: AUT-354
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
approval_status: apto
delivery_state: verified
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-session-prosthesis_subprocess+handoff-machine+mcp-git-status
formal_execute_process: true
formal_evidence_detail: 'handoff machine prosthesis_subprocess @ 2026-12-29T21:35:26Z; verify-process-integrity: OK; session TECH=APTO GIT=APTO'
git_evidence_digest: e4af0315cc6738ca445782c94b16d747
checks:
  result: APTO
  global: APTO
  branch: APTO
  git_changes: APTO
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC-1: APTO
  AC-2: APTO
  AC-3: APTO
  AC-4: APTO
  AC-5: APTO
  DOC_OBJECTIVES: APTO
  DOC_CLARIFY: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED_FILE: APTO
  KA_TOR_01: APTO
oracle_evidence:
  oracle_red_log: docs/refactors/aut-354/oracle-red.log
  oracle_green_log: docs/refactors/aut-354/oracle-green.log
  aut354_execute_process: 6 passed; exit 0
  aut354_sddia_aduana: 6 passed; exit 0
  sddia_aduana_lib: 105 passed; exit 0
  execute_process_lib: 1398 passed; 0 failed; 1 ignored; exit 0
  sddia_qa_lib: 173 passed; exit 0
  verify_compiled_capsules: 'success: true; binary_count: 42; crate_count: 42; missing_count: 0; stale_count: 0'
  pr_ci: 'PR #676 head 9c75d745 ci_green true; native-build SUCCESS'
git_changes:
  branch: refactor/aut-354
  base: main
  source: mcp-git-manager-status+repo-baseline-status
  head_sha: 9c75d745b20bfa24f4116c89027222f0de0a6df1
  base_sha: ee3675d01c4c91105fa22666a6edf24e2f882e4d
  porcelain_paths:
  - docs/refactors/aut-354/clarify.md
  - docs/refactors/aut-354/execution.md
  - docs/refactors/aut-354/implementation.md
  - docs/refactors/aut-354/objectives.md
  - docs/refactors/aut-354/oracle-green.log
  - docs/refactors/aut-354/plan.md
  - docs/refactors/aut-354/spec.md
  - docs/refactors/aut-354/validacion.md
  - docs/refactors/aut-354/_agent_handoff.md
  delivery_paths:
  - SddIA/engine/sddia-aduana/src/engine/invoke_capability.rs
  - SddIA/engine/sddia-aduana/src/engine/cerbero_di_rbac.rs
  - SddIA/engine/execute-process/src/engine/capsules.rs
  - SddIA/engine/execute-process/src/engine/process_invoke_scope.rs
  - SddIA/engine/execute-process/src/engine/mod.rs
  - SddIA/engine/execute-process/src/engine/aut354_oracles.rs
  - SddIA/engine/execute-process/src/engine/handlers/telegram_fallback.rs
  - SddIA/engine/execute-process/src/engine/accept_pr.rs
  - SddIA/engine/execute-process/src/engine/agent_runtime.rs
  - SddIA/engine/execute-process/src/engine/capsule_seal.rs
  - SddIA/engine/execute-process/src/engine/delivery_close.rs
  - SddIA/engine/execute-process/src/engine/handlers/tracker_markdown_apply.rs
  - SddIA/engine/execute-process/src/engine/notify_humanized_pr_merged.rs
  - SddIA/engine/execute-process/src/engine/phase_capsules.rs
  - SddIA/engine/execute-process/src/engine/pull_request_review.rs
  - SddIA/engine/execute-process/src/engine/route_domain_core.rs
  - SddIA/engine/execute-process/src/engine/workspace_init.rs
  - docs/audits/AUT-354.md
  - docs/refactors/aut-354/
blocking_findings: []
non_blocking_findings:
- P7 AC-3 excluye el directorio tests/ del crate execute-process (recorte fijado en Ola 0; presupuesto 107988).
- 'run_check no inyecta RUSTFLAGS=-Dwarnings; AC-4 se acredita con --lib exit 0 de los tres crates y CI PR #676 native-build SUCCESS sobre 9c75d745.'
- git-manager diff_name_only no está en whitelist MCP/run_check; AC-3 sddia-io se acredita con porcelain sin ese árbol.
- verify-compiled-capsules se invocó sin poder inyectar SDDIA_ALLOW_STALE_RUNTIME=0; JSON success true, stale_count 0, 42/42.
validated_base_sha: ee3675d01c4c91105fa22666a6edf24e2f882e4d
validated_head_sha: 04f6cb50eca43f55f4216422e5e5de8e10dc1760
execution_id: 815d72b6-dc5c-4922-8598-32e4e5464d0f
validated_tree_sha: 58abbace34ae7e2b4d5f129d90aa183a65192064
diff_digest: sha256:ca747436a4fb0e6fe90795faa30fb55e52c92b35b231568822d054d938ca2d78
---

# Validación — aut-354 (`AUT-354`)

Argos / Verificación. Evidence Bridge `prosthesis_subprocess` @ `2026-12-29T21:35:26Z`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (`verify-process-integrity: OK`; digest `e4af0315cc6738ca445782c94b16d747`). **Global: APTO**. **verdict: ok**.

PBI leído: canal refine-item `038b262d-7734-4cb9-a889-8e6be3f41067` (`item.refined.md`, `refinement: refined`, `open_questions: []`) y `.SddIA/state/tracker-outbound/AUT-354.jsonl`. Semilla: retirar `invoke_git_manager*` y `telegram_fallback::resolve_capsule_native`; enrutar `skill:git-manager` y telegram de fallback por `sddia-aduana::invoke_capability` bajo Cerbero y peaje `Raw_Execution_Finished`.

HEAD auditado: `refactor/aut-354` @ `9c75d745b20bfa24f4116c89027222f0de0a6df1` (base `ee3675d01c4c91105fa22666a6edf24e2f882e4d`).

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | Live `sddia-qa run-cargo-test --json -- -p execute-process --lib aut354`: `aut354_ac1_retired_shortcuts` ok. 0 `invoke_git_manager` bajo `SddIA/engine/` y 0 `resolve_capsule_native` en `telegram_fallback.rs` (oráculo mecánico; el scan ignora `aut354_oracles.rs`). |
| AC-2 | APTO | Helper `skill_git_invoke[_for]` y `telegram_fallback` llaman `invoke_capability`. Unwrap success/offline/Err, telegram ausente/fallo/éxito, RBAC deny/allow, fallback markers y peaje: 12/12 `aut354*` ok. 3 call sites OOS `invoke_tool_capsule_json("send-telegram-notification")` intactos (`aut354_ac2_oos_telegram_invoke_tool_capsule_json_intact`). |
| AC-3 | APTO | Porcelain sin `SddIA/sddia-io`. `aut354_ac3_p7_line_budget` ok (presupuesto Ola 0). `execute-process/Cargo.toml` sin deps nuevas de infraestructura. 0 handlers nuevos en `handlers/`. |
| AC-4 | APTO | Live `--lib`: `sddia-aduana` 105 passed; `execute-process` 1398 passed, 0 failed, 1 ignored; `sddia-qa` 173 passed; exit 0. CI PR #676 sobre `9c75d745`: `ci_green: true`, `native-build` SUCCESS. |
| AC-5 | APTO | Live `verify-compiled-capsules --json`: `success: true`, `binary_count == crate_count == 42`, `missing_count: 0`, `stale_count: 0`, perfiles release+debug. |

## Aduana Evidence Bridge + KM

| Check | Estado | Nota |
|-------|--------|------|
| TECH_FORMAL_EXECUTE_PROCESS | APTO | Copia handoff machine: `formal_execute_process: true`; `verify-process-integrity: OK`; source `prosthesis_subprocess`. |
| GIT_EVIDENCE_VIA_GIT_MANAGER | APTO | Copia bridge; `git_manager_invoked: true`; digest `e4af0315…`. Porcelain MCP `git_status` + `repo-baseline-status --json`. |
| RBAC_AUTHORING_KM_POLICY | APTO | `docs/todos/pending/` vacío; sin ficheros AUT-354 bajo `docs/todos/**`; Argos no escribe semillas KM. |
| branch | APTO | `.git/HEAD` → `refs/heads/refactor/aut-354`; HEAD `9c75d745…` ≠ main `ee3675d0…`. |
| git_changes | APTO | Worktree sucio solo en persist_ref. Forja: fachada aduana, helper git, telegram fallback, ámbito `run_process`, oráculos. `sddia-io` ausente del porcelain. |

## Auditoría estructural (path-assert)

- `capsules.rs`: `skill_git_invoke` / `skill_git_invoke_for` → `invoke_capability` Skill `git-manager`, `prefer_wasm: true`; stdin congelado `operation_type` / `repository_path` / `operation_payload_json`; `unwrap_git_manager_body` reescribe `cápsula sin salida` → `git-manager sin salida`; el `Result` caller no lee `exit_code`.
- `invoke_capability.rs`: `validate_capsule_context_rbac` si policies no vacías; fallback WASM→nativo git-manager por markers; `finalize_invoke` → peaje.
- `run_process` instala `ProcessInvokeGuard`; policies = ámbito ∪ `context[]` del genoma.
- `telegram_fallback.rs`: `CapabilityKind::Tool`, `prefer_wasm: false`; cápsula ausente → `Ok((false, error))`; éxito `exit_code == 0 && success != false`.
- Call sites migrados leídos: `accept_pr`, `agent_runtime` (`_for`), `capsule_seal`, `delivery_close`, `tracker_markdown_apply`, `notify_humanized_pr_merged`, `phase_capsules`, `pull_request_review`, `route_domain_core`, `workspace_init`.

## Coherencia documental

Cascada presente: `objectives.md`, `clarify.md`, `spec.md`, `plan.md`, `implementation.md`, `execution.md`, `oracle-red.log`, `oracle-green.log`, `validacion.md`. Frontmatter YAML en la cascada. `tracker.provider: linear` → `pbi_archived: false`.

## Veredicto

**ok** — AC-1..AC-5, KA-TOR-01 y aduana Evidence Bridge (TECH/GIT/KM/branch/git_changes) están APTO. Entrega apta para cierre documental / DCC.