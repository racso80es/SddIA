---
feature_name: aut-354
created: 2026-12-29
updated: 2026-12-29T21:52:00Z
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
global: NO_APTO
verdict: fail
approval_status: no_apto
delivery_state: rejected
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-session-prosthesis_subprocess+handoff-machine+mcp-git-status+repo-baseline-status
formal_execute_process: true
formal_evidence_detail: 'handoff machine prosthesis_subprocess @ 2026-12-29T20:51:57Z; verify-process-integrity: OK; session TECH=APTO GIT=APTO'
git_evidence_digest: bc730490122e264d7d3ed2c567cf7683
checks:
  global: NO_APTO
  branch: APTO
  git_changes: APTO
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC-1: APTO
  AC-2: NO_APTO
  AC-3: APTO
  AC-4: APTO
  AC-5: NO_APTO
  DOC_OBJECTIVES: APTO
  DOC_CLARIFY: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: NO_APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED_FILE: APTO
  KA_TOR_01: NO_APTO
oracle_evidence:
  oracle_red_log: docs/refactors/aut-354/oracle-red.log
  oracle_green_log: docs/refactors/aut-354/oracle-green.log
  aut354_execute_process_filter: '4 passed; exit 0 (ac1, ac3, unwrap, telegram missing)'
  aut354_sddia_aduana_filter: '5 passed; exit 0 (rbac deny/allow, empty policies, markers, toll)'
  sddia_aduana_lib: '104 passed; 0 failed; exit 0'
  execute_process_lib: '1396 passed; 0 failed; 1 ignored; exit 0'
  sddia_qa_lib: '173 passed; 0 failed; exit 0'
  cargo_rustflags: 'SddIA/.cargo/config.toml rustflags = ["-Dwarnings"]'
  verify_compiled_capsules: 'success: false; binary_count: 39; crate_count: 42; missing_count: 0; stale_count: 3; stale: execute-process, sddia-invoke, sddia-qa source_drift'
git_changes:
  branch: refactor/aut-354
  base: main
  source: mcp-git-manager-status+repo-baseline-status+.git/HEAD
  head_sha: ee3675d01c4c91105fa22666a6edf24e2f882e4d
  base_sha: ee3675d01c4c91105fa22666a6edf24e2f882e4d
  head_eq_main: true
  porcelain_count: 20
  porcelain_paths:
  - SddIA/engine/execute-process/src/engine/accept_pr.rs
  - SddIA/engine/execute-process/src/engine/agent_runtime.rs
  - SddIA/engine/execute-process/src/engine/capsule_seal.rs
  - SddIA/engine/execute-process/src/engine/capsules.rs
  - SddIA/engine/execute-process/src/engine/delivery_close.rs
  - SddIA/engine/execute-process/src/engine/handlers/telegram_fallback.rs
  - SddIA/engine/execute-process/src/engine/handlers/tracker_markdown_apply.rs
  - SddIA/engine/execute-process/src/engine/mod.rs
  - SddIA/engine/execute-process/src/engine/notify_humanized_pr_merged.rs
  - SddIA/engine/execute-process/src/engine/phase_capsules.rs
  - SddIA/engine/execute-process/src/engine/pull_request_review.rs
  - SddIA/engine/execute-process/src/engine/route_domain_core.rs
  - SddIA/engine/execute-process/src/engine/workspace_init.rs
  - SddIA/engine/sddia-aduana/src/engine/cerbero_di_rbac.rs
  - SddIA/engine/sddia-aduana/src/engine/execution_telemetry_peaje.rs
  - SddIA/engine/sddia-aduana/src/engine/invoke_capability.rs
  - SddIA/engine/execute-process/src/engine/aut354_oracles.rs
  - SddIA/engine/execute-process/src/engine/process_invoke_scope.rs
  - docs/audits/AUT-354.md
  - docs/refactors/aut-354/
blocking_findings:
- 'AC-5 / KA-TOR-01: live verify-compiled-capsules --json (debug y release) devolvió success: false, stale_count: 3, binary_count: 39 != crate_count: 42. Stale: execute-process, sddia-invoke, sddia-qa (source_drift). oracle-green.log e implementation.md declaran 42/42 stale 0; la evidencia viva contradice ese cierre.'
- 'AC-2: el oráculo de objectives/spec exige tests --lib de telegram fallback (cápsula ausente, fallo, éxito), fallback WASM git-manager con runtime doble (re-spawn) y test de fuentes de los 3 call sites OOS. Solo existen telegram ausente, markers de string y RBAC/peaje sobre stub. Faltan fallo/exito telegram, re-spawn de fallback y aserción OOS.'
non_blocking_findings:
- 'P7 AC-3 excluye el directorio tests/ del crate execute-process; Ola 0 fijó el mismo recorte (107988 líneas).'
- 'path_in_scope en workspace_init acepta todo .SddIA/ y las familias telemetry/orchestration/domain/progress tras el peaje anidado; mutación colateral no listada como CA.'
- 'execution_telemetry_peaje.rs (test) instala ports de aislamiento; queda fuera del corpus mutable cerrado de spec §7.'
- 'HEAD de refactor/aut-354 coincide con main (ee3675d0): la forja permanece uncommitted en el worktree.'
- 'sddia-qa run-cargo-test con varios -p solo ejecutó el último crate; Argos reejecutó cada --lib por separado.'
execution_id: b07cd326-51ca-4132-95ce-1410c0e09da0
---

# Validación — aut-354 (`AUT-354`)

Argos / Verificación. Evidence Bridge `prosthesis_subprocess` @ `2026-12-29T20:51:57Z`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (`verify-process-integrity: OK`; digest `bc730490122e264d7d3ed2c567cf7683`). **Global: NO_APTO**.

PBI leído: refine `038b262d-7734-4cb9-a889-8e6be3f41067` (`item.refined.md`, `verdict: refined`). Semilla: retirar `invoke_git_manager*` y `telegram_fallback::resolve_capsule_native`; enrutar `skill:git-manager` y el telegram de ese handler por `sddia-aduana::invoke_capability` bajo Cerbero y peaje `Raw_Execution_Finished`; preservar errores/`exitCode`; dejar intactos los 3 `invoke_tool_capsule_json`.

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | Live `sddia-qa run-cargo-test --json -- -p execute-process --lib aut354`: `aut354_ac1_retired_shortcuts` ok. El test recorre `SddIA/engine/**/*.rs` y exige 0 `invoke_git_manager` productivo y 0 `resolve_capsule_native` en `telegram_fallback.rs`. |
| AC-2 | NO_APTO | Cableado vivo: `skill_git_invoke[_for]` y `telegram_fallback` llaman `invoke_capability`; Cerbero de contexto de cápsula; peaje `finalize_invoke`; unwrap `success`/`offline`/`cápsula sin salida`; fail-soft PPR `status`; OOS L566 / L302 / digest intactos. Oráculos ejecutados: unwrap, telegram ausente, RBAC deny/allow git-manager, policies vacías, toll stub, markers. Faltan tests de telegram fallo/éxito, re-spawn fallback con runtime doble y aserción de fuentes OOS exigidos por objectives/spec. |
| AC-3 | APTO | Porcelain sin `SddIA/sddia-io`. Live `aut354_ac3_p7_line_budget` ok (presupuesto Ola 0 107988). `execute-process/Cargo.toml` sin deps nuevas. 0 handlers nuevos. |
| AC-4 | APTO | Live `--lib` con `-Dwarnings` de `SddIA/.cargo/config.toml`: `sddia-aduana` 104 passed; `execute-process` 1396 passed, 0 failed, 1 ignored; `sddia-qa` 173 passed; exit 0. |
| AC-5 | NO_APTO | Live `verify-compiled-capsules --json` (debug y release): `success: false`, `binary_count: 39`, `crate_count: 42`, `missing_count: 0`, `stale_count: 3` (`execute-process`, `sddia-invoke`, `sddia-qa` `source_drift`). Invariante CA-5 incumplida. |

## Aduana Evidence Bridge + KM

| Check | Estado | Nota |
|-------|--------|------|
| TECH_FORMAL_EXECUTE_PROCESS | APTO | Copia handoff machine: `formal_execute_process: true`; `verify-process-integrity: OK`; source `prosthesis_subprocess`. |
| GIT_EVIDENCE_VIA_GIT_MANAGER | APTO | Copia bridge; `git_manager_invoked: true`; digest `bc730490…`. Porcelain MCP `git_status` + `repo-baseline-status --json`. |
| RBAC_AUTHORING_KM_POLICY | APTO | `docs/todos/pending/` vacío; porcelain sin `docs/todos/**`; Argos no escribe KM. |
| branch | APTO | `.git/HEAD` → `refs/heads/refactor/aut-354`; `repo-baseline-status.branch` = `refactor/aut-354`. |
| git_changes | APTO | Worktree sucio en corpus de forja + persist_ref. `sddia-io` ausente del porcelain. HEAD aún igual a main (`ee3675d0`). |

## Auditoría estructural (path-assert)

- `capsules.rs` expone `skill_git_invoke` / `skill_git_invoke_for` hacia `invoke_capability` (`CapabilityKind::Skill`, `git-manager`, `prefer_wasm: true`); stdin congelado `operation_type` / `repository_path` / `operation_payload_json`; `req.repo` = `capsule_repo`.
- 10 módulos migrados (`accept_pr`, `agent_runtime`, `capsule_seal`, `delivery_close` L827/L1152, `tracker_markdown_apply`, `notify_humanized_pr_merged`, `phase_capsules`, `pull_request_review`, `route_domain_core`, `workspace_init`).
- `telegram_fallback.rs` usa `CapabilityKind::Tool`, `prefer_wasm: false`; cápsula ausente → `Ok((false, error))`; éxito `exit_code == 0 && body.success != false`.
- `invoke_capability.rs`: `validate_capsule_context_rbac` si policies no vacías; fallback markers git-manager en `DefaultCapsuleRuntime`.
- `run_process` instala `ProcessInvokeGuard`.
- 3 OOS: `route_domain_core.rs:566`, `notify_humanized_pr_merged.rs` (`invoke_send_telegram`), `handlers/email_noise_digest.rs` (`default_notify`) siguen en `invoke_tool_capsule_json`.

## Coherencia documental

Cascada presente: `objectives.md`, `clarify.md`, `spec.md`, `plan.md`, `implementation.md`, `execution.md`, `oracle-red.log`, `oracle-green.log`, `validacion.md`. `implementation.md` / `oracle-green.log` afirman KA-TOR 42/42 stale 0; la corrida viva de esta verificación lo desmiente (`DOC_IMPLEMENTATION: NO_APTO`). `tracker.provider: linear` → `pbi_archived: false`.

## Blueprint de corrección

```yaml
phases:
  - name: "Re-sellado KA-TOR-01"
    intent: "Rebuild selectivo release+debug de execute-process, sddia-qa y sddia-invoke; seal-capsules write_witness; verify-compiled-capsules hasta success true, binary_count == crate_count, stale_count 0."
    delegates_to: ["agent:tekton", "skill:shell-executor", "skill:git-manager"]
  - name: "Cerrar oráculos AC-2 faltantes"
    intent: "Añadir tests --lib de telegram fallo/exito, fallback git-manager con runtime doble y aserción de los 3 invoke_tool_capsule_json OOS; reejecutar --lib -Dwarnings."
    delegates_to: ["agent:tekton", "skill:shell-executor"]
  - name: "Alinear oráculo documental"
    intent: "Reescribir oracle-green.log e implementation.md con la salida viva de KA-TOR y de los --lib."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
```

## Veredicto

**fail** — AC-1, AC-3, AC-4 y aduana Evidence Bridge (TECH/GIT/KM/branch/git_changes) están APTO. AC-2 queda NO_APTO por oráculos mecánicos incompletos. AC-5 / KA-TOR-01 queda NO_APTO por `stale_count: 3`. Entrega no apta para cierre documental / DCC.
