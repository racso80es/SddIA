---
global: APTO
verdict: ok
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC1_GATE_WITHOUT_ATTESTATION: APTO
  AC2_SEAL_BEFORE_GATE_AND_VOID: APTO
  AC3_ACCEPT_PR_FAIL_CLOSED: APTO
  AC4_VACCINES_T1_T6: APTO
  DOC_OBJECTIVES: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  HANDOFF_EVIDENCE_BLOCK: APTO
  branch: APTO
  git_changes: APTO
branch: fix/aut-143-dcc-ppr-qa-attestation-decouple
branch_name: fix/aut-143-dcc-ppr-qa-attestation-decouple
feature_name: aut-143-dcc-ppr-qa-attestation-decouple
created: 2026-12-06
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-143-dcc-ppr-qa-attestation-decouple
tracker_ref: AUT-143
document_id: PBI-6a4649fa
uuid: 5f1b9087-4ff8-4460-8365-1563ae45e5dd
execution_id: a3b89606-2b2e-4231-bdd8-3b8c7642e888
agent: argos
agents: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: 10009c40833990649bc93f3a4dc24c0e
git_evidence_source: prosthesis_subprocess
hash_signature_delivery_close_cycle: sha256:ca8b3570b3d1facc109c07b65d87f4175707ca61d2571ad6d68aaeb441429378
git_changes:
- SddIA/engine/execute-process/src/engine/delivery_close.rs
- SddIA/library/codexes/codex-software-engineering/process/delivery-close-cycle.md
- docs/fixes/aut-143-dcc-ppr-qa-attestation-decouple/
blocking_findings: []
validated_base_sha: fb59f964d15b22ef8c418aa9021ca418d0cdee74
validated_head_sha: c1e94f009d0cd5bdd53293583894f5c0c901fcd9
validated_tree_sha: 225b44070af7283ba08f54e9eabea75646791458
diff_digest: sha256:99b65c348462088d0e669d36724a774fe5613b9df3f5b3fd333fc3d4922ba537
---

# Validación — AUT-143 (Argos / Verificación)

## global

**APTO** (`ok`) — Desacople DCC ↔ PPR en Gate pre-PR QA verificado. Evidence Bridge R1/R2 APTO; KM R3 APTO; AC-1…AC-4 verdes con oráculos live `sddia-qa run-cargo-test` y `verify-process-integrity: OK`.

| Campo | Valor |
|-------|-------|
| process / phase | `bug-fix` / Verificación |
| execution_id | `a3b89606-2b2e-4231-bdd8-3b8c7642e888` |
| branch_name | `fix/aut-143-dcc-ppr-qa-attestation-decouple` |
| persist_ref | `docs/fixes/aut-143-dcc-ppr-qa-attestation-decouple` (PersistKind::Fix) |
| tracker_ref / document_id | AUT-143 / PBI-6a4649fa |

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

Bloque más reciente en `_agent_handoff.md` § Runtime evidence (machine):

```yaml
schema: kalma2-agent-runtime-evidence/v1
materialized_at: "2026-12-06T15:33:30Z"
source: prosthesis_subprocess
git_manager_invoked: true
formal_execute_process: true
TECH_FORMAL_EXECUTE_PROCESS: APTO
GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
formal_evidence_detail: "verify-process-integrity: OK"
notes: "handoff-git-apto"
```

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | Copia machine `prosthesis_subprocess` @ `2026-12-06T15:33:30Z` + session inject. Re-check Argos: `sddia-qa verify-process-integrity` → `OK`. (Bloque Tekton previo @ `15:19:38Z` tenía TECH `NO_APTO` / formal false — supersedido por prosthesis.) |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque (`git_manager_invoked: true`). Digest Tekton en handoff: `10009c40833990649bc93f3a4dc24c0e`. MCP `git_status` materializado esta sesión. Sin stdout inventado. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo autoría `docs/todos/**`: `pending/` vacío; `historias/` / `kitchen/` sin semilla AUT-143; porcelain sin paths KM. Argos 0 writes KM. Cumulo / `Kaizen_Alert_Required` = vía legítima (no usada). Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Resultado | Evidencia |
|----|-----------|-----------|
| AC-1 | **APTO** | `capsule_gate_pre_pr_qa` sin `validate_attestation_for_branch_head` (ausente en `delivery_close.rs`); camino feliz `executed` + `qa_attestation_deferred: "accept-pr\|pre-push"`. Live T1 ok. |
| AC-2 | **APTO** | Codex `phases`: `sello_diff_validacion` **antes** de `gate_pre_pr_qa`; post-commit sello llama `remove_attestation_for_branch` + `qa_attestation_voided`. Live T4 + T6 ok. `hash_signature` = `sha256:ca8b3570…` (coincide execution.md; integrity OK). |
| AC-3 | **APTO** | `validate_for_accept_pr*` no relajado. Live T5 `ka_ppr_*` 6/6 (missing / mismatch / forged / genomic abort / canonical pass / dedupe). |
| AC-4 | **APTO** | Vacunas T1–T6 verdes (detalle abajo) + suppress fracture `worktree_not_closed` ok. |

### Oráculos (Argos — re-aduana live)

| ID | Filtro | Resultado |
|----|--------|-----------|
| T1 | `aut143_t1_gate_without_attestation_executes_when_tree_clean` | **ok** (filtro `aut143_` → 3/3) |
| T2 | `aut143_t2_gate_blocks_dirty_worktree` | **ok** |
| T3 | `ka_root_phys_3_dcc_gate_blocks_empty_ephemeral_dir_without_fracture` | **ok** 1/1 |
| T4 | `aut143_t4_seal_voids_prior_attestation_wiring_and_remove` | **ok** |
| T5 | `ka_ppr_` | **ok** 6/6 |
| T6 | `codex_orders_materializar_evolution_before_diff_seal` | **ok** 1/1 |
| — | `dcc_fracture_suppressed_on_pre_pr_qa_gate_block` | **ok** 1/1 |
| — | `verify-process-integrity` | **OK** |

Comando: `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib <filtro>`.

### Cascada documental

| Artefacto | Estado |
|-----------|--------|
| `objectives.md` | presente |
| `spec.md` | D1–D5 + AC-1…4 |
| `plan.md` | H1–H4 `status: done` |
| `implementation.md` / `execution.md` | cascada Ejecución + oráculos Tekton |
| `_agent_handoff.md` | bloque machine leído; **no** reescrito |

## git_changes

Entrega (paths relativos al piloto / PersistKind::Fix), según `implementation.md` / `execution.md` + inspección MCP del código/codex:

- `SddIA/engine/execute-process/src/engine/delivery_close.rs` — Gate sin peaje attestation; void post-sello; T1/T2/T4; orden T6
- `SddIA/library/codexes/codex-software-engineering/process/delivery-close-cycle.md` — reorden sello → gate; notas AUT-143; `hash_signature` recalc
- `docs/fixes/aut-143-dcc-ppr-qa-attestation-decouple/` — cascada bug-fix

Porcelain MCP `git_status` al auditar (cápsula nativa / sin inventar):

```text
 M docs/fixes/aut-143-dcc-ppr-qa-attestation-decouple/_agent_handoff.md
```

Touchpoints de código **no** dirty en porcelain → ya aplicados en el árbol de trabajo (evidencia FS: gate sin `validate_attestation_for_branch_head`; void post-sello; phases reordenadas). Evidencia Tekton en handoff (sesión Ejecución) reportó dirty de esos paths antes del cierre de fase. Sin `docs/todos/**`.

Tras materializar este fichero se espera `??`/`M` de `validacion.md` en el siguiente porcelain (sello DCC posterior).

## branch

- `branch_name`: `fix/aut-143-dcc-ppr-qa-attestation-decouple`
- `persist_ref`: `docs/fixes/aut-143-dcc-ppr-qa-attestation-decouple`
- `execution_id`: `a3b89606-2b2e-4231-bdd8-3b8c7642e888`
- `tracker_ref`: AUT-143
- `document_id`: PBI-6a4649fa
- `uuid`: 5f1b9087-4ff8-4460-8365-1563ae45e5dd

## Notas Argos

- `_agent_handoff.md` no reescrito (lectura parcial del bloque machine).
- Sin writes KM bajo `docs/todos/`.
- Git destructivo no invocado; evidencia git de Evidence Bridge + MCP `git_status`.
- No se inventó `hash_signature`; se contrastó el valor materializado en el codex con `verify-process-integrity: OK`.