---
global: APTO
verdict: ok
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC1_K_OPEN_IDEMPOTENT: APTO
  AC2_K_PODA_SWEEP: APTO
  AC3_K_BAJA_SWEEPER: APTO
  AC4_K_WATCHER_HYGIENE: APTO
  AC5_K_FAILSOFT_LOCK: APTO
  AC6_K_LIB_GREEN: APTO
  KA_TOR_01: APTO
  git_changes: APTO
branch: refactor/aut-220
feature_name: aut-220
created: 2026-12-11
updated: 2026-12-11
process: refactorization
phase: verification
branch_name: refactor/aut-220
persist_ref: docs/refactors/aut-220
tracker_ref: AUT-220
document_id: PBI-CORE-REDB-OPEN-LOCK-AND-WATCHER-SWEEP
execution_id: 56c855e5-9e47-4b9e-b669-f3cab8574109
agent: argos
norm_ref: features-documentation-pattern
capability_id: eda:event-manager
contract: eda.event_manager
contract_version: 2.1.0
git_evidence_source: skill:git-manager
git_evidence_digest: 68203efc00591cede19ae60ca877b342
formal_evidence_detail: 'verify-process-integrity: OK'
runtime_evidence_source: prosthesis_subprocess
phases_closed:
- ola0-red-oracles-baseline
- t1-open-idempotent
- t2-poda-eda-sweep
- t3-baja-event-sweeper
- t4-watcher-hygiene-failsoft
- t-close-lib-validacion
validated_base_sha: 26d15e0a4ec14f730a4f8763b5eff8b263ce1ab1
validated_head_sha: 046ac6703c8f86289a6368b987b20b6baa8a9d4a
validated_tree_sha: 33260e000b3def14342f8739040d544ea59ea889
diff_digest: sha256:451d33ee641b29250c3656f86ce700ca1aa385bdd9fe47a84aa221b66137bc5b
---

# Validación — AUT-220 (Argos / Verificación)

**Global: APTO** (`verdict: ok`). Evidence Bridge R1/R2/R3 en verde; AC-1..AC-6 y KA-TOR-01 reconfirmados en esta cápsula.

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **APTO** / `ok` |
| process | refactorization |
| phase | Verificación |
| agent | argos |
| persist_ref | `docs/refactors/aut-220` |
| branch_name | `refactor/aut-220` |
| execution_id | `56c855e5-9e47-4b9e-b669-f3cab8574109` |

## checks

### Evidence Bridge (R1/R2/R3)

Copia literal del bloque `### Runtime evidence (machine)` en `_agent_handoff.md` (schema `kalma2-agent-runtime-evidence/v1`, `materialized_at: 2026-12-11T08:25:49Z`, `source: prosthesis_subprocess`):

| Check | Veredicto | Evidencia |
|-------|-----------|-----------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK` |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | `git_manager_invoked: true`; `git_evidence_digest: 68203efc00591cede19ae60ca877b342` |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Auditoría solo `docs/todos/**`: `pending/` vacío; sin escrituras KM de Tekton/Argos en esta entrega. Vía legítima Cumulo/`Kaizen_Alert_Required` no requerida. Forja Core ≠ este check. |

### Aceptación funcional (AC)

| AC | Veredicto | Evidencia Argos (re-ejecutada / inspección) |
|----|-----------|---------------------------------------------|
| AC-1 `K-OPEN-IDEMPOTENT` | **APTO** | `sddia-qa run-cargo-test -- -p sddia-infrastructure-redb-event --lib aut220_open_idempotent` → 1 ok |
| AC-2 `K-PODA-SWEEP` | **APTO** | `eda_sweep.rs` ausente en `SddIA/sddia-daemon-runtime/src/`; `-p sddia-daemon-runtime --lib` → 26 ok |
| AC-3 `K-BAJA_SWEEPER` | **APTO** | `.SddIA/systemd/` sin `sddia-event-sweeper@.service` (solo watchers/bridges listados) |
| AC-4 `K-WATCHER-HYGIENE` | **APTO** | `hygiene.rs` + `lib.rs` + `main.rs` presentes; `-p event-watcher --lib` → 4 ok (`sweep`→`maintain`, umbral, backoff) |
| AC-5 `K-FAILSOFT-LOCK` | **APTO** | `classify_hygiene_error` + `HygieneBackoff`; test `lock_message_classified` ok; host classifier re-exportado |
| AC-6 `K-LIB-GREEN` | **APTO** | Suites `--lib` tocadas en verde (adapter, daemon-runtime, event-watcher) |
| KA-TOR-01 | **APTO** | `verify-compiled-capsules --json` → `success: true`, `binary_count=41`, `stale_count=0`, `missing_count=0` |

Coherencia plan↔execution: `phases_closed` 1:1 con slugs del blueprint (`ola0`…`t-close`); `phases_open: []`.

## git_changes

| Fuente | Contenido |
|--------|-----------|
| Runtime evidence | `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; digest `68203efc00591cede19ae60ca877b342` (no se inventa stdout de git-manager) |
| MCP `git_status` (cápsula Argos) | Working tree: `M docs/refactors/aut-220/objectives.md`; `?? docs/refactors/aut-220/_agent_handoff.md` — código productivo ya en árbol (sin diffs productivos pendientes en status) |
| Superficies auditadas | Open read-first adapter; poda `eda_sweep`; baja unidad sweeper; invocador único `event-watcher` hygiene fail-soft |

**Nota:** commits productivos vía `skill:git-manager` / handler PPR fuera de esta cápsula Argos; no se fabrican SHAs base/head aquí.

## branch

| Campo | Valor |
|-------|-------|
| Esperada | `refactor/aut-220` |
| Declarada (persist / frontmatter entrega) | `refactor/aut-220` |
| Check `branch` | **APTO** |

## Veredicto final

**APTO** — entrega AUT-220 apta para cierre de Verificación. Semilla cumplida: open Redb sin writes redundantes; poda `eda_sweep` + unidad rota; único invocador periódico en `event-watcher` con backoff fail-soft ante lock `redb 2.x`.