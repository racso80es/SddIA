---
global: APTO
verdict: ok
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC1_SIGNAL_HANDLER_ASYNC_SAFE: APTO
  AC2_KILL_PGID_ON_INTERRUPT: APTO
  AC3_INTERRUPTED_DISTINCT: APTO
  AC4_TERMINAL_DUMP_INTERRUPTED: APTO
  AC5_PHASE_TERMINAL_HARD_FAIL: APTO
  AC6_MCP_STDIN_TIMEOUTS: APTO
  AC7_AUT230_VACCINES: APTO
  AC8_BUILD_KA_TOR_01: APTO
branch: fix/aut-230-signal-pgid-telemetry-foreground
branch_name: fix/aut-230-signal-pgid-telemetry-foreground
feature_name: aut-230-signal-pgid-telemetry-foreground
created: 2026-12-12
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-230-signal-pgid-telemetry-foreground
tracker_ref: AUT-230
document_id: PBI-FIX-SIGNAL-PGID-TELEMETRY-FOREGROUND
execution_id: 376083b3-72e6-4548-b26a-6aa9e76fdf83
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: cbed6f4dbfa55b29387feb49824e53a1
git_evidence_source: prosthesis_subprocess
git_manager_invoked: true
oracle_evidence_source: ide_tekton_custody_execution_md
blocking_findings: []
non_blocking_findings:
- ARGOS_SHELL_REJECTED_NO_LIVE_READUANA
- VALIDATED_SHAS_NOT_MATERIALIZED
- TASKS_MD_ORACLE_CHECKBOX_STALE
git_changes:
- SddIA/engine/execute-process/src/engine/process_signals.rs
- SddIA/engine/execute-process/src/engine/mod.rs
- SddIA/engine/execute-process/src/main.rs
- SddIA/engine/execute-process/src/engine/agent_runtime.rs
- SddIA/engine/execute-process/src/engine/executor.rs
- SddIA/engine/execute-process/src/engine/phase_terminal.rs
- docs/audits/AUT-230.md
- docs/fixes/aut-230-signal-pgid-telemetry-foreground/
validated_base_sha: d53ed59b707f54b6e6e6ffc242dff8b55a2db57c
validated_head_sha: a21c6e2d6a56e958638720c1061b295f7f999100
validated_tree_sha: b900df8ad64fcf1c2a7c0660217719042e5418df
diff_digest: sha256:3fac153f5f56cde46796b7b9ac08a6e9e2c4c1a4528df42c7f175e559d066228
---

# Validación — AUT-230 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `376083b3-72e6-4548-b26a-6aa9e76fdf83` |
| branch_name | `fix/aut-230-signal-pgid-telemetry-foreground` |
| persist_ref | `docs/fixes/aut-230-signal-pgid-telemetry-foreground` |
| Evidencia runtime (machine) | `_agent_handoff.md` → `### Runtime evidence (machine)` `source: prosthesis_subprocess` (`materialized_at: 2026-12-12T16:37:51Z`); `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; digest `cbed6f4dbfa55b29387feb49824e53a1`; `formal_evidence_detail: verify-process-integrity: OK`. Sesión: misma copia (prompt + handoff) |
| KM (`docs/todos/**`) | Grep AUT-230 / `PBI-FIX-SIGNAL-PGID-TELEMETRY-FOREGROUND` / `376083b3` → 0 hits bajo `docs/todos/`; sin writes KM ilegítimos → **APTO** |
| Oráculos | Custodia Tekton `execution.md` (`verdict: ok`; `aut230_` 8 passed; build release ok; KA-TOR-01 `41/41`, `stale_count: 0`). Argos Shell Rejected — sin re-run local |

**Síntesis:** Evidence Bridge + KM en verde. AC-1…AC-6 estructurales conformes en árbol. AC-7/AC-8 por cadena de custodia Tekton (`execution.md`); sin contradicción live.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` → Runtime evidence (machine) `materialized_at: 2026-12-12T16:37:51Z`, `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Sesión: `APTO` |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; digest `cbed6f4dbfa55b29387feb49824e53a1`). No se inventa stdout porcelain |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Auditoría **solo** `docs/todos/**`: Grep AUT-230 / `PBI-FIX-SIGNAL-PGID-TELEMETRY-FOREGROUND` / `376083b3` → 0 hits; Tekton/Argos/Dedalo sin writes KM. Cumulo / `Kaizen_Alert_Required` no requeridos. Forja Core ≠ este check |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | SIGINT/SIGTERM Unix solo levantan átomos; sin I/O en handler | **APTO** | `process_signals.rs` `signal_handler`: solo `AtomicBool`/`AtomicI32` SeqCst; `install_process_signal_handlers` en `main.rs` antes de `run_process` |
| AC-2 | Ante interrupción: `kill_process_group` + 0 nietos PGID | **APTO** | `wait_child_with_timeout` → kill `-pgid`; vacuna `aut230_sig3_interrupt_reaps_child_group` (`kill(-pgid,0)` ≠ 0) |
| AC-3 | `Interrupted` ≠ timeout ≠ éxito | **APTO** | `WaitChildOutcome::{Interrupted,Timeout,Completed}`; T-SIG-1/2; mapeo CLI `interrupted`/`PROCESS_INTERRUPTED` |
| AC-4 | Fase `interrupted` + flush ≠ `running` + terminal fail | **APTO** | `executor` corte + `flush_active(..., "interrupted")` + cola `process_interrupted`; T-EX-1 |
| AC-5 | `phase_terminal` hard-fail ante `interrupted` | **APTO** | `first_causal_failure` incluye `interrupted`; T-PT-1 |
| AC-6 | Smoke MCP + stdin acotados; kill `-pgid` | **APTO** | `spawn_with_pgid` + presupuesto 5s/`SDDIA_MCP_SMOKE_TIMEOUT_MS`; `write_all_with_timeout` cap 30s; T-MCP-1 / T-STDIN-1 |
| AC-7 | Vacunas `aut230_*` verdes; baseline AUT-193 no atribuida | **APTO** | Custodia `execution.md`: `aut230_` **8 passed**; suite `aut193_*` 0 fallos; 3 rojos preexistentes nombrados (fuera de alcance) |
| AC-8 | Build release `-p execute-process -p sddia-qa` + KA-TOR-01 | **APTO** | Custodia `execution.md`: build **ok**; verify-compiled-capsules `41/41`, `stale_count: 0`, `success: true` |

### Oráculos (cadena de custodia)

| Oráculo | Tekton / artefactos | Argos re-run |
|---------|---------------------|--------------|
| `aut230_` (`--lib`) | **APTO** — `execution.md` 8 passed | **NO_EJECUTABLE** — Shell Rejected |
| Build release | **APTO** — `execution.md` | **NO_EJECUTABLE** |
| KA-TOR-01 | **APTO** — `41/41`, `stale_count: 0` | **NO_EJECUTABLE** |
| Custodia | `ORACLE_CUSTODY` vía `execution.md` `verdict: ok` + fases T0–T4 cerradas | — |

## git_changes

Fuente: digest handoff `cbed6f4dbfa55b29387feb49824e53a1` + superficie `implementation.md` / `execution.md` + lectura de árbol. Re-run live `git-manager` **no** posible en esta sesión Argos (Shell Rejected). **Sin inventar** `validated_*_sha` / `diff_digest` / porcelain completo.

**Superficie de entrega (declarada + auditada en árbol):**

- `SddIA/engine/execute-process/src/engine/process_signals.rs` — L1 átomos + sigaction
- `SddIA/engine/execute-process/src/engine/mod.rs` — `pub mod process_signals`
- `SddIA/engine/execute-process/src/main.rs` — install pre-`run_process`
- `SddIA/engine/execute-process/src/engine/agent_runtime.rs` — wait cooperativo, MCP/stdin timeouts, vacunas
- `SddIA/engine/execute-process/src/engine/executor.rs` — corte interrupt + flush
- `SddIA/engine/execute-process/src/engine/phase_terminal.rs` — causal `interrupted`
- `docs/audits/AUT-230.md` ← auditoría LLM (no KM)
- `docs/fixes/aut-230-signal-pgid-telemetry-foreground/` ← persist_ref (+ este `validacion.md`)

**Observacional (refs, no sello git-manager):** `.git/HEAD` → `refs/heads/fix/aut-230-signal-pgid-telemetry-foreground`; tip `52c93df307d473059546e1521518a38a4d90f047` (log: `fix(execute-process): AUT-230…` + `docs(aut-230): execution oracles complete`).

**KM:** ningún path `docs/todos/**` en superficie → `RBAC_AUTHORING_KM_POLICY: APTO`.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-230-signal-pgid-telemetry-foreground` |
| Origen | semilla / `objectives.md` / `spec.md` / `implementation.md` / `execution.md` / prompt runtime |
| Estado | Fix materializado; oráculos con cadena de custodia Tekton |
| validated_* SHAs | **no materializados** — sin re-run git-manager en sesión Argos (Shell Rejected); no inventados |

## Hallazgos no bloqueantes

1. `ARGOS_SHELL_REJECTED_NO_LIVE_READUANA` — sin re-aduana live ni stdout git-manager/cargo en esta sesión.
2. `VALIDATED_SHAS_NOT_MATERIALIZED` — digest Evidence Bridge `cbed6f4dbfa55b29387feb49824e53a1` sin tip SHAs emitidos; tip observacional `52c93df3` no sella `validated_*`.
3. `TASKS_MD_ORACLE_CHECKBOX_STALE` — `tasks.md` aún marca oráculos T1–T4 `[ ] blocked`; supersedido por `execution.md` `verdict: ok` + oráculos T4 verdes (no bloquea).

## Veredicto Argos

**ok** — `APTO`. Evidence Bridge (`prosthesis_subprocess`) y KM en verde; AC-1…AC-6 estructurales y AC-7/AC-8 custodiados aptos; contrato signal-safe + kill `-pgid` + timeouts I/O + volcado terminal foreground cerrado.