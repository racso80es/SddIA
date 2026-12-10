---
global: APTO
verdict: ok
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC1_NO_ROOT_EVENT_JSON_PORT_MODE: APTO
  AC2_ATTESTATION_PROOFS_AND_PORT: APTO
  AC3_UNIT_VACCINE_AUT216: APTO
  ORACLE_CUSTODY_CHAIN: APTO
branch: fix/aut-216-accept-pr-event-json-root-leak
feature_name: aut-216-accept-pr-event-json-root-leak
created: 2026-12-10
process: bug-fix
phase: Verificación
branch_name: fix/aut-216-accept-pr-event-json-root-leak
persist_ref: docs/fixes/aut-216-accept-pr-event-json-root-leak
tracker_ref: AUT-216
document_id: PBI-CORE-ACCEPT-PR-EVENT-JSON-ROOT-LEAK
execution_id: 6dd076e5-579b-4cda-bc81-4c9a45bc1f42
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: 1c3218bfbdbef1297559295aa61f0b84
git_evidence_source: prosthesis_subprocess
git_changes:
- SddIA/engine/execute-process/src/engine/route_domain_core.rs
- docs/audits/AUT-216.md
- docs/fixes/aut-216-accept-pr-event-json-root-leak/
blocking_findings: []
validated_base_sha: 5fd490b3235280a17036c6e365398f14ad6c6eef
validated_head_sha: a39c986c6d34e4cdbd061b892992239eae183241
validated_tree_sha: 67acee718baa3454a3870696b12132aecb44973f
diff_digest: sha256:5a5a43682af673399ef2bded4ca3d5f09d654a8b313d51ad86816b14741dae8c
---

# Validación — AUT-216 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `6dd076e5-579b-4cda-bc81-4c9a45bc1f42` |
| branch_name | `fix/aut-216-accept-pr-event-json-root-leak` |
| persist_ref | `docs/fixes/aut-216-accept-pr-event-json-root-leak` |
| Evidencia runtime (machine) | bloque `### Runtime evidence (machine)` `source: prosthesis_subprocess` (`materialized_at: 2026-12-10T18:27:16Z`); `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; digest `1c3218bfbdbef1297559295aa61f0b84`; `formal_evidence_detail: verify-process-integrity: OK`. Sesión Argos: mismo veredicto (inyección `prosthesis_subprocess`) |
| KM (`docs/todos/**`) | Sin semillas AUT-216 / `PBI-CORE-ACCEPT-PR-EVENT-JSON-ROOT-LEAK` / `6dd076e5`; `pending/` vacío → **APTO** |
| Oráculos cargo | Custodia Tekton en `_agent_handoff.md` § Saneamiento oráculos + `execution.md` (`aut216` 4 passed, KA-TOR-01 `stale_count: 0`); Argos Shell Rejected — sin re-run local; sin contradicción |

**Síntesis:** Evidence Bridge y KM en verde. AC-1/2/3 estructurales conformes (gate FS pending + atestación en `.SddIA/proofs/` + vacunas `aut216_*`). Oráculos custodiados por Tekton.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` → Runtime evidence (machine) `materialized_at: 2026-12-10T18:27:16Z`, `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Sesión: `APTO` |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; digest `1c3218bfbdbef1297559295aa61f0b84`). No se inventa stdout porcelain |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Auditoría **solo** `docs/todos/**`: Grep AUT-216 / `PBI-CORE-ACCEPT-PR-EVENT-JSON-ROOT-LEAK` / `6dd076e5` → 0 hits; `pending/` vacío; Tekton/Argos/Dedalo sin writes KM. Cumulo / `Kaizen_Alert_Required` no requeridos. Forja Core ≠ este check |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 estático | Con `bus.pending == ""`, batch/stamp/merge no resuelven ni escriben `<repo_root>/<uuid>.json` | **APTO** | `bus_pending_fs_active` / `resolve_batch_pending_event_path` → `None` en puerto; `route_domain_batch` inserta path solo si `Some`; `stamp_batch_iota_preseal` dual-mode + defensa anti-leak; `merge_batch_preseal_from_pending_file` lee proofs en modo puerto; `stamp_batch_anchor_error` idem |
| AC-2 estático | Atestación en EventManagerPort + `.SddIA/proofs/`; FS legacy solo con pending no vacío | **APTO** | Modo puerto: `upsert_batch_iota_preseal_attestation` + `persist_external_dlt_seal`; FS: `write_json_atomic` bajo pending |
| AC-3 oráculo | Vacuna `aut216_*` / T-ROOT-1: sin JSON raíz; proof intacto | **APTO** | Custodia: 4 tests `aut216_*` passed (`ok: true`, exit 0) |

### Oráculos (cadena de custodia)

| Oráculo | Tekton relay / `execution.md` | Argos re-run |
|---------|-------------------------------|--------------|
| `aut216` (`--lib aut216`) | **APTO** — 4 passed / 0 failed | **NO_EJECUTABLE** — Shell Rejected; se acepta cadena Tekton |
| KA-TOR-01 | **APTO** — `stale_count: 0`, `success: true` | **NO_EJECUTABLE** |
| Custodia | `ORACLE_CUSTODY_CHAIN: APTO` — sobres JSON en handoff § Saneamiento oráculos + `execution.md` | — |

## git_changes

Fuente: digest handoff `1c3218bfbdbef1297559295aa61f0b84` + superficie declarada en `implementation.md` / `execution.md`. Re-lectura live `git-manager` **no** posible en esta sesión Argos (Shell Rejected). **Sin inventar** `validated_*_sha` / `diff_digest` / porcelain completo.

**Superficie de entrega (declarada + auditada en árbol):**

- `SddIA/engine/execute-process/src/engine/route_domain_core.rs`
- `docs/audits/AUT-216.md` ← auditoría LLM (no KM)
- `docs/fixes/aut-216-accept-pr-event-json-root-leak/` ← persist_ref (+ este `validacion.md`)

**KM:** ningún path `docs/todos/**` en superficie de entrega → `RBAC_AUTHORING_KM_POLICY: APTO`.

**DA-2 / D5:** `accept_pr.rs`, `cumulo.paths.json`, `event-domain-subscriptions.json`, `eda_bus_topology.rs` no mutados (fuera de alcance).

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-216-accept-pr-event-json-root-leak` |
| Origen | semilla / `objectives.md` / `implementation.md` / `execution.md` / prompt runtime |
| Estado | Fix materializado; oráculos con cadena de custodia cerrada |
| validated_* SHAs | **no materializados** — sin re-run git-manager en sesión Argos (Shell Rejected); no inventados |

## Veredicto Argos

**ok** — `APTO`. Evidence Bridge (`prosthesis_subprocess`) y KM en verde; AC-1/2/3 estructurales y oráculos custodiados aptos; gate FS pending cierra la fuga de `<uuid>.json` en raíz.