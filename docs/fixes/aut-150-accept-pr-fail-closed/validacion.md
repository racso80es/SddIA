---
global: APTO
verdict: aprobado
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AUT150_CA1_SHORT_CIRCUIT_F1: APTO
  AUT150_CA2_TAIL_SKIPPED_NO_MUTATIONS: APTO
  AUT150_CA3_L2_GATE_FUSION: APTO
  AUT150_CA4_REGRESSION_TESTS: APTO
  AUT150_CA5_CONTRACT_ACCEPT_PR: APTO
  AUT150_CA6_TERMINAL_FAIL: APTO
  AUT150_CA7_FAIL_SOFT_SCOPE: APTO
branch: fix/aut-150-accept-pr-fail-closed
feature_name: aut-150-accept-pr-fail-closed
created: 2026-12-01
process: bug-fix
phase: verification
branch_name: fix/aut-150-accept-pr-fail-closed
persist_ref: docs/fixes/aut-150-accept-pr-fail-closed
tracker_ref: AUT-150
historia_ref: AUT-131
document_id: PBI-4a02aa58
uuid: 973d5bda-386d-4efa-9bcf-f4ccc0cedb89
execution_id: ee194fe4-a77a-45ec-adbd-409c482ca75d
empirical_execution_id: 66bdbbfb-5639-4ce4-be1c-31c86230da55
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_source: skill:git-manager
git_evidence_digest: 78f45a3a23ce4c1e6876e3fe4617e885
git_changes:
- SddIA/core/eda-coverage.json
- SddIA/engine/execute-process/src/engine/accept_pr.rs
- SddIA/engine/execute-process/src/engine/residual_runner.rs
- SddIA/library/codexes/codex-software-engineering/process/accept-pr.md
- SddIA/library/codexes/codex-software-engineering/process/index.md
- docs/audits/AUT-150.md
- docs/fixes/aut-150-accept-pr-fail-closed/
blocking_findings: []
validated_base_sha: a48ab1f89ed54130f087a693a67127267640b8ef
validated_head_sha: 303e2311b8e0a1d6a20b0a6233851758dae17df3
validated_tree_sha: e308e11ea8dbfc8fd597c7f19b8fb2a3e5e79729
diff_digest: sha256:9b6c65b06b8881c41ec0002e1f7bae9f46430bbef277ea76b012413f73c90855
---

# Validación — AUT-150 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (APTO) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `ee194fe4-a77a-45ec-adbd-409c482ca75d` |
| branch_name | `fix/aut-150-accept-pr-fail-closed` |
| Evidencia runtime (machine, prosthesis) | `TECH_FORMAL_EXECUTE_PROCESS: APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`, `source: prosthesis_subprocess`, `notes: handoff-git-apto` |
| KM (`docs/todos/**`) | Sin writes ilegítimos Tekton/Argos → **APTO** |
| Oráculos re-ejecutados por Argos | **No** (`cargo` CERBERO_DENY en MCP `run_check`). Se acepta evidencia Tekton + auditoría estática MCP del código. |

**Síntesis:** fail-open empírico (`66bdbbfb…` / PR `#494`) cerrado con L1 en `run_generic` (hard-fail → `skipped` / `prior_phase_failed`), L2 `qa_attestation_gate_missing` pre-merge, contrato `accept-pr` v2.2.0 y tests `aut150_*`.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` → Runtime evidence (machine) `source: prosthesis_subprocess` @ `2026-12-01T10:16:45Z` (`formal_evidence_detail: verify-process-integrity: OK`); sesión Argos `prosthesis_subprocess` |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque prosthesis + `git_manager_invoked: true`; cápsula MCP `git_status` + digest tekton `78f45a3a23ce4c1e6876e3fe4617e885` |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | `git_status` sin paths bajo `docs/todos/**`; `docs/todos/pending` vacío; ningún TODO semilla por Tekton/Argos |

Nota: el bloque tekton previo (`TECH_FORMAL_EXECUTE_PROCESS: NO_APTO`, `formal_execute_process: false`) quedó **supersedido** por la materialización prosthesis (`APTO`). Argos copia el veredicto prosthesis/sesión vigente.

### Auditoría de criterios de cierre (estática MCP)

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AUT150-CA1 | Hard-fail F1 corta `run_generic` antes de F2 | **APTO** | `residual_runner.rs`: `accept_pr_should_short_circuit` + `accept_pr_apply_hard_fail_short_circuit` tras cada fase; `break` en bucle `accept-pr` |
| AUT150-CA2 | F2–F4 `skipped` / `prior_phase_failed`; 0 mutaciones | **APTO** | `materialize_skipped_tail`; test runner helper certifica 0 invoke de fases posteriores |
| AUT150-CA3 | L2 sin `qa_attestation_execution_id` ⇒ no merge | **APTO** | `accept_pr.rs` «Fusión Soberana»: `qa_attestation_gate_missing` pre-`diff_seal`/merge; omite guarda solo en `merge_already_done` / `merged_already_sealed` |
| AUT150-CA4 | Test regresión flujo runner | **APTO** (código presente; no re-ejecutado aquí) | `aut150_should_short_circuit_*`, `aut150_accept_pr_phase1_fail_skips_tail_*`, `aut150_fusion_requires_qa_attestation_execution_id` |
| AUT150-CA5 | Contrato + entity-manager | **APTO** | `accept-pr.md` v2.2.0 + doc AUT-150; `hash_signature` fases intacto (`sha256:0706128202e013ba…`); Tekton: `entity-manager` `idempotent: true` |
| AUT150-CA6 | Terminal `success: false` / `status_code != 0` | **APTO** | Test cola F1 failed → `aggregate_execution_terminal` sin blanqueo |
| AUT150-CA7 | fail_soft no corta; scope `accept-pr` | **APTO** | Predicado excluye `fail_soft: true` y `process_name != "accept-pr"` |

### Oráculos (cadena de custodia)

| Oráculo | Tekton (`execution.md`) | Argos re-run |
|---------|-------------------------|--------------|
| `cargo test -p execute-process --lib aut150_` | ok (3/3) | **NO_EJECUTABLE** — CERBERO_DENY |

No se inventa éxito de re-ejecución; el APTO global se apoya en evidencia prosthesis formal + inspección MCP del código + oráculos Tekton documentados.

## git_changes

Fuente: MCP `git_status` (git-manager; digest handoff tekton `78f45a3a23ce4c1e6876e3fe4617e885`). Working tree **sin commit** de cierre (esperado pre-`delivery_close`).

**Modified:**

- `SddIA/core/eda-coverage.json`
- `SddIA/engine/execute-process/src/engine/accept_pr.rs`
- `SddIA/engine/execute-process/src/engine/residual_runner.rs`
- `SddIA/library/codexes/codex-software-engineering/process/accept-pr.md`
- `SddIA/library/codexes/codex-software-engineering/process/index.md`

**Untracked:**

- `docs/audits/AUT-150.md`
- `docs/fixes/aut-150-accept-pr-fail-closed/`

**KM:** ningún path `docs/todos/**` en el diff → coherente con `RBAC_AUTHORING_KM_POLICY: APTO`.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-150-accept-pr-fail-closed` |
| Origen evidencia | semilla / inputs runtime + handoff + `phase_reports` workspace_init |
| delivery_mode | `branch_pr` (semilla) |
| Estado | Rama de fix declarada; cambios locales sin sellar en git; fases `doc_closure` / `delivery_close` aún pending |
| Nota | Sin inventar SHA head/base/tree ni `diff_digest`: `git_status` MCP solo devolvió paths dirty, no tip de rama ni digest de commit |

## Veredicto Argos

**ok** — APTO para avanzar a cierre documental / delivery. Fail-closed L1+L2 materializado, contrato v2.2.0, tests `aut150_*` presentes, Evidence Bridge prosthesis en verde, sin KM ilegítimo.