---
global: NO_APTO
verdict: blocked
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC1_DENY_PARITY_DRIFT: APTO
  AC2_BRIDGE_ANCHORED_ONLY: APTO
  AC3_LIB_ORACLE_T1_T3: NO_APTO
  branch: APTO
  git_changes: APTO
branch: fix/aut-203-ppr-fail-soft-exact-classifier
branch_name: fix/aut-203-ppr-fail-soft-exact-classifier
feature_name: aut-203-ppr-fail-soft-exact-classifier
created: 2026-12-08
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-203-ppr-fail-soft-exact-classifier
tracker_ref: AUT-203
document_id: PBI-CORE-PPR-FAIL-SOFT-EXACT-CLASSIFIER
execution_id: 922c2d07-1d25-4168-8f1a-522b11732493
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: d7b513f9332d5e87dbb382571c642dd2
git_evidence_source: prosthesis_subprocess
git_manager_invoked: true
blocking_findings:
- AC3_ORACLE_NOT_REEXECUTABLE_SHELL_DENIED
- EXECUTION_MD_ORACLE_CLAIM_WITHOUT_STDOUT_JSON
- HANDOFF_TEKTON_BLOCKED_CONTRADICTS_EXECUTION_OK
non_blocking_findings:
- LINEAR_BODY_UNAVAILABLE
- ARGOS_SHELL_REJECTED_NO_LIVE_READUANA
git_changes:
- SddIA/engine/execute-process/src/engine/pull_request_review.rs
- docs/fixes/aut-203-ppr-fail-soft-exact-classifier/
- docs/audits/AUT-203.md
---

# Validación — AUT-203 (Argos / Verificación)

## global

**NO_APTO** (`blocked`) — AC-1/AC-2 estructurales en verde; Evidence Bridge R1/R2 y KM R3 en verde. **AC-3 bloquea**: Argos no pudo re-ejecutar `sddia-qa run-cargo-test` (Shell `Rejected: Autonomy`); `_agent_handoff.md` transcript Tekton = `blocked` / oráculo sin corrida; `execution.md` afirma `3 passed` **sin** stdout JSON materializado. Semilla «Cerbero en verde» no sustituye evidencia de cápsula. No se inventa éxito.

| Campo | Valor |
|-------|-------|
| process / phase | `bug-fix` / Verificación |
| execution_id | `922c2d07-1d25-4168-8f1a-522b11732493` |
| branch_name | `fix/aut-203-ppr-fail-soft-exact-classifier` |
| persist_ref | `docs/fixes/aut-203-ppr-fail-soft-exact-classifier` (PersistKind::Fix) |
| tracker.provider | `linear` (cierre Done ≠ fichero en `docs/todos/done/`) |

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` → Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1`, `materialized_at: 2026-12-08T20:13:05Z`, `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Sesión Argos: mismo veredicto `APTO` (`source: prosthesis_subprocess`). |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque prosthesis (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `git_evidence_digest: d7b513f9332d5e87dbb382571c642dd2`). **No** se inventa stdout de git-manager; Shell Argos denegado esta sesión. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Auditoría **solo** `docs/todos/**`: `pending/` vacío (Glob 0); Grep AUT-203 / `PBI-CORE-PPR-FAIL-SOFT` / `922c2d07` sin hits en `pending`/`kitchen`/`historias`/`DeudaTecnica`; Tekton/Argos/Dedalo sin writes KM. Cumulo / `Kaizen_Alert_Required` no requeridos. Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Resultado | Evidencia |
|----|-----------|-----------|
| AC-1 | **APTO** | `is_ppr_fail_soft_friction` L256–261: deny-first `runtime_binary_parity` / `source_drift` / `elf_drift` / `live_drift`. T1 presente L1143–1160 (`kalma2-bridge:*_drift`, `systemd_live_drift`). |
| AC-2 | **APTO** | Grep `contains("bridge")` en predicado: **solo** comentario L272; anclas L273–278 (`soft bridge`, `bridge evidence`, `bridge timeout`/`timed out`, `bridge network`). T2 L1164–1169. |
| AC-3 | **NO_APTO** | T3 escrito L1173–1180 (integrity + organ bare). Oráculo prescrito `sddia-qa run-cargo-test -- -p execute-process --lib is_ppr_fail_soft` **no re-ejecutado** por Argos (Shell Rejected ×N + subagente). Handoff Tekton: oráculo **sin corrida**. `execution.md` tabla «3 passed» sin bloque stdout JSON; no hay `ide_tekton_relay` / digest de oráculo en machine evidence. |

### Oráculos (Argos)

| Oráculo | Resultado |
|---------|-----------|
| `SddIA/target/release/sddia-qa run-cargo-test -- -p execute-process --lib is_ppr_fail_soft` | **NO EJECUTADO** — Shell Autonomy Rejected (Argos + subagente) |
| `git-manager` status (cápsula) | **NO re-invocado** — digest prosthesis `d7b513f9…` copiado; sin inventar porcelain |

## git_changes

Entrega declarada (`implementation.md` / `execution.md` + árbol leído; **sin** inventar SHA tip ni porcelain):

- `SddIA/engine/execute-process/src/engine/pull_request_review.rs` — L1 deny + L2 bridge acotado + T1–T3
- `docs/fixes/aut-203-ppr-fail-soft-exact-classifier/` — persist Fix (`spec`, `implementation`, `execution`, `objectives`, esta `validacion`, `_agent_handoff`)
- `docs/audits/AUT-203.md` — auditoría LLM

Sin paths bajo `docs/todos/**`. `validated_*_sha` / `diff_digest` **omitidos**: sin stdout git-manager ni MCP porcelain en esta sesión.

## branch

- `branch_name`: `fix/aut-203-ppr-fail-soft-exact-classifier`
- `persist_ref`: `docs/fixes/aut-203-ppr-fail-soft-exact-classifier`
- `execution_id`: `922c2d07-1d25-4168-8f1a-522b11732493`
- `tracker_ref`: AUT-203
- `document_id`: PBI-CORE-PPR-FAIL-SOFT-EXACT-CLASSIFIER
- Origen: semilla / `objectives.md` / `execution.md` (baseline design `624b81ef`)

## Notas Argos

- `_agent_handoff.md` no reescrito (lectura del bloque machine).
- Cuerpo Linear AUT-203 **unavailable** (mismo fallo Dedalo); SSOT de ACs = `spec.md` + semilla.
- Sin writes KM bajo `docs/todos/`.
- Git destructivo no invocado.
- Corrección mínima para re-auditar: host/Cerbero materializa stdout JSON del filtro `is_ppr_fail_soft` (o habilita Shell Argos) y reinyecta Verificación.
