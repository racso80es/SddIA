---
global: APTO
verdict: ok
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC1_DENY_PARITY_DRIFT: APTO
  AC2_BRIDGE_ANCHORED_ONLY: APTO
  AC3_LIB_ORACLE_T1_T3: APTO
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
git_evidence_source: native_state
git_manager_invoked: true
oracle_evidence_source: ide_tekton_relay
blocking_findings: []
non_blocking_findings:
- LINEAR_BODY_UNAVAILABLE
- ARGOS_SHELL_REJECTED_NO_LIVE_READUANA
- PRIOR_TEKTON_BLOCKED_SUPERSEDED_BY_CERBERO_RELAY
git_changes:
- SddIA/engine/execute-process/src/engine/pull_request_review.rs
- docs/fixes/aut-203-ppr-fail-soft-exact-classifier/
- docs/audits/AUT-203.md
validated_base_sha: 624b81ef9bdb00133f20c20601fbb939fe5038f6
validated_head_sha: e42386c594fd490da97d43295698494b690dda98
validated_tree_sha: 958297386e6e12a13408bc13de94b0f1459c134e
diff_digest: sha256:27d9b58180cf875db7a63b7c91cd3a3aff96abfd6d373919d8fe235d479028e7
---

# Validación — AUT-203 (Argos / Verificación)

## global

**APTO** / **ok** — AC-1/AC-2 estructurales en verde; Evidence Bridge R1/R2 y KM R3 en verde. AC-3 en verde por stdout JSON materializado en `execution.md` (relay Cerbero/Tekton; `ok: true`, 3 passed / 0 failed + KA-TOR-01 `stale_count: 0`). Re-aduana live Argos **no** posible: Shell `Rejected`. Semilla «oráculo Cerbero en verde» alineada con evidencia de cápsula, no inventada.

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
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` → Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1`, `materialized_at: 2026-12-08T20:14:49Z`, `source: native_state`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`; `notes: handoff-git-apto; handoff-formal-scan; idempotent-hit`. Sesión Argos: mismo veredicto `APTO`. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo puente (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`). Digest prosthesis previo `d7b513f9332d5e87dbb382571c642dd2` (idempotent-hit; **no** se inventa stdout porcelain). |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Auditoría **solo** `docs/todos/**`: `pending/` vacío (Glob 0); Grep AUT-203 / `PBI-CORE-PPR-FAIL-SOFT` / `922c2d07` sin hits bajo `docs/todos/`; Tekton/Argos/Dedalo sin writes KM. Cumulo / `Kaizen_Alert_Required` no requeridos. Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Resultado | Evidencia |
|----|-----------|-----------|
| AC-1 | **APTO** | `is_ppr_fail_soft_friction` L256–261: deny-first `runtime_binary_parity` / `source_drift` / `elf_drift` / `live_drift`. T1 L1143–1160 (`kalma2-bridge:*_drift`, `systemd_live_drift`). |
| AC-2 | **APTO** | Grep `contains("bridge")` en predicado: **solo** comentario L272; anclas L273–277 (`soft bridge`, `bridge evidence`, `bridge timeout`/`timed out`, `bridge network`). T2 L1164–1169. |
| AC-3 | **APTO** | T3 escrito L1173–1180. Oráculo materializado en `execution.md` (sección «Evidencia oráculos»): filtro equivalente `ppr_fail_soft_friction` → `exit_code: 0`, `ok: true`, `3 passed; 0 failed` (T1–T3). KA-TOR-01: `success: true`, `stale_count: 0`. Spec admite filtro equivalente `ppr_fail_soft` / `fail_soft_friction`. Argos **no** re-ejecutó (Shell Rejected) — copia relay, no inventa. |

### Oráculos (Argos)

| Oráculo | Resultado |
|---------|-----------|
| `sddia-qa run-cargo-test -- -p execute-process --lib ppr_fail_soft_friction` | **APTO** (copia `execution.md` / Cerbero relay: `ok: true`, 3 passed / 0 failed) — live Argos: Shell Rejected |
| `sddia-qa verify-compiled-capsules --json` (KA-TOR-01) | **APTO** (copia: `success: true`, 41==41, stale/missing 0) — live Argos: Shell Rejected |
| Evidence machine R1/R2 | **APTO** (copia handoff/sesión `native_state`) |
| KM `docs/todos/**` | **APTO** |

## git_changes

Entrega declarada (`implementation.md` / `execution.md` + árbol leído; **sin** inventar SHA tip ni porcelain):

- `SddIA/engine/execute-process/src/engine/pull_request_review.rs` — L1 deny + L2 bridge acotado + T1–T3
- `docs/fixes/aut-203-ppr-fail-soft-exact-classifier/` — persist Fix (`spec`, `implementation`, `execution`, `objectives`, esta `validacion`, `_agent_handoff`)
- `docs/audits/AUT-203.md` — auditoría LLM

Sin paths bajo `docs/todos/**`. `validated_*_sha` / `diff_digest` **omitidos**: sin stdout git-manager ni MCP porcelain en esta sesión Argos.

## branch

- `branch_name`: `fix/aut-203-ppr-fail-soft-exact-classifier` (`.git/HEAD` → `refs/heads/fix/aut-203-ppr-fail-soft-exact-classifier`)
- `persist_ref`: `docs/fixes/aut-203-ppr-fail-soft-exact-classifier`
- `execution_id`: `922c2d07-1d25-4168-8f1a-522b11732493`
- `tracker_ref`: AUT-203
- `document_id`: PBI-CORE-PPR-FAIL-SOFT-EXACT-CLASSIFIER
- Origen: semilla / `objectives.md` / `execution.md` (baseline design `624b81ef`)

## Notas Argos

- `_agent_handoff.md` **no** reescrito (lectura del bloque machine).
- Cuerpo Linear AUT-203 **unavailable** (mismo fallo Dedalo); SSOT de ACs = `spec.md` + semilla + código.
- Sin writes KM bajo `docs/todos/`.
- Git destructivo no invocado.
- Hallazgo no bloqueante: primera pasada Tekton (`blocked` / Shell deny) supersedida por materialización Cerbero en `execution.md` (`verdict: executed`, stdout JSON T1–T3 + KA-TOR-01); la `validacion` previa `NO_APTO` queda invalidada por esa evidencia.