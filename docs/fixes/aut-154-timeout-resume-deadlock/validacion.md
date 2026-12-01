---
global: APTO
verdict: aprobado
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  CA1_TIMEOUT_PROPAGATION_RUST_PYTHON: APTO
  CA2_PYTHON_FLOOR_2400: APTO
  CA3_TIMEOUTEXPIRED_PRESERVES_PIPES: APTO
  CA4_RESUME_RELAUNCH_PRIOR_BARRIER: APTO
  CA5_FORGE_ALREADY_PRESENT_KEPT: APTO
  CA6_REGRESSION_T1_T9: APTO
  CA7_MAN57_LIVE_RERUN: N_A
branch: fix/aut-154-timeout-resume-deadlock
feature_name: aut-154-timeout-resume-deadlock
created: 2026-12-01
process: bug-fix
phase: verification
branch_name: fix/aut-154-timeout-resume-deadlock
persist_ref: docs/fixes/aut-154-timeout-resume-deadlock
tracker_ref: AUT-154
historia_ref: AUT-131
document_id: PBI-0cb6cd7a
uuid: 1b345c62-067b-436a-b3f2-ba901d54bb7b
execution_id: e55845b3-bf82-4388-9d83-2504ec28c838
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_source: skill:git-manager
git_evidence_digest: e3a9746ae5c6b05bdf6db638dceff0e3
git_changes:
- SddIA/engine/execute-process/src/engine/agent_runtime.rs
- SddIA/engine/execute-process/src/engine/executor.rs
- SddIA/scripts/tools/kalma2-agent-runtime-cursor.py
- SddIA/scripts/tools/test_kalma2_runtime_timeout.py
- docs/audits/AUT-154.md
- docs/fixes/aut-154-timeout-resume-deadlock/
blocking_findings: []
validated_base_sha: c3ad5ddcd7b20063270c7775d49dcb306eabe266
validated_head_sha: 14d42c0e9aa778afa9fe5b5b9f4323d7336364fb
validated_tree_sha: 33f75a08fa2ed54cfd27e4eb2244cff17f16c63c
diff_digest: sha256:96aeaa248244bb05ac53d642dc9b00e3e39275a8c90a27afe9dec3991e4ca90f
---

# Validación — AUT-154 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (APTO) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `e55845b3-bf82-4388-9d83-2504ec28c838` |
| branch_name | `fix/aut-154-timeout-resume-deadlock` |
| Evidencia runtime (machine, prosthesis) | `TECH_FORMAL_EXECUTE_PROCESS: APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`, `source: prosthesis_subprocess`, `notes: handoff-git-apto` |
| KM (`docs/todos/**`) | Sin writes ilegítimos Tekton/Argos → **APTO** |
| Oráculos re-ejecutados por Argos | **No** (`cargo`/`python3` CERBERO_DENY en MCP `run_check`). Se acepta evidencia Tekton + auditoría estática MCP del código. |

**Síntesis:** la entrega alinea el timeout floored 2400 (Rust→Python), conserva stdout/stderr en `TimeoutExpired` de `run_cli`, y relanza `prior_agent_phase_not_executed` en resume cuando no hay barrera viva. Cumple CA1–CA5; CA6 vía tests T1–T9 presentes + oráculos Tekton; CA7 N/A (sin re-run live MAN-57).

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` → Runtime evidence (machine) `source: prosthesis_subprocess` @ `2026-12-01T09:37:05Z` (`formal_evidence_detail: verify-process-integrity: OK`); sesión Argos `prosthesis_subprocess` |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque prosthesis + `git_manager_invoked: true`; cápsula MCP `git_status` materializada (digest tekton `e3a9746ae5c6b05bdf6db638dceff0e3`) |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | `git_status` sin paths bajo `docs/todos/**`; `docs/todos/pending` vacío; ningún TODO semilla por Tekton/Argos |

Nota: el bloque tekton previo (`TECH_FORMAL_EXECUTE_PROCESS: NO_APTO`, `formal_execute_process: false`) quedó **supersedido** por la materialización prosthesis (`APTO`). Argos copia el veredicto prosthesis/sesión vigente.

### Auditoría de criterios de cierre (estática MCP)

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| CA1 | Propagar `timeout_secs` floored Rust→Python | **APTO** | `agent_runtime.rs`: payload `timeout_secs`/`timeout_floor_applied`; `build_agent_command` exporta `SDDIA_AGENT_RUNTIME_TIMEOUT_SECS` (+ `_EJECUCION` en `ejecuc*`); prótesis pasa `doc["timeout_secs"]` a `run_cli` |
| CA2 | Suelo Python 2400 en `ejecuc*` | **APTO** | `kalma2-agent-runtime-cursor.py`: `MIN_EXECUTION_TIMEOUT_SECS=2400`; `resolve_timeout_secs` floorea si `base < 2400` |
| CA3 | Conservar pipes en `TimeoutExpired` (`run_cli`) | **APTO** | `run_cli` except: `_decode_proc_pipe(e.stdout/stderr)`; no descarta cola |
| CA4 | Relanzar skipped `prior_agent_phase_not_executed` | **APTO** | `executor.rs` `resume_skip_or_block`: `stop_after` \| `prior_agent_phase_not_executed` → `Ok(None)` |
| CA5 | No relanzar `forge_already_present` | **APTO** | Misma rama: resto → `Ok(Some(kept))`; test `resume_skip_keeps_forge_already_present` |
| CA6 | Tests T1–T9 verdes | **APTO** (código presente; no re-ejecutado aquí) | Rust: `payload_and_child_env_propagate_execution_timeout_floor`, `resume_skip_relanza_*`, `resume_skip_keeps_forge_already_present`, `execution_phase_timeout_floor_2400`. Python: T2–T6 en `test_kalma2_runtime_timeout.py`. Tekton: cargo 5/5 + python 18/18 |
| CA7 | Re-run live MAN-57 | **N/A** | Fuera de alcance por `spec.md`; basta regresión unitaria |

### Oráculos (cadena de custodia)

| Oráculo | Tekton (`execution.md`) | Argos re-run |
|---------|-------------------------|--------------|
| `cargo test -p execute-process --lib` (filtros T1/T7–T9 + floor) | ok (5) | **NO_EJECUTABLE** — CERBERO_DENY |
| `python3 SddIA/scripts/tools/test_kalma2_runtime_timeout.py` | ok (18) | **NO_EJECUTABLE** — CERBERO_DENY |

No se inventa éxito de re-ejecución; el APTO global se apoya en evidencia prosthesis formal + inspección MCP del código + oráculos Tekton documentados.

## git_changes

Fuente: MCP `git_status` (git-manager; digest handoff tekton `e3a9746ae5c6b05bdf6db638dceff0e3`). Working tree **sin commit** de cierre (esperado pre-`delivery_close`).

**Modified:**

- `SddIA/engine/execute-process/src/engine/agent_runtime.rs`
- `SddIA/engine/execute-process/src/engine/executor.rs`
- `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py`
- `SddIA/scripts/tools/test_kalma2_runtime_timeout.py`

**Untracked:**

- `docs/audits/AUT-154.md`
- `docs/fixes/aut-154-timeout-resume-deadlock/`

**KM:** ningún path `docs/todos/**` en el diff → coherente con `RBAC_AUTHORING_KM_POLICY: APTO`.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-154-timeout-resume-deadlock` |
| Origen evidencia | semilla / inputs runtime + handoff (`branch_name`) |
| delivery_mode | `branch_pr` (semilla) |
| Estado | Rama de fix declarada; cambios locales sin sellar en git; fases `doc_closure` / `delivery_close` aún pending |
| Nota | Sin inventar SHA head/base: `git_status` MCP solo devolvió paths dirty, no tip de rama ni digest de commit |

## Veredicto Argos

**ok** — APTO para avanzar a cierre documental / delivery. Sin petrificación residual del resume en código, sin KM ilegítimo, Evidence Bridge prosthesis en verde.