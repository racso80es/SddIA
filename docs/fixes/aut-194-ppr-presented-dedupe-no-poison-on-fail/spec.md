---
feature_name: aut-194-ppr-presented-dedupe-no-poison-on-fail
created: "2026-12-07"
process: bug-fix
phase: design
branch_name: fix/aut-194-ppr-presented-dedupe-no-poison-on-fail
persist_ref: docs/fixes/aut-194-ppr-presented-dedupe-no-poison-on-fail
document_id: PBI-CORE-PPR-PRESENTED-DEDUPE-NO-POISON-ON-FAIL
tracker_ref: AUT-194
related:
  - AUT-151
  - AUT-178
  - AUT-182
  - AUT-136
execution_id: "b756e8dc-0eab-401c-ad08-be0cf4641512"
priority: high
effort_est: S
value_class: BLINDAJE
baseline_main: a16846ae
---

# Spec — AUT-194 PPR presented-dedupe no envenena lápida tras fallo

## Misión

Evitar que un `pull-request-review` fallido o bloqueado selle `{hex}.json` (`ppr-presented-dedupe-complete`) y suprima reintentos legítimos —en especial `Local_QA_Requested` (pre-push) sobre el mismo `(branch, head_commit)`— cuando **no** exista `qa-attestation/1.0` aprobada y vigente para `(branch, tree_sha(head_commit), qa_profile)`.

## Diagnóstico (causa raíz)

Contraste verificado contra `main` `a16846ae` en `SddIA/engine/execute-process/src/engine/route_domain_core.rs`.

| Pieza | Hecho |
|-------|--------|
| Acquire | `try_acquire_ppr_dedupe` (L1449–L1502): si `{hex}.json` **o** `{hex}.lock` existen → `skipped-ppr-dedupe` sin mirar atestación. |
| Release | `release_ppr_dedupe` (L1504–L1516): **siempre** `persist_ppr_dedupe_proof(..., "complete")` → escribe `{hex}.json`, luego borra el lock. |
| Call site | `dispatch_subscriber_with_ports` (L1899–L1912): tras `dispatch_process`, llama `release_ppr_dedupe` **antes** de `process_dispatch_terminal` / `exit_code`. |
| Efecto | Fallo (`exit_code != 0`) o status no terminal (p. ej. bloqueo) deja lápida `complete`. Re-emit de `Local_QA_Requested` mismo HEAD → skip silencioso. |
| Impacto | Pre-push / upgrade `docs-only`→`full` quedan muertos hasta borrar a mano `.SddIA/proofs/ppr-presented-dedupe/` o forzar commit vacío. |

Cadena causal:

```text
dispatch_process → status failed|blocked / exit≠0
  → release_ppr_dedupe  // sella complete incondicional
  → {hex}.json en proofs/ppr-presented-dedupe/
  → Local_QA_Requested mismo (branch, HEAD)
  → try_acquire: proof_path.is_file() → skipped-ppr-dedupe
  → sin qa-attestation/1.0 vigente ⇒ QA local imposible
```

## Directrices (D1–D4)

| ID | Decisión |
|----|----------|
| **D1** | Sellar lápida `complete` **solo** si `process_dispatch_terminal(&status) && exit_code == 0`. En fallo/bloqueo: borrar únicamente `{hex}.lock`; **cero** `{hex}.json` nuevo. |
| **D2** | En `Local_QA_Requested` (vía `is_local_qa_event`), si existe `{hex}.json` sin `{hex}.lock` en vuelo y **no** hay atestación aprobada+vigente para `(branch, tree_sha(head), qa_profile)` → auto-sanar (eliminar lápida) y adquirir lock. |
| **D3** | Lock en vuelo sigue siendo skip determinista para **todo** evento (incluida Local_QA). Dedupe legítimo (`PullRequest_Presented` / Local_QA con atestación válida y perfil cubierto) se preserva. |
| **D4** | Vacunas `--lib` filtrables `ppr_dedupe`; sin tocar `git-manager`, `pre_push_gate.sh`, ni mutar escritura de `qa_attestation.rs` (solo lectura/validación). |

## Solución

### L1 — Release condicional (AC-1)

Ampliar `release_ppr_dedupe` para recibir el outcome del dispatch (`status: &str`, `exit_code: i32`):

```text
always: remove {hex}.lock
if process_dispatch_terminal(status) && exit_code == 0:
    persist_ppr_dedupe_proof(..., "complete")  // {hex}.json
else:
    // no crear / no reescribir {hex}.json
```

En `dispatch_subscriber_with_ports` (L1901–L1911):

```text
let (status, exit_code) = ports.dispatch_process(...);
release_ppr_dedupe(repo, branch, &head, &hex, event, &status, exit_code);
// luego el return terminal / failed existente
```

Actualizar callers de test (`adu_ca3` / `adu_ca4`) para pasar `"success"` / `0` cuando simulan sello legítimo.

### L2 — Auto-sanado en acquire para Local_QA (AC-2)

Reordenar `try_acquire_ppr_dedupe`:

```text
1. si lock_path.is_file() → skipped-ppr-dedupe (AC-3; sin sanar)
2. si proof_path.is_file():
     si is_local_qa_event(event)
        && !ppr_dedupe_attestation_covers(repo, branch, head, event):
          remove proof_path  // auto-sanado
          // caer a create_new(lock)
     else → skipped-ppr-dedupe (+ proof hit descartable como hoy)
3. create_new(lock) / AlreadyExists / fail-open (sin cambio)
```

Helper `ppr_dedupe_attestation_covers` (en `route_domain_core` o thin wrapper):

1. `tree_sha = qa_attestation::tree_sha_for_commit(repo, head_commit)` — si falla → **no cubre** (permite reintento; no inventar éxito de atestación).
2. Path: `qa_attestation::attestation_path_for_branch(repo, branch)`.
3. Validar con `validate_attestation_file` (schema `qa-attestation/1.0`, `verdict=aprobado`, issuer PPR, TTL, `tree_sha`).
4. Perfil: `requested = qa_profile_from_event_payload(event).unwrap_or(full)`.
   - `requested == docs-only` → cubre si attested ∈ `{docs-only, full}`.
   - `requested == full` (u otro) → exige attested `full` (cubre upgrade docs-only→full).
5. `delta_class` del payload si existe; no forzar `active` fail-closed aquí (ese peaje es de accept-pr / MAN-45). Caducidad y tree mismatch ya fallan en `validate_*`.

**No** modificar emisores ni semántica de escritura en `qa_attestation.rs`.

### L3 — No-regresión dedupe / concurrencia (AC-3)

- `adu_ca3_dedupe_same_key_skips_second`: release con success/0 → segundo acquire skip.
- `adu_ca4_different_commit_not_suppressed`: intacto.
- Lock en vuelo: Local_QA + `{hex}.lock` → skip (sin borrar lock ajeno).

### L4 — Vacunas e higiene (AC-4)

| ID | Caso | Expectativa |
|----|------|-------------|
| T1 | release con `failed` / exit≠0 o status no terminal | 0 `{hex}.json`; 0 `{hex}.lock` |
| T2 | release `success` + exit 0 | `{hex}.json` `ppr-presented-dedupe-complete` |
| T3 | Local_QA + lápida + **sin** atestación | auto-sanado; `Ok(Some(hex))` |
| T4 | Local_QA + lápida + atestación **caducada** | auto-sanado; acquire OK |
| T5 | Local_QA `qa_profile=full` + atestación `docs-only` vigente mismo tree | auto-sanado; acquire OK |
| T6 | Local_QA + atestación aprobada vigente perfil cubierto | `skipped-ppr-dedupe` |
| T7 | Local_QA + `{hex}.lock` en vuelo | `skipped-ppr-dedupe` (no sanar) |
| T8 | `adu_ca3` / `adu_ca4` | verdes |

Oráculo de ejecución (fase Tekton/Argos, no inventar aquí):

- `sddia-qa run-cargo-test -- -p execute-process --lib ppr_dedupe` → 0 fallos.
- KA-TOR-01: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`.
- 0 violaciones DA-2 en el diff de la rama.

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | `{hex}.json` solo tras terminal OK + `exit_code==0`; fallo/bloqueo solo limpia lock. | T1–T2 + call site L1899–L1912 |
| **AC-2** | Local_QA con lápida huérfana / atestación ausente·caducada·perfil insuficiente → no `skipped-ppr-dedupe`; re-adquiere. | T3–T6 |
| **AC-3** | Dedupe legítimo + lock en vuelo sin regresión. | T6–T8 / adu_ca3–ca4 |
| **AC-4** | Vacunas `--lib` + higiene KA-TOR-01 / DA-2. | comando filtrado + evidencia fase verificación |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/route_domain_core.rs` | `release_ppr_dedupe` condicional; `try_acquire_ppr_dedupe` sanado Local_QA; helper covers; call site dispatch; tests T1–T8. |
| `SddIA/engine/execute-process/src/engine/qa_attestation.rs` | **Solo lectura** de APIs existentes (`tree_sha_for_commit`, `attestation_path_for_branch`, `validate_attestation_file`). Sin cambio de escritura/TTL/schema. |
| `SddIA/engine/execute-process/src/engine/qa_profile.rs` | Reutilizar `qa_profile_from_event_payload` / constantes; sin cambio semántico. |

## Fuera de alcance

- `SddIA/skills/git-manager` / `PBI-CORE-GIT-MANAGER-PROPAGATE-NONZERO-EXIT`.
- `pre_push_gate.sh` y cambios de emisión/contrato en `qa_attestation.rs` más allá de lectura.
- Sanar lápidas envenenadas para eventos **no** Local_QA (Presented): AC-1 evita nuevo veneno; AC-2 cubre el reintento pre-push.
- Semillas en `docs/todos/` (solo Cumulo / `Kaizen_Alert_Required`).
- Reescritura íntegra de `_agent_handoff.md`.

## Riesgos / no-regresión

- No debilitar accept-pr: `skipped-ppr-dedupe` **sigue** sin ser crédito de fusión (`FRICTION_DEDUPE_NOT_APPROVAL`).
- No borrar `{hex}.lock` ajeno en acquire.
- Fail-open de acquire (`Ok(None)`) intacto ante errores IO no-AlreadyExists.
- Tests que sellan deben pasar explícitamente success/0 tras el cambio de firma.

## Dependencias

- AUT-151 — introduce dedupe presented; este fix cierra el agujero post-fallo.
- AUT-178 / AUT-136 — contexto Local_QA / atestación; no reabrir su alcance.
- AUT-182 — integridad de emit atestación; ortogonal (aquí no se escribe atestación).

## Evidencia locked

`route_domain_core.rs` L1449–L1516, L1899–L1912; `.SddIA/proofs`; `ppr-presented-dedupe` / `ppr-presented-dedupe-complete`; `skipped-ppr-dedupe`; `Local_QA_Requested`; `qa-attestation/1.0`; `adu_ca3_dedupe_same_key_skips_second`; `adu_ca4_different_commit_not_suppressed`; baseline `a16846ae`; oráculo `KA-TOR-01`.
