---
global: APTO
verdict: ok
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC1_NO_TOMBSTONE_ON_FAIL_OR_BLOCK: APTO
  AC2_LOCAL_QA_ATTESTATION_SANITIZE: APTO
  AC3_LEGIT_DEDUPE_AND_INFLIGHT_LOCK: APTO
  AC4_ORACLES_KA_TOR_DA2: APTO
branch: fix/aut-194-ppr-presented-dedupe-no-poison-on-fail
branch_name: fix/aut-194-ppr-presented-dedupe-no-poison-on-fail
feature_name: aut-194-ppr-presented-dedupe-no-poison-on-fail
created: 2026-12-07
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-194-ppr-presented-dedupe-no-poison-on-fail
tracker_ref: AUT-194
document_id: PBI-CORE-PPR-PRESENTED-DEDUPE-NO-POISON-ON-FAIL
execution_id: b756e8dc-0eab-401c-ad08-be0cf4641512
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: 57133dc3953d883959fdf2c42b291c1b
git_evidence_source: prosthesis_subprocess
blocking_findings: []
validated_base_sha: 9a1e2ace81837553292819cafc98b97ea504581e
validated_head_sha: 1f5169fc877f2302a4625476cece04816d2f9738
validated_tree_sha: effeaf92b932283d14c94d9db8cce523dc913354
diff_digest: sha256:8ecec9c8fd604f808b447ad91ed707c0e7f9533eec428d797894b5a8944cde58
---

# Validación — AUT-194 (Argos / Verificación)

## global

**APTO** (`ok`) — Release condicional de lápida PPR + auto-sanado Local_QA sin atestación vigente/perfil cubierto; AC-1…AC-4 verdes con oráculos re-ejecutados por Argos; Evidence Bridge R1/R2 y KM R3 en verde.

| Campo | Valor |
|-------|-------|
| process / phase | `bug-fix` / Verificación |
| execution_id | `b756e8dc-0eab-401c-ad08-be0cf4641512` |
| branch_name | `fix/aut-194-ppr-presented-dedupe-no-poison-on-fail` |
| persist_ref | `docs/fixes/aut-194-ppr-presented-dedupe-no-poison-on-fail` (PersistKind::Fix) |

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` → Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1`, `materialized_at: 2026-12-07T12:09:50Z`, `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Sesión Argos: mismo veredicto `APTO`. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque prosthesis (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `git_evidence_digest: 57133dc3953d883959fdf2c42b291c1b`). No se inventa stdout de git-manager; MCP `git_status` materializado en esta auditoría. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Auditoría **solo** `docs/todos/**`: `pending/` vacío; `kitchen`/`historias`/`DeudaTecnica` sin semillas AUT-194; porcelain MCP **sin** paths bajo `docs/todos/**`; Tekton/Argos/Dedalo sin writes KM. Cumulo / `Kaizen_Alert_Required` no requeridos. Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Resultado | Evidencia |
|----|-----------|-----------|
| AC-1 | **APTO** | `release_ppr_dedupe` (L1563–L1579): sella `complete` **solo** si `process_dispatch_terminal(status) && exit_code == 0`; siempre `remove_file({hex}.lock)`. Call site `dispatch_subscriber_with_ports` (L1965–L1970) pasa `(status, exit_code)` reales post-`dispatch_process`. Live T1/T2 **ok**. |
| AC-2 | **APTO** | `try_acquire_ppr_dedupe` (L1512–L1541): si `{hex}.json` y `is_local_qa_event` y `!ppr_dedupe_attestation_covers` → auto-sanar y adquirir. Helper L1452–L1475: `tree_sha_for_commit` + `validate_attestation_file` + cobertura perfil (`docs-only` ⊆ `full`). Live T3–T6 **ok**. |
| AC-3 | **APTO** | Lock en vuelo primero (L1493–L1509) → `skipped-ppr-dedupe` sin sanar (T7 **ok**). `adu_ca3` / `adu_ca4` **ok** (release con `"success"`, `0`). |
| AC-4 | **APTO** | Vacunas `ppr_dedupe` 7/7; KA-TOR-01 live `success: true`, `41==41`, `stale_count: 0`, `missing_count: 0`; DA-2: porcelain sin genoma / `docs/todos/**` / entidades `.SddIA/` de proceso en el diff del fix. |

Nota handoff: transcript Tekton inicial marcó `blocked` por KA-TOR stale; `execution.md` documenta resume con rebuild+resello. Re-aduana Argos confirma KA-TOR limpio — no se inventa el verde; se re-ejecutó.

### Oráculos (Argos — re-aduana)

| Oráculo | Resultado |
|---------|-----------|
| `./SddIA/target/release/sddia-qa run-cargo-test -- -p execute-process --lib ppr_dedupe` | **ok** 7/7 (T1–T7) |
| `… --lib adu_ca3` | **ok** 1/1 |
| `… --lib adu_ca4` | **ok** 1/1 |
| `./SddIA/target/release/sddia-qa verify-compiled-capsules --json` | **OK** `crate_count: 41`, `binary_count: 41`, `stale_count: 0`, `missing_count: 0`, `success: true` |

## git_changes

Entrega (paths relativos al piloto / PersistKind::Fix), según `implementation.md` / `execution.md` + código verificado:

- `SddIA/engine/execute-process/src/engine/route_domain_core.rs` — H1 release condicional, H2 auto-sanado Local_QA, vacunas T1–T8
- `docs/fixes/aut-194-ppr-presented-dedupe-no-poison-on-fail/` — persist Fix (`spec`, `plan`, `implementation`, `execution`, `objectives`, esta `validacion`)
- `docs/audits/AUT-194.md` — auditoría LLM

Porcelain MCP `git_status` al auditar (cápsula nativa / digest handoff `57133dc3953d883959fdf2c42b291c1b`):

```text
?? docs/fixes/aut-194-ppr-presented-dedupe-no-poison-on-fail/_agent_handoff.md
```

Working tree limpio respecto al código del fix (sin `M` en `route_domain_core.rs` al momento de Argos). Sin `docs/todos/**`. No se inventan `validated_*_sha` ni `diff_digest`: `git_status` MCP solo devolvió paths dirty, no tip de rama.

## branch

- `branch_name`: `fix/aut-194-ppr-presented-dedupe-no-poison-on-fail`
- `persist_ref`: `docs/fixes/aut-194-ppr-presented-dedupe-no-poison-on-fail`
- `execution_id`: `b756e8dc-0eab-401c-ad08-be0cf4641512`
- `tracker_ref`: AUT-194
- `document_id`: PBI-CORE-PPR-PRESENTED-DEDUPE-NO-POISON-ON-FAIL
- Origen nombre de rama: semilla / inputs runtime + `execution.md` (sin inventar SHA tip)

## Notas Argos

- `_agent_handoff.md` no reescrito (lectura parcial del bloque machine).
- Sin writes KM bajo `docs/todos/`.
- Git destructivo no invocado; evidencia git de cápsula nativa / MCP `git_status`.
- Materializado solo vía MCP `sddia-workspace-server`: `docs/fixes/aut-194-ppr-presented-dedupe-no-poison-on-fail/validacion.md`.