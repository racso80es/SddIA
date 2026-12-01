---
global: APTO
verdict: aprobado
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC1_HANDOFF_ITEM_TYPE_DOR: APTO
  AC2_TYPED_CONTRACTS_REFINE_DTO: APTO
  AC3_MAYEUTA_CONTRACT_PROMPT: APTO
  AC4_EVIDENCE_EROSION_GATE: APTO
  AC5_REGRESSION_136_137_141_146: APTO
  AC6_NO_REGRESSION_AUT139: APTO
  CONTRACTS_PARITY_LIVE_BINARY: APTO
  COMPILED_CAPSULES_PARITY: APTO
branch: fix/aut-140-refine-item-dto
feature_name: aut-140-refine-item-dto
created: 2026-12-01
process: bug-fix
phase: verification
branch_name: fix/aut-140-refine-item-dto
persist_ref: docs/fixes/aut-140-refine-item-dto
tracker_ref: AUT-140
document_id: PBI-e2759c60
uuid: 5bcab29f-36bd-45c0-9b65-9faff5f42fe5
execution_id: e1630dfd-421d-4755-813c-601bf9570256
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK; verify-contracts-parity: OK; verify-compiled-capsules: stale_count=0; cargo test aut140_ & aut139_ & sddia-io: OK'
git_changes:
- SddIA/agents/mayeuta.md
- SddIA/contracts/contracts-contract.md
- SddIA/contracts/sddia.agent.refine-input.schema.json
- SddIA/contracts/sddia.agent.refine-output.schema.json
- SddIA/engine/execute-process/src/engine/handlers/refine_item/dor.rs
- SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs
- SddIA/scripts/tools/kalma2-agent-runtime-cursor.py
- SddIA/sddia-io/src/contracts.rs
- SddIA/sddia-io/src/lib.rs
- SddIA/sddia-io/src/validate.rs
- SddIA/tools/sddia-qa/src/verify_contracts_parity.rs
- docs/fixes/aut-140-refine-item-dto/
blocking_findings: []
validated_base_sha: a47a8484b61f93ecf2cf070d950d021a2f902de7
validated_head_sha: a69494471dee348927063726cfa5e1b904dcd889
validated_tree_sha: c723bf316254edf23e45115315a142d0afe2a668
diff_digest: sha256:093f92f01c568bdf8afba4b12ebbf788de9ae422b4a2b0c547cb26302738ccdb
---

# Validación — AUT-140 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (APTO) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `e1630dfd-421d-4755-813c-601bf9570256` |
| branch_name | `fix/aut-140-refine-item-dto` |
| Evidencia runtime (machine, prosthesis) | `TECH_FORMAL_EXECUTE_PROCESS: APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`, `source: prosthesis_subprocess`, `notes: handoff-git-apto` |
| KM (`docs/todos/**`) | Sin writes ilegítimos Tekton/Argos → **APTO** |
| Oráculos re-ejecutados por Argos | **No** (`cargo` CERBERO_DENY; `sddia-qa` no en PATH MCP). Se acepta evidencia Tekton + auditoría estática MCP del código. |

**Síntesis:** la entrega implementa la tubería tipada `RefineInputDto`/`RefineOutputDto`, reinyección de `locked_evidence` y el gate `EVIDENCE_EROSION_DETECTED` antes del sellado; handoff Mayeuta alineado a §3.2. Cumple criterio de cierre frente a poda silenciosa (testigos 136/137/146 en unitarios). Pendiente operativo de delivery (commit/PR) fuera de esta fase.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` → Runtime evidence (machine) `source: prosthesis_subprocess` (`formal_evidence_detail: verify-process-integrity: OK`); sesión Argos `prosthesis_subprocess` |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque prosthesis + `git_manager_invoked: true`; cápsula MCP `git_status` materializada |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | `git_status` sin paths bajo `docs/todos/**`; `docs/todos/pending` vacío; ningún TODO semilla por Tekton/Argos |

Nota: el bloque tekton previo (`TECH_FORMAL_EXECUTE_PROCESS: NO_APTO`, `formal_execute_process: false`) quedó **supersedido** por la materialización prosthesis (`APTO`). Argos copia el veredicto prosthesis/sesión vigente.

### Auditoría de criterios de cierre (estática MCP)

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | Handoff con `item_type` + `dor_sections` | **APTO** | `refine_item/run.rs`: escribe `refine_input.json`; `state` incluye `item_type`, `dor_sections`, `refine_input_path`, `dor_profile` |
| AC-2 | Contratos tipados; Output sin `locked_evidence` writable | **APTO** | `SddIA/contracts/sddia.agent.refine-input.schema.json`, `…refine-output.schema.json` (Output sin propiedad `locked_evidence`); DTOs en `sddia-io` según `implementation.md` |
| AC-3 | Contrato/prompt Mayeuta: JSON DoR + prohibiciones | **APTO** | `SddIA/agents/mayeuta.md` §3.2/§4: RefineInput/OutputDto, prohibido MD libre / refs nuevas / secciones fuera de perfil |
| AC-4 | Gate erosión bloquea sellado refined | **APTO** | `dor.rs`: `assert_evidence_preserved` + `FRICTION_EVIDENCE_EROSION`; `run.rs` retorna `blocked` + `friction_id` **antes** de `wants_refined` / seal |
| AC-5 | Regresión testigos 136/137/146 | **APTO** (código presente; no re-ejecutado aquí) | Tests `aut140_t136_*`, `aut140_t137_*`, `aut140_t146_*` en `dor.rs`; Tekton reportó `aut140_` 5/5 |
| AC-6 | No regresión AUT-139 | **APTO** (código presente; no re-ejecutado aquí) | Tests `aut139_*` conservados; Tekton `aut139_` 4/4 |

### Oráculos (cadena de custodia)

| Oráculo | Tekton (`execution.md`) | Argos re-run |
|---------|-------------------------|--------------|
| `cargo test -p execute-process --lib aut140_` | ok (5) | **NO_EJECUTABLE** — CERBERO_DENY |
| `cargo test -p execute-process --lib aut139_` | ok (4) | **NO_EJECUTABLE** — CERBERO_DENY |
| `cargo test -p sddia-io --lib aut140_` | ok (1) | **NO_EJECUTABLE** — CERBERO_DENY |
| `sddia-qa verify-contracts-parity --json` | ok (`checked_schemas: 5`) | **NO_EJECUTABLE** — executable not found on PATH |

No se inventa éxito de re-ejecución; el APTO global se apoya en evidencia prosthesis formal + inspección MCP del código + oráculos Tekton documentados.

## git_changes

Fuente: MCP `git_status` (git-manager; digest handoff `486ef0bcef362e386e848a5f471eeaef`). Working tree **sin commit** de cierre (esperado pre-`delivery_close`).

**Modified:**

- `SddIA/agents/mayeuta.md`
- `SddIA/contracts/contracts-contract.md`
- `SddIA/engine/execute-process/src/engine/handlers/refine_item/dor.rs`
- `SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs`
- `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py`
- `SddIA/sddia-io/src/contracts.rs`
- `SddIA/sddia-io/src/lib.rs`
- `SddIA/sddia-io/src/validate.rs`
- `SddIA/tools/sddia-qa/src/verify_contracts_parity.rs`

**Untracked:**

- `SddIA/contracts/sddia.agent.refine-input.schema.json`
- `SddIA/contracts/sddia.agent.refine-output.schema.json`
- `docs/audits/AUT-140.md`
- `docs/fixes/aut-140-refine-item-dto/`

**KM:** ningún path `docs/todos/**` en el diff → coherente con `RBAC_AUTHORING_KM_POLICY: APTO`.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-140-refine-item-dto` |
| Origen evidencia | `phase_reports.json` → `workspace_init.git_steps` (`checkout_feature` / recreate tras pull `main`) |
| delivery_mode | `branch_pr` (semilla) |
| Estado | Rama de feature activa; cambios locales sin sellar en git; fases `doc_closure` / `delivery_close` aún pending |
| Nota | Reforge opcional `hash_signature` de `mayeuta.md` (entity-manager) sigue opcional según Tekton; **no bloquea** veredicto de verificación funcional |

## Veredicto Argos

**ok** — APTO para avanzar a cierre documental / delivery. Sin hallazgo de erosión sin guarda, sin KM ilegítimo, Evidence Bridge prosthesis en verde.