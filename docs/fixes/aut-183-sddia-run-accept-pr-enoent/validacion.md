---
global: APTO
verdict: ok
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC1_LAUNCHER_ACCEPT_PR_NO_ENOENT: APTO
  AC2_REGRESSION_WRAPPER_VACUNA: APTO
  AC3_TESTS_KA_TOR_DA2: APTO
branch: fix/aut-183-sddia-run-accept-pr-enoent
branch_name: fix/aut-183-sddia-run-accept-pr-enoent
feature_name: aut-183-sddia-run-accept-pr-enoent
created: 2026-12-06
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-183-sddia-run-accept-pr-enoent
tracker_ref: AUT-183
document_id: PBI-CORE-SDDIA-RUN-ACCEPT-PR-ENOENT
execution_id: 1f1aec78-2295-40e3-9ebe-26dd491cb71d
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: 96620690cd0389cfdf5c3f153e44f531
git_evidence_source: prosthesis_subprocess
validated_base_sha: 499f9f942f438557468b99efbff052572e8d74f3
validated_head_sha: 9f1f94c8925c72b21d433558c38e2b6faa2cc6f5
validated_tree_sha: 562d90758ffd11f564ef9ea011a021ce9b574634
diff_digest: sha256:64c0eff463f95d49b5713def73ee5f157ff74a8008f416a4ff0c1e71ac7d1b8f
---

# Validación — AUT-183 (Argos / Verificación)

## global

**APTO** (`ok`) — El lanzador canónico `./sddia-run.sh` descarta pin foráneo y prefiere `release` con gate stale inactivo; `--inputs-file` tipifica el path; vacuna T1–T4 verde vía oráculo Cerbero. Evidence Bridge R1/R2 y KM R3 en verde.

| Campo | Valor |
|-------|-------|
| process / phase | `bug-fix` / Verificación |
| execution_id | `1f1aec78-2295-40e3-9ebe-26dd491cb71d` |
| branch_name | `fix/aut-183-sddia-run-accept-pr-enoent` |
| persist_ref | `docs/fixes/aut-183-sddia-run-accept-pr-enoent` (PersistKind::Fix) |

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` → Runtime evidence (machine) `2026-12-06T06:51:08Z`, `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Sesión Argos: mismo veredicto. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque prosthesis (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `git_evidence_digest: 96620690cd0389cfdf5c3f153e44f531`). No se inventa stdout. MCP `git_status` materializado en esta auditoría. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Auditoría **solo** `docs/todos/**`: `pending/` vacío; porcelain MCP **sin** paths bajo `docs/todos/**`; Tekton/Argos/Dedalo sin writes KM. Cumulo / `Kaizen_Alert_Required` no requeridos. Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Resultado | Evidencia |
|----|-----------|-----------|
| AC-1 | **APTO** | `sddia-run.sh`: `_sddia_discard_foreign_orchestrator_pin` + `cd` antes de `exec`. `sddia_shell_lib.sh`: con gate stale inactivo y ambos ELF → **release**; pin_dir inexistente → `unset`. Live Argos: T2/T4 **ok**. |
| AC-2 | **APTO** | Vacuna Rust `engine/sddia_run_wrapper_tests.rs` (T1–T4 + script QA aislado) + `SddIA/scripts/qa/test-sddia-run-orchestrator-resolve.sh`. Live: `sddia_run_wrapper` **5/5 ok**. |
| AC-3 | **APTO** | Live Argos: `--lib paths` 15/15; KA-TOR-01 `success: true`, `41==41`, `stale_count: 0`, `missing_count: 0`; `gate-allowlist-ratchet --json` → `ok: true`, `violations: []`. Diff del fix sin genoma / `docs/todos/**`. |

### Oráculos (Argos — re-aduana)

| Oráculo | Resultado |
|---------|-----------|
| `run-cargo-test -p execute-process --lib sddia_run_wrapper` | **ok** 5/5 (T1–T4 + QA shell aislado) |
| `run-cargo-test -p execute-process --lib paths` | **ok** 15/15 |
| `sddia-qa verify-compiled-capsules --json` | **OK** `crate_count: 41`, `binary_count: 41`, `stale_count: 0`, `missing_count: 0`, `success: true` |
| `sddia-qa gate-allowlist-ratchet --json` | **OK** `ok: true`, `violations: []` |

## git_changes

Entrega (paths relativos al piloto / PersistKind::Fix), según `implementation.md` / `execution.md` + código verificado:

- `sddia-run.sh` — discard pin + `cd` antes de exec
- `SddIA/scripts/common/sddia_shell_lib.sh` — preferencia release / F-DEP-09 pin_dir
- `SddIA/engine/execute-process/src/main.rs` — `map_err` tipado `--inputs-file {path}`
- `SddIA/engine/execute-process/src/core/{paths,repo,parser,resolver}.rs` — tipificación io con path/operación
- `SddIA/engine/execute-process/src/engine/{mod,workspace}.rs` — tipificación + registro módulo tests
- `SddIA/engine/execute-process/src/engine/sddia_run_wrapper_tests.rs` — vacuna Rust T1–T4
- `SddIA/scripts/qa/test-sddia-run-orchestrator-resolve.sh` — vacuna shell complementaria
- `docs/fixes/aut-183-sddia-run-accept-pr-enoent/` — persist Fix

Porcelain MCP `git_status` al auditar:

```text
 M SddIA/engine/execute-process/src/core/parser.rs
 M SddIA/engine/execute-process/src/core/paths.rs
 M SddIA/engine/execute-process/src/core/repo.rs
 M SddIA/engine/execute-process/src/core/resolver.rs
 M SddIA/engine/execute-process/src/engine/mod.rs
 M SddIA/engine/execute-process/src/engine/workspace.rs
 M SddIA/engine/execute-process/src/main.rs
 M SddIA/scripts/common/sddia_shell_lib.sh
 M sddia-run.sh
?? SddIA/engine/execute-process/src/engine/sddia_run_wrapper_tests.rs
?? SddIA/scripts/qa/test-sddia-run-orchestrator-resolve.sh
?? docs/fixes/aut-183-sddia-run-accept-pr-enoent/
```

Sin `docs/todos/**`.

## branch

- `branch_name`: `fix/aut-183-sddia-run-accept-pr-enoent`
- `persist_ref`: `docs/fixes/aut-183-sddia-run-accept-pr-enoent`
- `execution_id`: `1f1aec78-2295-40e3-9ebe-26dd491cb71d`
- `tracker_ref`: AUT-183
- `document_id`: PBI-CORE-SDDIA-RUN-ACCEPT-PR-ENOENT

## Notas Argos

- `_agent_handoff.md` no reescrito (lectura del bloque machine).
- Sin writes KM bajo `docs/todos/`.
- Git destructivo no invocado; evidencia git de cápsula nativa / MCP `git_status`.
- Handoffs Tekton tempranos `blocked` (smoke bash denegado) supersedidos por laudo Opción A + vacuna Rust gobernada; oráculos Argos confirman verde.
- Materializado solo vía MCP `sddia-workspace-server`: `docs/fixes/aut-183-sddia-run-accept-pr-enoent/validacion.md`.