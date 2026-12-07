---
global: APTO
verdict: ok
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC1_VALID_ANCHOR_DIGEST_ONLY: APTO
  AC2_BATCHED_PREANCHORED_FAIL_CLOSED: APTO
  AC3_SEALS_VIA_EVENT_MANAGER_PORT: APTO
  AC4_ORACLES_KA_TOR_DA2: APTO
branch: fix/aut-197-dlt-router-valid-anchor-fail-closed
branch_name: fix/aut-197-dlt-router-valid-anchor-fail-closed
feature_name: aut-197-dlt-router-valid-anchor-fail-closed
created: 2026-12-07
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-197-dlt-router-valid-anchor-fail-closed
tracker_ref: AUT-197
document_id: PBI-CORE-DLT-ROUTER-VALID-ANCHOR-FAIL-CLOSED
execution_id: b47e9759-db8d-44b5-bd6b-b8c3256de243
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: de46de8e1aa2d11cf9fb542af70a6337
git_evidence_source: prosthesis_subprocess
blocking_findings: []
validated_base_sha: 70188c371198501d6f4735c41c8bb4658fb0cb07
validated_head_sha: 9f3bc43077cd9555d05fcba73458ba549194326c
validated_tree_sha: c93778957ec7a50efc23088fad7f252cc4e66005
diff_digest: sha256:20afdfe1632be164177eefe86c32cc5c194bfd0cc28e8db46280965bda5d29ea
---

# Validación — AUT-197 (Argos / Verificación)

## global

**APTO** (`ok`) — Predicado de ancla IOTA fail-closed + despacho `batched-preanchored` sin success silencioso; AC-1…AC-4 verdes con oráculos re-ejecutados por Argos; Evidence Bridge R1/R2 y KM R3 en verde.

| Campo | Valor |
|-------|-------|
| process / phase | `bug-fix` / Verificación |
| execution_id | `b47e9759-db8d-44b5-bd6b-b8c3256de243` |
| branch_name | `fix/aut-197-dlt-router-valid-anchor-fail-closed` |
| persist_ref | `docs/fixes/aut-197-dlt-router-valid-anchor-fail-closed` (PersistKind::Fix) |

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` → Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1`, `materialized_at: 2026-12-07T15:05:12Z`, `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Sesión Argos: mismo veredicto `APTO`. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque prosthesis (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `git_evidence_digest: de46de8e1aa2d11cf9fb542af70a6337`). No se inventa stdout de git-manager; MCP `git_status` materializado en esta auditoría. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Auditoría **solo** `docs/todos/**`: `pending/` vacío; `kitchen`/`historias`/`DeudaTecnica` sin semillas AUT-197 / `b47e9759`; porcelain MCP **sin** paths bajo `docs/todos/**`; Tekton/Argos/Dedalo sin writes KM. Cumulo / `Kaizen_Alert_Required` no requeridos. Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Resultado | Evidencia |
|----|-----------|-----------|
| AC-1 | **APTO** | `is_valid_iota_anchor`: solo `digest_is_valid` (y merkle ⇒ mismo `digest_ok`); **cero** `contains_key("cumulo*")`. Live T1–T3 **ok**. |
| AC-2 | **APTO** | Despacho batch: `batched-preanchored` solo con `Some(digest)` válido; `ok` + digest `None` → `failed` + `emit_dlt_batch_fracture` (no transient); preseal success sin digest → `stamp_batch_anchor_error` + fracture (sin stamp merkle). Live T4 **ok**. |
| AC-3 | **APTO** | Sellos vía `persist_external_dlt_seal` / `EventManagerPort` (`seal_dlt`/`get_dlt_seal`); T5 roundtrip `memory_mock` **ok**; T6 lab-sim coherente **ok**. |
| AC-4 | **APTO** | Vacunas `aut197_t` 7/7; filtro `dlt` 20/20; KA-TOR-01 live `success: true`, `41==41`, `stale_count: 0`, `missing_count: 0`; DA-2: porcelain sin rutas `.SddIA/` de genoma en el diff del fix (solo `route_domain_core.rs` + `docs/`). |

Nota handoff: transcript Tekton marcó `blocked` por KA-TOR `source_drift` (`stale_count: 2`); `execution.md`/`plan.md` H4 lo documentan. Re-aduana Argos re-ejecutó `sddia-qa verify-compiled-capsules --json` → **success** / `stale_count: 0` — no se inventa el verde.

### Oráculos (Argos — re-aduana)

| Oráculo | Resultado |
|---------|-----------|
| `SddIA/target/release/sddia-qa run-cargo-test -- -p execute-process --lib aut197_t` | **ok** 7/7 (T1–T7) |
| `… --lib dlt` | **ok** 20/20 |
| `SddIA/target/release/sddia-qa verify-compiled-capsules --json` | **OK** `crate_count: 41`, `binary_count: 41`, `stale_count: 0`, `missing_count: 0`, `success: true` |

## git_changes

Entrega (paths relativos al piloto / PersistKind::Fix), según `implementation.md` / `execution.md` + código verificado:

- `SddIA/engine/execute-process/src/engine/route_domain_core.rs` — H1 predicado estricto; H2 fail-closed + higiene preseal; vacunas T1–T7
- `docs/fixes/aut-197-dlt-router-valid-anchor-fail-closed/` — persist Fix (`spec`, `plan`, `implementation`, `execution`, `objectives`, esta `validacion`)
- `docs/audits/AUT-197.md` — auditoría LLM (untracked en porcelain)

Porcelain MCP `git_status` al auditar (cápsula nativa / digest handoff `de46de8e1aa2d11cf9fb542af70a6337`):

```text
 M SddIA/engine/execute-process/src/engine/route_domain_core.rs
?? docs/audits/AUT-197.md
?? docs/fixes/aut-197-dlt-router-valid-anchor-fail-closed/
```

Working tree **aún dirty** (código + docs Fix sin tip commit). Sin `docs/todos/**`. No se inventan `validated_*_sha` ni `diff_digest`: `git_status` MCP solo devolvió paths dirty, no tip de rama.

## branch

- `branch_name`: `fix/aut-197-dlt-router-valid-anchor-fail-closed`
- `persist_ref`: `docs/fixes/aut-197-dlt-router-valid-anchor-fail-closed`
- `execution_id`: `b47e9759-db8d-44b5-bd6b-b8c3256de243`
- `tracker_ref`: AUT-197
- `document_id`: PBI-CORE-DLT-ROUTER-VALID-ANCHOR-FAIL-CLOSED
- Origen nombre de rama: semilla / inputs runtime + `execution.md` (sin inventar SHA tip)

## Notas Argos

- `_agent_handoff.md` no reescrito (lectura del bloque machine).
- Sin writes KM bajo `docs/todos/`.
- Git destructivo no invocado; evidencia git de cápsula nativa / MCP `git_status`.
- Materializado solo vía MCP `sddia-workspace-server`: `docs/fixes/aut-197-dlt-router-valid-anchor-fail-closed/validacion.md`.